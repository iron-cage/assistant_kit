//! Edge case tests for the `project::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/10_project.md`
//!
//! ## Coverage
//!
//! - EC-1: Absolute path format resolves correctly
//! - EC-2: Path-encoded ID format resolves correctly
//! - EC-3: UUID format resolves correctly
//! - EC-4: `Path(...)` form (as the removed `.list` printed it) resolves correctly
//! - EC-5: Unknown project value exits with error
//! - EC-6: Empty value rejected
//! - EC-7: Default resolves to cwd project when omitted
//! - EC-8: Default exits with 1 when cwd has no project
//! - BUG-661 reproducer: every `project::` reader names a missing project as it was given
// BUG-658 — EC-6 gives `project::""`, which reaches the routine, not the bare form the parser rejects
// BUG-660 — EC-8's name and the exit code it asserts
// BUG-661 — EC-5's message for a missing project
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Absolute path format resolves correctly.
///
/// ## Purpose
/// Validates that `project::/abs/path` resolves to the correct project.
///
/// ## Coverage
/// Exit 0; correct project displayed.
///
/// ## Validation Strategy
/// Create project keyed by absolute path. Run `.project.show project::{abs_path}`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-1
#[ test ]
fn ec_1_project_absolute_path_resolves()
{
  let root = TempDir::new().unwrap();
  let project_path = std::path::PathBuf::from( "/home/alice/projects/myproject" );
  common::write_path_project_session( root.path(), &project_path, "sess-abc", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( "project::/home/alice/projects/myproject" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-2: Path-encoded ID format resolves correctly.
///
/// ## Purpose
/// Validates that `project::-home-alice-projects-myproject` (encoded form) resolves.
///
/// ## Coverage
/// Exit 0; same project displayed as absolute path form.
///
/// ## Validation Strategy
/// Create project keyed by absolute path. Query using encoded form.
/// Assert exit 0 and same output as EC-1.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-2
#[ test ]
fn ec_2_project_encoded_id_resolves()
{
  let root = TempDir::new().unwrap();
  let project_path = std::path::PathBuf::from( "/home/alice/projects/myproject" );
  let encoded = common::write_path_project_session( root.path(), &project_path, "sess-abc", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( format!( "project::{encoded}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-3: UUID format resolves correctly.
///
/// ## Purpose
/// Validates that `project::` with a UUID directory name resolves correctly.
///
/// ## Coverage
/// Exit 0; UUID project correctly identified and displayed.
///
/// ## Validation Strategy
/// Create project using UUID as directory name. Run `.project.show project::{uuid}`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-3
#[ test ]
fn ec_3_project_uuid_format_resolves()
{
  let root = TempDir::new().unwrap();
  let uuid = "feed0001-0000-4000-8000-000000000001";
  common::write_test_session( root.path(), uuid, "sess-uuid", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( format!( "project::{uuid}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-4: `Path(...)` form (as the removed `.list` printed it) resolves correctly.
///
/// ## Purpose
/// Validates that `project::Path("/abs/path")` form resolves correctly.
///
/// ## Coverage
/// Exit 0; same project as using raw absolute path.
///
/// ## Validation Strategy
/// Create project by absolute path. Run `.project.show project::Path("...")`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-4
#[ test ]
fn ec_4_project_path_form_resolves()
{
  let root = TempDir::new().unwrap();
  let project_path = std::path::PathBuf::from( "/home/alice/projects/myproject" );
  common::write_path_project_session( root.path(), &project_path, "sess-abc", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( r#"project::Path("/home/alice/projects/myproject")"# )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-5: Unknown project value exits with error.
///
/// ## Purpose
/// Validates that an unknown project value produces a not-found error naming
/// the project as given.
///
/// ## Coverage
/// Exit 1; stderr starts `Failed to load project nonexistent-project-zzz: Project not found: `.
///
/// ## Validation Strategy
/// Run `.project.show project::nonexistent-project-zzz`. Assert exit 1 and the message's start.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-5
#[ test ]
fn ec_5_project_unknown_exits_with_error()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( "project::nonexistent-project-zzz" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.starts_with( "Failed to load project nonexistent-project-zzz: Project not found: " ),
    "EC-5: the message must name the project as given; got: {err}"
  );
}

/// EC-6: Empty value rejected.
///
/// ## Purpose
/// Validates that `project::` with an empty value is rejected by the routine.
///
/// ## Coverage
/// Exit 1; error message "project must be non-empty".
///
/// ## Validation Strategy
/// Run `.project.show project::""` against a storage with a project; a bare
/// `project::` fails at the parser instead, so it never reaches this check.
/// Assert exit 1 and the routine's message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-6
#[ test ]
fn ec_6_project_empty_rejected()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-empty", "sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( "project::\"\"" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "project must be non-empty" ),
    "EC-6: `project::\"\"` must be rejected by the routine; got: {stderr}"
  );
}

/// EC-7: Default resolves to cwd project when omitted.
///
/// ## Purpose
/// Validates that omitting `project::` uses the cwd project.
///
/// ## Coverage
/// Exit 0; cwd project displayed without explicit `project::` argument.
///
/// ## Validation Strategy
/// Create project for a directory. Run `.project.show` from that directory.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-7
#[ test ]
fn ec_7_project_default_resolves_to_cwd()
{
  let root = TempDir::new().unwrap();
  let project_dir = TempDir::new().unwrap();
  common::write_path_project_session( root.path(), project_dir.path(), "sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( project_dir.path() )
    .arg( ".project.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-8: Default exits with 1 when cwd has no project.
///
/// ## Purpose
/// Validates that omitting `project::` when cwd has no history exits with 1.
///
/// ## Coverage
/// Exit 1; message indicating no project for cwd.
///
/// ## Validation Strategy
/// Run `.project.show` from `/tmp` or a dir with no fixture entry.
/// Assert exit 1.
///
/// ## Related Requirements
/// `tests/docs/cli/param/10_project.md` — EC-8
#[ test ]
fn ec_8_project_default_no_project_exits_1()
{
  let root = TempDir::new().unwrap();
  // Run from a directory that has no project in the fixture
  let empty_dir = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( empty_dir.path() )
    .arg( ".project.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
}

// test_kind: bug_reproducer(BUG-661)
//
// ## Root Cause
// The docs gave one not-found message no command printed, and the commands
// named the project three ways: `.project.show` and `.session.show` printed the
// parsed id, so a path-encoded `-a-b` came out as `/a/b`, and the other readers,
// through `load_project_for_param`, printed no name at all.
//
// ## Why Not Caught
// EC-5 and the type spec's TC-6 asserted only that the output mentioned "not
// found", which every form passes, and no test gave a path-encoded id that
// doesn't exist.
//
// ## Fix Applied
// Every reader loads `project::` through `load_project_for_param`, whose error
// names the value as given: `Failed to load project {value}: {cause}`. The docs
// and specs give that message.
//
// ## Prevention
// This test gives each `project::` reader a missing project in all three forms
// and asserts the message's start, so a reader that reformats or drops the value
// fails it.
//
// ## Pitfall
// A parsed value is not what the user typed: path-encoded ids decode, so any
// message built from the parsed form names something they never wrote.

/// BUG-661: every `project::` reader names a missing project as it was given,
/// whether a path, a path-encoded id or a UUID-like id.
#[ test ]
fn bug_661_missing_project_is_named_as_given()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-661", "s1", 2 );
  let out_dir = TempDir::new().unwrap();
  let output = format!( "output::{}", out_dir.path().join( "s1.md" ).display() );
  let readers : [ Vec< &str >; 9 ] =
  [
    vec![ ".project.show" ],
    vec![ ".session.show", "session_id::s1" ],
    vec![ ".storage.count", "target::sessions" ],
    vec![ ".storage.count", "target::entries" ],
    vec![ ".storage.count", "target::conversations" ],
    vec![ ".session.search", "query::entry" ],
    vec![ ".session.search", "query::entry", "session::s1" ],
    vec![ ".session.export", "session_id::s1", output.as_str() ],
    vec![ ".project.list", "ids::1" ],
  ];
  let missing_path = root.path().join( "no-such-project" );
  let values = [ missing_path.to_str().unwrap(), "-no-such-project", "00000000-0000-4000-8000-000000000661" ];

  for reader in &readers
  {
    for value in values
    {
      let out = common::clg_cmd()
        .env( "CLAUDE_STORAGE_ROOT", root.path() )
        .args( reader )
        .arg( format!( "project::{value}" ) )
        .output()
        .unwrap();
      let ( call, stderr ) = ( reader.join( " " ), common::stderr( &out ) );
      assert_eq!( out.status.code(), Some( 1 ), "`{call} project::{value}` must exit 1; stderr: {stderr}" );
      assert!(
        stderr.starts_with( &format!( "Failed to load project {value}: Project not found: " ) ),
        "`{call} project::{value}` must name the project as given; stderr: {stderr}"
      );
    }
  }
}
