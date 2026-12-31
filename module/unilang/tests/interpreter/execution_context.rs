//!
//! Tests for `ExecutionContext`'s `trace_id`, `deadline`, and `cancelled` fields.
//!
//! Covers: `Default` still produces a fully-inert context (no deadline, no cancellation,
//! no trace id), `is_deadline_exceeded()` on both sides of the deadline, and that a cloned
//! context's `cancelled` flag observes a flip made through the original `Arc` after cloning —
//! the exact sharing behavior `Interpreter::run`'s per-command clone depends on.
//!
//! All tests use real implementations without mocking.

use std::sync::Arc;
use std::sync::atomic::{ AtomicBool, Ordering };
use std::time::{ Duration, Instant };
use unilang::interpreter::ExecutionContext;

/// A default-constructed context has no trace id, no deadline, and reports neither
/// exceeded nor cancelled — `Default` must remain a fully inert, backward-compatible context.
#[ test ]
fn test_default_context_is_fully_inert()
{
  let context = ExecutionContext::default();

  assert_eq!( context.trace_id, None );
  assert_eq!( context.deadline, None );
  assert!( context.cancelled.is_none() );
  assert!( !context.is_deadline_exceeded(), "No deadline set must never report exceeded" );
  assert!( !context.is_cancelled(), "No cancellation flag set must never report cancelled" );
}

/// `is_deadline_exceeded()` is false before the deadline and true after it.
#[ test ]
fn test_is_deadline_exceeded_reflects_actual_time()
{
  let mut context = ExecutionContext { deadline : Some( Instant::now() + Duration::from_secs( 60 ) ), ..Default::default() };
  assert!( !context.is_deadline_exceeded(), "A deadline 60s in the future must not be exceeded yet" );

  context.deadline = Some( Instant::now() - Duration::from_secs( 1 ) );
  assert!( context.is_deadline_exceeded(), "A deadline 1s in the past must be exceeded" );
}

/// Cloning an `ExecutionContext` with a `cancelled` flag set shares the same underlying
/// `AtomicBool` — flipping it through the original `Arc` after the clone was taken must
/// be observed by the clone, matching how `Interpreter::run` hands each routine its own
/// per-command clone while a caller may still hold the original.
#[ test ]
fn test_cloned_context_observes_cancellation_flipped_after_clone()
{
  let flag = Arc::new( AtomicBool::new( false ) );
  let original = ExecutionContext { cancelled : Some( flag.clone() ), ..Default::default() };

  let cloned = original.clone();
  assert!( !cloned.is_cancelled(), "Must not be cancelled before the flag is flipped" );

  flag.store( true, Ordering::Relaxed );

  assert!( cloned.is_cancelled(), "Clone must observe cancellation flipped through the shared Arc after cloning" );
}

/// `trace_id` is plain data that survives a clone unchanged.
#[ test ]
fn test_trace_id_survives_clone()
{
  let context = ExecutionContext { trace_id : Some( "trace-abc123".to_string() ), ..Default::default() };

  let cloned = context.clone();
  assert_eq!( cloned.trace_id.as_deref(), Some( "trace-abc123" ) );
}
