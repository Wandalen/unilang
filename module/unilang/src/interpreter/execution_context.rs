//! What a command runs with: a trace id, a deadline, a cancellation token, the surface the
//! invocation came through, typed extensions, and a sink for output streamed while it runs.

use std::any::{ Any, TypeId };
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use crate::data::{ ErrorCode, ErrorData, OutputData };
use super::cancellation::CancellationToken;

  /// Receives output a routine streams while it runs — progress lines, partial results.
  ///
  /// Each surface decides what a chunk becomes: a printed line, a progress notification, a
  /// server-sent event. Any `Fn( OutputData ) + Send + Sync` closure is a sink.
  pub trait OutputSink : Send + Sync
  {
    /// Takes one chunk of streamed output.
    fn emit( &self, chunk : OutputData );
  }

  impl< F > OutputSink for F
  where
    F : Fn( OutputData ) + Send + Sync,
  {
    fn emit( &self, chunk : OutputData )
    {
      self( chunk );
    }
  }

  ///
  /// The execution context for a command.
  ///
  /// Everything here is optional and set with a `with_*` builder; `ExecutionContext::default()`
  /// is a context with none of it. `Interpreter::run` clones the context once per command and
  /// hands the clone to that command's routine. Clones share the cancellation token, the
  /// extensions and the output sink, so a caller can cancel work it has already started, and
  /// what one command's routine reads, every other's does too.
  ///
  /// The framework uses the context in three places: the semantic analyzer resolves only
  /// commands exposed on the context's surface (`CommandDefinition::is_exposed_on`); the
  /// interpreter refuses to start a command once the token is cancelled
  /// (`ErrorCode::Cancelled`) or the deadline has passed (`ErrorCode::DeadlineExceeded`); and
  /// `.help` lists only the commands exposed on the surface. A routine checks
  /// `check_interrupted()` itself during long work.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use std::time::{ Duration, Instant };
  /// use unilang::data::SURFACE_CLI;
  /// use unilang::interpreter::{ CancellationToken, ExecutionContext };
  ///
  /// struct TenantId( u32 );
  ///
  /// let token = CancellationToken::new();
  /// let context = ExecutionContext::new()
  ///   .with_trace_id( "req-42" )
  ///   .with_deadline( Instant::now() + Duration::from_secs( 30 ) )
  ///   .with_cancellation( token.clone() )
  ///   .with_surface( SURFACE_CLI )
  ///   .with_extension( TenantId( 7 ) );
  ///
  /// assert_eq!( context.trace_id(), Some( "req-42" ) );
  /// assert_eq!( context.extension::< TenantId >().map( | tenant | tenant.0 ), Some( 7 ) );
  /// assert!( context.check_interrupted().is_ok() );
  /// token.cancel();
  /// assert!( context.check_interrupted().is_err() );
  /// ```
  #[ derive( Clone, Default ) ]
  pub struct ExecutionContext
  {
    trace_id : Option< String >,
    deadline : Option< Instant >,
    cancellation : Option< CancellationToken >,
    surface : Option< String >,
    extensions : HashMap< TypeId, Arc< dyn Any + Send + Sync > >,
    output_sink : Option< Arc< dyn OutputSink > >,
  }

  impl ExecutionContext
  {
    /// A context with no trace id, deadline, cancellation token, surface, extensions or sink.
    #[ must_use ]
    pub fn new() -> Self
    {
      Self::default()
    }

    /// Sets the correlation id for tracing and logs.
    #[ must_use ]
    pub fn with_trace_id( mut self, trace_id : impl Into< String > ) -> Self
    {
      self.trace_id = Some( trace_id.into() );
      self
    }

    /// The correlation id, if one is set.
    #[ must_use ]
    pub fn trace_id( &self ) -> Option< &str >
    {
      self.trace_id.as_deref()
    }

    /// Sets the wall-clock deadline: no command starts after it, and a routine checking
    /// `check_interrupted()` stops at it.
    #[ must_use ]
    pub fn with_deadline( mut self, deadline : Instant ) -> Self
    {
      self.deadline = Some( deadline );
      self
    }

    /// The deadline, if one is set.
    #[ must_use ]
    pub fn deadline( &self ) -> Option< Instant >
    {
      self.deadline
    }

    /// Whether a deadline is set and has passed. A context without one never exceeds it.
    #[ must_use ]
    pub fn is_deadline_exceeded( &self ) -> bool
    {
      self.deadline.is_some_and( | deadline | Instant::now() >= deadline )
    }

    /// Sets the cancellation token; keep a clone to cancel through.
    #[ must_use ]
    pub fn with_cancellation( mut self, token : CancellationToken ) -> Self
    {
      self.cancellation = Some( token );
      self
    }

    /// The cancellation token, if one is set.
    #[ must_use ]
    pub fn cancellation( &self ) -> Option< &CancellationToken >
    {
      self.cancellation.as_ref()
    }

    /// Whether a cancellation token is set and has been cancelled.
    #[ must_use ]
    pub fn is_cancelled( &self ) -> bool
    {
      self.cancellation.as_ref().is_some_and( CancellationToken::is_cancelled )
    }

    /// `Err` with `ErrorCode::Cancelled` once the token is cancelled, or with
    /// `ErrorCode::DeadlineExceeded` once the deadline has passed; `Ok` otherwise. A routine
    /// returns the error as its own: `context.check_interrupted()?;`.
    ///
    /// # Errors
    ///
    /// The interruption, cancellation first.
    pub fn check_interrupted( &self ) -> Result< (), ErrorData >
    {
      if self.is_cancelled()
      {
        return Err( ErrorData::new( ErrorCode::Cancelled, "Cancelled by the caller.".to_string() ) );
      }
      if self.is_deadline_exceeded()
      {
        return Err( ErrorData::new( ErrorCode::DeadlineExceeded, "The caller's deadline has passed.".to_string() ) );
      }
      Ok( () )
    }

    /// Sets the surface the invocation came through — `SURFACE_CLI`, `SURFACE_MCP` or any other
    /// name. Only commands exposed on it are found and listed; without a surface, every
    /// command is.
    #[ must_use ]
    pub fn with_surface( mut self, surface : impl Into< String > ) -> Self
    {
      self.surface = Some( surface.into() );
      self
    }

    /// The surface the invocation came through, if one is set.
    #[ must_use ]
    pub fn surface( &self ) -> Option< &str >
    {
      self.surface.as_deref()
    }

    /// Adds a value routines can read by its type — a database handle, the caller's identity,
    /// a tenant. A value of the same type is replaced.
    #[ must_use ]
    pub fn with_extension< T >( mut self, value : T ) -> Self
    where
      T : Any + Send + Sync,
    {
      self.extensions.insert( TypeId::of::< T >(), Arc::new( value ) );
      self
    }

    /// The extension of type `T`, if one was added.
    #[ must_use ]
    pub fn extension< T >( &self ) -> Option< &T >
    where
      T : Any + Send + Sync,
    {
      self.extensions.get( &TypeId::of::< T >() ).and_then( | value | value.downcast_ref::< T >() )
    }

    /// Sets the sink that receives output streamed with `emit()`.
    #[ must_use ]
    pub fn with_output_sink( mut self, sink : impl OutputSink + 'static ) -> Self
    {
      self.output_sink = Some( Arc::new( sink ) );
      self
    }

    /// Streams one chunk of output to the sink; `false` when there is no sink, so a routine
    /// can fall back to returning everything at the end.
    pub fn emit( &self, chunk : OutputData ) -> bool
    {
      match &self.output_sink
      {
        Some( sink ) =>
        {
          sink.emit( chunk );
          true
        },
        None => false,
      }
    }
  }

  impl core::fmt::Debug for ExecutionContext
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.debug_struct( "ExecutionContext" )
        .field( "trace_id", &self.trace_id )
        .field( "deadline", &self.deadline )
        .field( "cancelled", &self.cancellation.as_ref().map( CancellationToken::is_cancelled ) )
        .field( "surface", &self.surface )
        .field( "extensions", &self.extensions.len() )
        .field( "output_sink", &self.output_sink.is_some() )
        .finish()
    }
  }
