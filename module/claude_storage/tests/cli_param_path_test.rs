//! Edge case tests for the `path::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/09_path.md`
//!
//! ## Coverage
//!
//! - EC-1: Absolute path accepted in .storage.show
//! - EC-2: ~ prefix expanded in .storage.show
//! - EC-3: Relative path accepted in .project.exists
//! - EC-4: Empty value rejected
//! - EC-5, EC-6: removed with `.list` (task 633); the IDs stay retired
//! - EC-7: Default in .project.exists resolves to cwd
//! - EC-8: Nonexistent path in .project.exists exits with code 1 (not error)
// BUG-658 — EC-4 gives `path::""`, which reaches the routine, not the bare form the parser rejects
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Absolute path accepted in .storage.show.
///
/// ## Purpose
/// Validates that an absolute path for `path::` is accepted in .storage.show.
///
/// ## Coverage
/// Exit 0; status output references the given absolute path.
///
/// ## Validation Strategy
/// Create a storage root. Run `.storage.show path::{abs_path}`. Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/09_path.md` — EC-1
#[ test ]
fn ec_1_path_absolute_accepted_in_status()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-path", "sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .arg( format!( "path::{}", root.path().display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-2: ~ prefix expanded in .storage.show.
///
/// ## Purpose
/// Validates that `path::~/.claude/` is tilde-expanded in .storage.show.
///
/// ## Coverage
/// Exit 0; ~ expanded correctly and storage at that path reported.
///
/// ## Validation Strategy
/// Set HOME to a temp dir. Run `.storage.show path::~/.claude/`. Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/09_path.md` — EC-2
#[ test ]
fn ec_2_path_tilde_expanded_in_status()
{
  let home = TempDir::new().unwrap();
  // Create the .claude directory so status has something to report
  std::fs::create_dir_all( home.path().join( ".claude" ) ).unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".storage.show" )
    .arg( "path::~/.claude/" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-3: Relative path accepted in .project.exists.
///
/// ## Purpose
/// Validates that a relative path for `path::` is accepted in .project.exists.
///
/// ## Coverage
/// Exit 1 (no history for this path); relative path format accepted.
///
/// ## Validation Strategy
/// Create fixture. Run `.project.exists path::subdir/project`.
/// Assert exit 1 (not-found is acceptable; format not rejected).
///
/// ## Related Requirements
/// `tests/docs/cli/param/09_path.md` — EC-3
#[ test ]
fn ec_3_path_relative_accepted_in_exists()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-path3", "sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.exists" )
    .arg( "path::subdir/project" )
    .output()
    .unwrap();

  // Exit 1 = not found (expected); exit 2+ = format error (not expected)
  let code = out.status.code().unwrap_or( -1 );
  assert!(
    code == 0 || code == 1,
    "EC-3: relative path must not cause a format-validation error (exit 2+); got exit {code}"
  );
}

/// EC-4: Empty value rejected.
///
/// ## Purpose
/// Validates that `path::` with an empty value is rejected by the routine.
///
/// ## Coverage
/// Exit 1; error message "path must be non-empty".
///
/// ## Validation Strategy
/// Run `.storage.show path::""`; a bare `path::` fails at the parser instead, so it
/// never reaches this check. Assert exit 1 and the routine's message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/09_path.md` — EC-4
#[ test ]
fn ec_4_path_empty_rejected()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .arg( "path::\"\"" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "path must be non-empty" ),
    "EC-4: `path::\"\"` must be rejected by the routine; got: {stderr}"
  );
}

/// EC-7: Default in .project.exists resolves to cwd.
///
/// ## Purpose
/// Validates that omitting `path::` in .project.exists uses cwd as the project path.
///
/// ## Coverage
/// Exit 0; cwd project recognized as having history.
///
/// ## Validation Strategy
/// Create fixture for a known path. Run `.project.exists` from that path.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/09_path.md` — EC-7
#[ test ]
fn ec_7_path_default_resolves_to_cwd()
{
  let home = TempDir::new().unwrap();
  let project_dir = TempDir::new().unwrap();
  // The implementation uses ~/.claude as the default storage root.
  // Set HOME so that storage writes to the temp home dir.
  let storage_root = home.path().join( ".claude" );
  common::write_path_project_session(
    &storage_root,
    project_dir.path(),
    "sess",
    2,
  );

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .current_dir( project_dir.path() )
    .arg( ".project.exists" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "sessions exist" ),
    "EC-7: cwd with history must report 'sessions exist'; got: {output}"
  );
}

/// EC-8: Nonexistent path in .project.exists exits with code 1 (not error).
///
/// ## Purpose
/// Validates that .project.exists with a nonexistent path exits 1 gracefully.
///
/// ## Coverage
/// Exit 1; graceful not-found message (not a crash or exception).
///
/// ## Validation Strategy
/// Run `.project.exists path::/tmp/nonexistent-dir-xyzabc`. Assert exit 1
/// and no stack trace in stderr.
///
/// ## Related Requirements
/// `tests/docs/cli/param/09_path.md` — EC-8
#[ test ]
fn ec_8_path_nonexistent_exists_exits_1()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.exists" )
    .arg( "path::/tmp/nonexistent-dir-xyzabc-clg-test" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    !err.contains( "panic" ) && !err.contains( "thread" ),
    "EC-8: nonexistent path must produce graceful not-found, not a panic; got: {err}"
  );
}
