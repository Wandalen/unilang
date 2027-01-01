//! A registry some threads update while others run commands from it.

use std::sync::{ Arc, Mutex, PoisonError, RwLock };
use crate::error::Error;
use super::dynamic::CommandRegistry;

  /// A registry some threads update while others run commands from it — a plugin host, a
  /// server registering tools at runtime.
  ///
  /// Readers take a snapshot with `load()`: an `Arc< CommandRegistry >` that never changes, to
  /// run commands against (`Pipeline::new( shared.load() )`). A running command keeps the
  /// registry it started with. Writers call `update()`, which applies a change to a copy and
  /// publishes the copy only if the change succeeds, so readers see an update completely or
  /// not at all and never wait for one in progress. Updates run one at a time.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::data::{ CommandDefinition, Kind, OutputData };
  /// use unilang::pipeline::Pipeline;
  /// use unilang::registry::{ CommandRegistry, SharedCommandRegistry };
  ///
  /// let shared = SharedCommandRegistry::new( CommandRegistry::new() );
  /// let before = shared.load();
  ///
  /// let ping = CommandDefinition::former().name( ".ping" ).description( "Replies" ).output_schema( Kind::String ).end();
  /// shared.update( | registry | registry.register_with_routine( &ping, Box::new( | _, _ | Ok( OutputData::new( "pong", "text" ) ) ) ) ).unwrap();
  ///
  /// assert!( before.command( ".ping" ).is_none(), "a snapshot never changes" );
  /// assert!( Pipeline::new( shared.load() ).process_command_simple( ".ping" ).success );
  /// ```
  pub struct SharedCommandRegistry
  {
    current : RwLock< Arc< CommandRegistry > >,
    /// Serializes `update()`s, so readers only ever wait for the pointer swap.
    writer : Mutex< () >,
  }

  impl SharedCommandRegistry
  {
    /// Shares `registry`.
    #[ must_use ]
    pub fn new( registry : CommandRegistry ) -> Self
    {
      Self { current : RwLock::new( Arc::new( registry ) ), writer : Mutex::new( () ) }
    }

    /// The registry as of now; later updates don't change it.
    #[ must_use ]
    pub fn load( &self ) -> Arc< CommandRegistry >
    {
      // Only a pointer swap runs under the write lock, so a poisoned lock holds a whole registry.
      Arc::clone( &self.current.read().unwrap_or_else( PoisonError::into_inner ) )
    }

    /// Applies `change` to a copy of the registry and publishes the copy if `change` returns
    /// `Ok`. On `Err`, or a panic, nothing is published. Several registrations in one `change`
    /// are published together.
    ///
    /// # Errors
    ///
    /// Whatever `change` returns.
    pub fn update< R >( &self, change : impl FnOnce( &mut CommandRegistry ) -> Result< R, Error > ) -> Result< R, Error >
    {
      // A panicking change published nothing, so the guard's poison carries no broken state.
      let _writer = self.writer.lock().unwrap_or_else( PoisonError::into_inner );
      let mut next = CommandRegistry::clone( &self.load() );
      let result = change( &mut next )?;
      *self.current.write().unwrap_or_else( PoisonError::into_inner ) = Arc::new( next );
      Ok( result )
    }
  }

  impl Default for SharedCommandRegistry
  {
    fn default() -> Self
    {
      Self::new( CommandRegistry::new() )
    }
  }

  impl core::fmt::Debug for SharedCommandRegistry
  {
    fn fmt( &self, f : &mut core::fmt::Formatter< '_ > ) -> core::fmt::Result
    {
      f.debug_struct( "SharedCommandRegistry" ).field( "current", &self.load() ).finish_non_exhaustive()
    }
  }
