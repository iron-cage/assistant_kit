//! The exit code a failed command ends the one-shot process with.
//!
//! A command that fails exits 1, unless its `Exit` line in `docs/cli/command/`
//! gives 2 for that failure, as for a missing project or storage root, or a
//! storage read error, which `storage::storage_error` tells from the failure's
//! cause. unilang hands a failed routine's error to the caller as text only, so
//! the code can't travel inside the error: a routine records it here through
//! [`exit_2_error`] and returns the error as usual, and `execute_oneshot` exits
//! with [`failure_exit_code`]. The REPL never reads it: a failed line prints its
//! error, and the session goes on.
//!
//! A routine never exits the process itself: the REPL runs every line's routine
//! in the REPL's own process, so an exit there ends the whole session (BUG-662).
// BUG-662 — how a miss gets its exit code 2
// BUG-665 — a storage read error is among the failures that exit 2

use core::sync::atomic::{ AtomicI32, Ordering };
use unilang::{ ErrorData, ErrorCode };

/// The code the current command's failure exits with; 1 unless a routine
/// recorded 2 through [`exit_2_error`].
static FAILURE_EXIT_CODE : AtomicI32 = AtomicI32::new( 1 );

/// The error of a command whose documented exit code is 2, for the routine to
/// return; the one-shot process then exits 2 instead of 1.
#[ must_use ]
pub( crate ) fn exit_2_error( message : String ) -> ErrorData
{
  FAILURE_EXIT_CODE.store( 2, Ordering::Relaxed );
  ErrorData::new( ErrorCode::InternalError, message )
}

/// The exit code for the command that just failed.
#[ must_use ]
pub( crate ) fn failure_exit_code() -> i32
{
  FAILURE_EXIT_CODE.load( Ordering::Relaxed )
}
