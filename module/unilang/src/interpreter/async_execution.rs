//! Running async routines (feature `async`) without depending on any runtime: supervising a
//! routine's future, and blocking on it from sync code.

use core::future::Future;
use core::pin::Pin;
use core::task::{ Context, Poll, Waker };
use std::panic::{ catch_unwind, AssertUnwindSafe };
use std::sync::Arc;
use std::time::Instant;
use crate::registry::{ AsyncCommandRoutine, CommandFuture };
use crate::semantic::VerifiedCommand;
use super::cancellation::{ CancellationToken, Cancelled };
use super::execution_context::ExecutionContext;
use super::private::Outcome;

  /// A routine's future, driven until it finishes or the caller interrupts it. A panic in the
  /// routine's call or in any poll becomes the outcome instead of unwinding into the caller.
  pub( crate ) struct Supervised< 'c >
  {
    running : Option< CommandFuture >,
    panic : Option< Box< dyn core::any::Any + Send > >,
    /// Registers the task's waker with the token, so cancelling wakes a waiting routine.
    cancelled : Option< Cancelled >,
    context : &'c ExecutionContext,
  }

  /// Calls `routine` for `command` and supervises the future it returns under `context`.
  pub( crate ) fn call< 'c >( routine : &AsyncCommandRoutine, command : &VerifiedCommand, context : &'c ExecutionContext ) -> Supervised< 'c >
  {
    let ( running, panic ) = match catch_unwind( AssertUnwindSafe( || routine( command.clone(), context.clone() ) ) )
    {
      Ok( future ) => ( Some( future ), None ),
      Err( panic ) => ( None, Some( panic ) ),
    };
    Supervised { running, panic, cancelled : context.cancellation().map( CancellationToken::cancelled ), context }
  }

  impl Future for Supervised< '_ >
  {
    type Output = Outcome;

    fn poll( mut self : Pin< &mut Self >, cx : &mut Context< '_ > ) -> Poll< Outcome >
    {
      let this = &mut *self;
      if let Some( panic ) = this.panic.take()
      {
        return Poll::Ready( Err( panic ) );
      }
      if let Some( cancelled ) = this.cancelled.as_mut()
      {
        // Ready means cancelled; `check_interrupted` below reports it either way.
        let _ = Pin::new( cancelled ).poll( cx );
      }
      if let Err( interrupted ) = this.context.check_interrupted()
      {
        // Dropping the routine's future is what stops the routine.
        this.running = None;
        return Poll::Ready( Ok( Err( interrupted ) ) );
      }
      let running = this.running.as_mut().expect( "a supervised routine isn't polled after it completes" );
      match catch_unwind( AssertUnwindSafe( || running.as_mut().poll( cx ) ) )
      {
        Ok( Poll::Pending ) => Poll::Pending,
        Ok( Poll::Ready( result ) ) =>
        {
          this.running = None;
          Poll::Ready( Ok( result ) )
        },
        Err( panic ) =>
        {
          this.running = None;
          Poll::Ready( Err( panic ) )
        },
      }
    }
  }

  /// Runs `future` on the calling thread, parking it while the future waits — at most until
  /// `deadline`, so a passed deadline is noticed without any timer.
  pub( crate ) fn block_on< F : Future >( future : F, deadline : Option< Instant > ) -> F::Output
  {
    let waker = Waker::from( Arc::new( ThreadWaker( std::thread::current() ) ) );
    let mut cx = Context::from_waker( &waker );
    let mut future = core::pin::pin!( future );
    loop
    {
      if let Poll::Ready( output ) = future.as_mut().poll( &mut cx )
      {
        return output;
      }
      match deadline
      {
        Some( deadline ) => std::thread::park_timeout( deadline.saturating_duration_since( Instant::now() ) ),
        None => std::thread::park(),
      }
    }
  }

  /// Wakes a thread parked in `block_on`.
  struct ThreadWaker( std::thread::Thread );

  impl std::task::Wake for ThreadWaker
  {
    fn wake( self : Arc< Self > )
    {
      self.0.unpark();
    }

    fn wake_by_ref( self : &Arc< Self > )
    {
      self.0.unpark();
    }
  }
