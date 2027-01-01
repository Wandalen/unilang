//! Cooperative cancellation shared between a caller and the commands it runs.

use core::future::Future;
use core::pin::Pin;
use core::task::{ Context, Poll, Waker };
use std::collections::HashMap;
use std::sync::{ Arc, Mutex, MutexGuard, PoisonError };
use std::sync::atomic::{ AtomicBool, AtomicU64, Ordering };

  /// A cancellation signal a caller keeps and the commands it runs observe.
  ///
  /// Clones share one signal: cancelling any clone cancels them all. Cancellation is
  /// cooperative — the interpreter checks it before each command starts, and a routine checks
  /// it between steps of long work (`ExecutionContext::check_interrupted`); nothing interrupts
  /// a routine that never looks. Async code awaits `cancelled()` instead of polling.
  ///
  /// # Examples
  ///
  /// ```rust
  /// use unilang::interpreter::CancellationToken;
  ///
  /// let token = CancellationToken::new();
  /// let observer = token.clone();
  /// assert!( !observer.is_cancelled() );
  /// token.cancel();
  /// assert!( observer.is_cancelled() );
  /// ```
  #[ derive( Debug, Clone, Default ) ]
  pub struct CancellationToken
  {
    shared : Arc< Shared >,
  }

  #[ derive( Debug, Default ) ]
  struct Shared
  {
    cancelled : AtomicBool,
    next_waiter : AtomicU64,
    /// Wakers of pending `Cancelled` futures, by registration id, so a dropped future can
    /// take its own out and a long-lived token doesn't collect wakers of finished work.
    waiters : Mutex< HashMap< u64, Waker > >,
  }

  impl Shared
  {
    fn waiters( &self ) -> MutexGuard< '_, HashMap< u64, Waker > >
    {
      // A panic while holding the lock leaves the map itself consistent.
      self.waiters.lock().unwrap_or_else( PoisonError::into_inner )
    }
  }

  impl CancellationToken
  {
    /// A token that isn't cancelled yet.
    #[ must_use ]
    pub fn new() -> Self
    {
      Self::default()
    }

    /// Cancels this token and every clone of it, waking every pending `cancelled()` future.
    /// Cancelling again changes nothing.
    pub fn cancel( &self )
    {
      // The flag is set before the lock is taken: a `Cancelled::poll` racing this either
      // sees the flag under the lock or has registered a waker that is taken below.
      self.shared.cancelled.store( true, Ordering::Release );
      let waiters = core::mem::take( &mut *self.shared.waiters() );
      for waker in waiters.into_values()
      {
        waker.wake();
      }
    }

    /// Whether this token, or any clone of it, has been cancelled.
    #[ must_use ]
    pub fn is_cancelled( &self ) -> bool
    {
      self.shared.cancelled.load( Ordering::Acquire )
    }

    /// A future that completes once this token is cancelled — immediately, if it already is.
    pub fn cancelled( &self ) -> Cancelled
    {
      Cancelled { token : self.clone(), waiter : None }
    }
  }

  /// The future `CancellationToken::cancelled` returns.
  #[ derive( Debug ) ]
  #[ must_use = "futures do nothing unless polled" ]
  pub struct Cancelled
  {
    token : CancellationToken,
    waiter : Option< u64 >,
  }

  impl Future for Cancelled
  {
    type Output = ();

    fn poll( mut self : Pin< &mut Self >, context : &mut Context< '_ > ) -> Poll< () >
    {
      if self.token.is_cancelled()
      {
        return Poll::Ready( () );
      }
      let shared = Arc::clone( &self.token.shared );
      let mut waiters = shared.waiters();
      if shared.cancelled.load( Ordering::Acquire )
      {
        return Poll::Ready( () );
      }
      let waiter = *self.waiter.get_or_insert_with( || shared.next_waiter.fetch_add( 1, Ordering::Relaxed ) );
      waiters.insert( waiter, context.waker().clone() );
      Poll::Pending
    }
  }

  impl Drop for Cancelled
  {
    fn drop( &mut self )
    {
      if let Some( waiter ) = self.waiter
      {
        self.token.shared.waiters().remove( &waiter );
      }
    }
  }
