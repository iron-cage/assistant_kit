//! Edge case tests for the `session_id::` parameter (direct identifier).
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/14_session_id.md`
//!
//! ## Coverage
//!
//! - EC-1: Named session ID (e.g., -`default_topic`) accepted
//! - EC-2: UUID session ID accepted
//! - EC-3: Empty value rejected
//! - EC-4: Unknown session ID exits with error
//! - EC-5: Required in .session.export — missing exits with 1
//! - EC-6: Required in `.session.show` — absent is rejected
//! - EC-7: Whitespace-only value rejected
// BUG-659 — EC-3 gives `session_id::""`; EC-3 and EC-7 assert the check's own message
// BUG-661 — EC-4's message for a missing session
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Named session ID (e.g., -`default_topic`) accepted.
///
/// ## Purpose
/// Validates that a named session ID is accepted in .session.show.
///
/// ## Coverage
/// Exit 0; content from -`default_topic` session displayed.
///
/// ## Validation Strategy
/// Create session "-`default_topic`". Run `.session.show session_id::-default_topic`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/14_session_id.md` — EC-1
#[ test ]
fn ec_1_session_id_named_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-sid", "-default_topic", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-sid" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.is_empty(),
    "EC-1: named session_id must produce output; got empty"
  );
}

/// EC-2: UUID session ID accepted.
///
/// ## Purpose
/// Validates that a UUID-format session ID is accepted in .session.show.
///
/// ## Coverage
/// Exit 0; content from UUID session displayed.
///
/// ## Validation Strategy
/// Create session with UUID name. Run `.session.show session_id::{uuid}`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/14_session_id.md` — EC-2
#[ test ]
fn ec_2_session_id_uuid_accepted()
{
  let root = TempDir::new().unwrap();
  let uuid = "feed0001-0000-4000-8000-000000000001";
  common::write_test_session( root.path(), "proj-sid2", uuid, 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( format!( "session_id::{uuid}" ) )
    .arg( "project::proj-sid2" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.is_empty(),
    "EC-2: UUID session_id must produce output; got empty"
  );
}

/// EC-3: Empty value rejected.
///
/// ## Purpose
/// Validates that `session_id::` with empty value is rejected.
///
/// ## Coverage
/// Exit 1; error message "`session_id` must be non-empty".
///
/// ## Validation Strategy
/// Run `.session.show` with `session_id::""`, which reaches the check; a bare `session_id::`
/// is the parser's own error. Assert exit 1 and the message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/14_session_id.md` — EC-3
#[ test ]
fn ec_3_session_id_empty_rejected()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::\"\"" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "session_id must be non-empty" ),
    "EC-3: `session_id::\"\"` must give the documented error; got: {stderr}"
  );
}

/// EC-4: Unknown session ID exits with error.
///
/// ## Purpose
/// Validates that an unknown `session_id` produces a not-found error.
///
/// ## Coverage
/// Exit 1; stderr is exactly `Session not found: -nonexistent-session-zzz`.
///
/// ## Validation Strategy
/// Run `.session.show session_id::-nonexistent-session-zzz` in project `proj-sid4`.
/// Assert exit 1 and the message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/14_session_id.md` — EC-4
#[ test ]
fn ec_4_session_id_unknown_exits_with_error()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-sid4", "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-nonexistent-session-zzz" )
    .arg( "project::proj-sid4" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert_eq!(
    common::stderr( &out ), "Session not found: -nonexistent-session-zzz\n",
    "EC-4: the message must name the session as given"
  );
}

/// EC-5: Required in .session.export — missing exits with 1.
///
/// ## Purpose
/// Validates that .session.export requires `session_id::`.
///
/// ## Coverage
/// Exit 1; error about missing `session_id::` for .session.export.
///
/// ## Validation Strategy
/// Create fixture. Run `.session.export output::...` with no `session_id`.
/// Assert exit 1 and error mentions `session_id`.
///
/// ## Related Requirements
/// `tests/docs/cli/param/14_session_id.md` — EC-5
#[ test ]
fn ec_5_session_id_required_in_export()
{
  let root = TempDir::new().unwrap();
  let out_dir = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-sid5", "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.export" )
    .arg( format!( "output::{}", out_dir.path().join( "out.md" ).display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let combined = format!( "{}{}", common::stderr( &out ), common::stdout( &out ) );
  assert!(
    combined.contains( "session" ) || combined.contains( "output" ),
    "EC-5: error must mention session_id or output requirement; got: {combined}"
  );
}

/// EC-6: Required in `.session.show` — absent is rejected.
///
/// ## Purpose
/// Validates that omitting `session_id::` in `.session.show` is an argument
/// error rather than a fallback. The project-level view that `.show` once
/// rendered without `session_id::` is now its own command, `.project.show`.
///
/// ## Coverage
/// Exit 1; the missing-argument error names `session_id`.
///
/// ## Validation Strategy
/// Create project with session. Run `.session.show` from project dir with no
/// `session_id`. Assert exit 1 and the missing-argument error on stderr.
///
/// ## Related Requirements
/// `tests/docs/cli/param/14_session_id.md` — EC-6
#[ test ]
fn ec_6_session_id_required_in_session_show()
{
  let root = TempDir::new().unwrap();
  let project_dir = TempDir::new().unwrap();
  common::write_path_project_session( root.path(), project_dir.path(), "sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( project_dir.path() )
    .arg( ".session.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "The required argument 'session_id' is missing" ),
    "EC-6: .session.show without session_id:: must name the missing argument; stderr: {}",
    common::stderr( &out )
  );
}

/// EC-7: Whitespace-only value rejected.
///
/// ## Purpose
/// Validates that a whitespace-only `session_id` value is rejected.
///
/// ## Coverage
/// Exit 1; error message "`session_id` must be non-empty".
///
/// ## Validation Strategy
/// Run `.session.show` with `session_id::` given three spaces, against an empty storage root of
/// its own. Assert exit 1 and the check's message: a failed lookup also names the session.
///
/// ## Related Requirements
/// `tests/docs/cli/param/14_session_id.md` — EC-7
#[ test ]
fn ec_7_session_id_whitespace_only_rejected()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::   " )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "session_id must be non-empty" ),
    "EC-7: a spaces-only `session_id::` must give the documented error; got: {stderr}"
  );
}
