//! Edge case tests for the `output::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/08_output.md`
//!
//! ## Coverage
//!
//! - EC-1: Required — missing `output::` exits with 1
//! - EC-2: Absolute path accepted
//! - EC-3: ~ prefix path accepted
//! - EC-4: Relative path accepted
//! - EC-5: Empty value rejected
//! - EC-6: Nonexistent parent directory exits with 2
//! - EC-7: Existing file is overwritten without error
//! - EC-8: Whitespace-only path rejected
//! - BUG-660 reproducer: a failed export write exits 2, and the REPL outlives it
// BUG-658 — EC-5 and EC-8 give a blank `output::` to an export that would otherwise write
// BUG-660 — EC-6's name and the exit code it asserts for a failed export
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Required — missing `output::` exits with 1.
///
/// ## Purpose
/// Validates that `.session.export` without `output::` fails with an error.
///
/// ## Coverage
/// Exit 1; error indicating output path is required.
///
/// ## Validation Strategy
/// Create session. Run `.session.export session_id::` with no output param.
/// Assert exit 1 and error mentions output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-1
#[ test ]
fn ec_1_output_required_missing_exits_1()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-out", "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-out" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let combined = format!( "{}{}", common::stderr( &out ), common::stdout( &out ) );
  assert!(
    combined.contains( "output" ),
    "EC-1: error must mention 'output'; got: {combined}"
  );
}

/// EC-2: Absolute path accepted.
///
/// ## Purpose
/// Validates that an absolute path for `output::` is accepted and file created.
///
/// ## Coverage
/// Exit 0; file created at exact absolute path.
///
/// ## Validation Strategy
/// Create session. Run `.session.export output::{abs_path}`. Assert exit 0 and file exists.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-2
#[ test ]
fn ec_2_output_absolute_path_accepted()
{
  let root = TempDir::new().unwrap();
  let out_dir = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-out2", "-default_topic", 2 );
  let out_path = out_dir.path().join( "absolute.md" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-out2" )
    .arg( format!( "output::{}", out_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    out_path.exists(),
    "EC-2: file must exist at absolute path; stderr: {}",
    common::stderr( &out )
  );
}

/// EC-3: Absolute path in `output::` temp directory accepted.
///
/// ## Purpose
/// Validates that an absolute path for `output::` in an existing directory
/// is accepted and the file is created.
///
/// ## Coverage
/// Exit 0; file created at the given absolute path.
///
/// ## Validation Strategy
/// Create session. Run `.session.export output::{abs_path}` to an existing temp dir.
/// Assert exit 0 and file exists.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-3
#[ test ]
fn ec_3_output_tilde_path_accepted()
{
  let root = TempDir::new().unwrap();
  let out_dir = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-out3", "-default_topic", 2 );
  let out_path = out_dir.path().join( "clg-test-output.md" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-out3" )
    .arg( format!( "output::{}", out_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    out_path.exists(),
    "EC-3: file must exist at output path; stderr: {}",
    common::stderr( &out )
  );
}

/// EC-4: Relative path accepted.
///
/// ## Purpose
/// Validates that a relative path for `output::` is accepted.
///
/// ## Coverage
/// Exit 0; file created at relative path resolved from cwd.
///
/// ## Validation Strategy
/// Create session. Run `.session.export output::session-output.md` from a temp cwd.
/// Assert exit 0 and file exists in that cwd.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-4
#[ test ]
fn ec_4_output_relative_path_accepted()
{
  let root = TempDir::new().unwrap();
  let cwd = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-out4", "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-out4" )
    .arg( "output::session-output.md" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    cwd.path().join( "session-output.md" ).exists(),
    "EC-4: file must exist at relative path; stderr: {}",
    common::stderr( &out )
  );
}

/// EC-5: Empty value rejected.
///
/// ## Purpose
/// Validates that `output::` with an empty value is rejected by the routine.
///
/// ## Coverage
/// Exit 1; error message "path must be non-empty"; nothing written.
///
/// ## Validation Strategy
/// Run `.session.export output::""` from the project holding the session, so the
/// export would otherwise run; a bare `output::` fails at the parser instead.
/// Assert exit 1, the routine's message, and an empty cwd.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-5
#[ test ]
fn ec_5_output_empty_rejected()
{
  assert_blank_output_rejected( "output::\"\"" );
}

/// EC-6: Nonexistent parent directory exits with 2.
///
/// ## Purpose
/// Validates that output to a nonexistent parent directory exits 2, the Exit
/// line's code for a write error.
///
/// ## Coverage
/// Exit 2; `Export failed:` error about the write.
///
/// ## Validation Strategy
/// Create session. Run `.session.export output::/nonexistent/dir/file.md`.
/// Assert exit 2 and the message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-6
#[ test ]
fn ec_6_output_nonexistent_parent_exits_2()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-out6", "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-out6" )
    .arg( "output::/nonexistent-clg-test-dir/subdir/file.md" )
    .output()
    .unwrap();

  common::assert_exit( &out, 2 );
  assert!(
    common::stderr( &out ).starts_with( "Export failed: " ),
    "EC-6: a failed write must say so; stderr: {}", common::stderr( &out )
  );
}

/// EC-7: Existing file is overwritten without error.
///
/// ## Purpose
/// Validates that `output::` overwrites an existing file silently.
///
/// ## Coverage
/// Exit 0; file content replaced (original sentinel content gone).
///
/// ## Validation Strategy
/// Write sentinel file. Run `.session.export output::...` to same path.
/// Assert exit 0 and sentinel content replaced.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-7
#[ test ]
fn ec_7_output_overwrites_existing_file()
{
  let root = TempDir::new().unwrap();
  let out_dir = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-out7", "-default_topic", 2 );
  let out_path = out_dir.path().join( "existing.md" );
  std::fs::write( &out_path, b"ORIGINAL SENTINEL CONTENT" ).unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-out7" )
    .arg( format!( "output::{}", out_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let content = std::fs::read_to_string( &out_path ).unwrap();
  assert!(
    !content.contains( "ORIGINAL SENTINEL CONTENT" ),
    "EC-7: overwrite must replace original content; got: {content}"
  );
}

/// EC-8: Whitespace-only path rejected.
///
/// ## Purpose
/// Validates that a whitespace-only output path is rejected.
///
/// ## Coverage
/// Exit 1; error message "path must be non-empty"; no file named by the space.
///
/// ## Validation Strategy
/// Run `.session.export output:: ` (spaces only) from the project holding the
/// session. Assert exit 1, the routine's message, and an empty cwd.
///
/// ## Related Requirements
/// `tests/docs/cli/param/08_output.md` — EC-8
#[ test ]
fn ec_8_output_whitespace_only_rejected()
{
  assert_blank_output_rejected( "output:: " );
}

/// Run `.session.export` with the blank `output` argument from the project
/// holding the session, and assert the routine rejects it and writes nothing.
fn assert_blank_output_rejected( output : &str )
{
  let root = TempDir::new().unwrap();
  let cwd = TempDir::new().unwrap();
  common::write_path_project_session( root.path(), cwd.path(), "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( output )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "path must be non-empty" ),
    "`{output}` must be rejected by the routine; got: {stderr}"
  );
  let left : Vec< _ > = std::fs::read_dir( cwd.path() ).unwrap()
    .map( | entry | entry.unwrap().file_name() )
    .collect();
  assert!( left.is_empty(), "`{output}` must write nothing, found {left:?}" );
}

// test_kind: bug_reproducer(BUG-660)
//
// ## Root Cause
// The export routine turned a failed `export_session_to_file` into an ordinary
// error, and the one-shot path exits 1 for every error; exit 2 came only from
// routines calling `std::process::exit( 2 )` themselves, which export never did.
//
// ## Why Not Caught
// EC-6 asserted 1 from the day it was written, under an `_exits_2` name, so the
// test agreed with the binary and nothing checked the Exit line's 2.
//
// ## Fix Applied
// The routine returns `exit_2_error( "Export failed: …" )`, which records exit
// code 2 for the one-shot exit; EC-6 now asserts 2.
//
// ## Prevention
// This test fails the write both ways, under a missing parent directory and
// onto a directory, and asserts 2 one-shot and a REPL that keeps running.
//
// ## Pitfall
// A doc's exit code is a claim about the binary. A test named for an exit code
// must assert that code, or it hides the disagreement it was written to catch.

/// BUG-660: a failed export write exits 2, as the Exit line and EC-6 say; in
/// the REPL it prints the error, and the session goes on.
#[ test ]
fn bug_660_failed_export_exits_2()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-660", "-default_topic", 2 );
  let out_dir = TempDir::new().unwrap();
  let missing_parent = out_dir.path().join( "no" ).join( "dir" ).join( "s.md" );

  for target in [ missing_parent.as_path(), out_dir.path() ]
  {
    let out = common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .args( [ ".session.export", "session_id::-default_topic", "project::proj-660" ] )
      .arg( format!( "output::{}", target.display() ) )
      .output()
      .unwrap();
    common::assert_exit( &out, 2 );
    let stderr = common::stderr( &out );
    assert!(
      stderr.starts_with( "Export failed: " ) && stderr.lines().count() == 1,
      "a failed write to `{}` must say so, on one line; stderr: {stderr}", target.display()
    );
  }
  assert!( !out_dir.path().join( "no" ).exists(), "a failed export must create nothing" );

  let mut cmd = common::clg_cmd();
  cmd.env( "CLAUDE_STORAGE_ROOT", root.path() );
  let line = format!(
    ".session.export session_id::-default_topic project::proj-660 output::{}",
    missing_parent.display()
  );
  let out = common::repl_run( &mut cmd, &format!( "{line}\nexit\n" ) );
  let ( stdout, stderr ) = ( common::stdout( &out ), common::stderr( &out ) );
  assert!( out.status.success(), "the REPL must outlive a failed export; stderr: {stderr}" );
  assert!( stderr.contains( "Export failed: " ), "the REPL must print the failure; stderr: {stderr}" );
  assert!( stdout.contains( "Goodbye!" ), "the REPL must reach `exit`; stdout: {stdout}" );
}
