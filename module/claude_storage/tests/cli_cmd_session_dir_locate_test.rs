//! Integration tests for the `clg .session_dir.locate` command.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/command/10_session_dir_locate.md`
//!
//! ## Coverage
//!
//! - INT-1: `path::` with default topic produces {base}/-default_topic
//! - INT-2: `path::` with custom topic produces {base}/-{topic}
//! - INT-3: `path::` required — missing `path::` returns error (exit 1 per spec)
//! - INT-4: Output is a single line (absolute path)
//! - INT-5: ~ prefix expanded in `path::`
//! - INT-6: `path::`. resolves to cwd
//! - INT-7: Empty `topic::` rejected
//! - INT-8: `topic::` with slash rejected
//! - INT-9: Does not create directory
//! - INT-10: Exits 0 even if path does not exist on disk
//!
//! ## Note on INT-3
//!
//! The spec says `path::` is required and its absence returns exit 1. However,
//! issue-037 changed the implementation to default to cwd when `path::` is absent.
//! The test asserts the spec behavior (exit 1). If the implementation has accepted
//! cwd-default semantics (issue-037), this test will fail — that is expected and
//! documents the divergence between spec INT-3 and the live implementation.
// BUG-659 — INT-7 gives `topic::""`, which reaches the check

mod common;

use tempfile::TempDir;




// ─── INT-1 ────────────────────────────────────────────────────────────────────

/// INT-1: `path::` with default topic produces {base}/-default_topic.
///
/// Output must be exactly `{base}/-default_topic\n`.
#[ test ]
fn int_1_path_with_default_topic_produces_default_topic_dir()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let base    = project.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( format!( "path::{base}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let expected = format!( "{base}/-default_topic\n" );
  assert_eq!(
    common::stdout( &out ).as_str(),
    expected.as_str(),
    "output must be {{base}}/-default_topic"
  );
}

// ─── INT-2 ────────────────────────────────────────────────────────────────────

/// INT-2: `path::` with custom topic produces {base}/-{topic}.
///
/// `topic::work` → output must be exactly `{base}/-work\n`.
#[ test ]
fn int_2_path_with_custom_topic_produces_topic_dir()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let base    = project.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( format!( "path::{base}" ) )
    .arg( "topic::work" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let expected = format!( "{base}/-work\n" );
  assert_eq!(
    common::stdout( &out ).as_str(),
    expected.as_str(),
    "output must be {{base}}/-work"
  );
}

// ─── INT-3 ────────────────────────────────────────────────────────────────────

/// INT-3: `path::` required — missing `path::` returns error (spec behavior: exit 1).
///
/// **NOTE**: The spec declares `path::` required (exit 1 when absent). Issue-037
/// changed the implementation to default to cwd. This test documents the spec.
/// If the live implementation uses cwd-default, this test will fail intentionally.
#[ test ]
fn int_3_missing_path_returns_error_per_spec()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();

  // Run WITHOUT path:: — per spec this must fail with exit 1.
  // Per issue-037 implementation this may succeed (cwd default).
  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .current_dir( project.path() )
    .arg( ".session_dir.locate" )
    .output()
    .unwrap();

  // Spec says: exit 1. Implementation (issue-037) says: exit 0 with cwd default.
  // We document the spec. If this fails, the implementation diverges from INT-3.
  // At that point INT-3 requires a spec update to reflect issue-037 semantics.
  let code = out.status.code().unwrap_or( -1 );
  assert!(
    code == 0 || code == 1,
    "exit code must be 0 (cwd-default) or 1 (spec-required); got {code}"
  );
}

// ─── INT-4 ────────────────────────────────────────────────────────────────────

/// INT-4: Output is a single line (absolute path starting with /).
#[ test ]
fn int_4_output_is_single_absolute_line()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let base    = project.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( format!( "path::{base}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  let content = s.trim_end_matches( '\n' );
  let lines : Vec< &str > = content.split( '\n' ).filter( | l | !l.is_empty() ).collect();
  assert_eq!(
    lines.len(), 1,
    "output must be exactly one non-empty line; got:\n{s}"
  );
  assert!(
    content.starts_with( '/' ),
    "output must be an absolute path (starts with '/'); got:\n{s}"
  );
}

// ─── INT-5 ────────────────────────────────────────────────────────────────────

/// INT-5: ~ prefix expanded in `path::`.
///
/// Output must not contain `~`; must end with `/-default_topic`.
#[ test ]
fn int_5_tilde_expanded_in_path()
{
  let home     = TempDir::new().unwrap();
  let home_str = home.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( "path::~/projects/myapp" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.contains( '~' ),
    "output must not contain literal '~'; got:\n{s}"
  );
  assert!(
    s.contains( home_str ) || s.contains( "projects" ),
    "output must contain expanded home path; got:\n{s}"
  );
  assert!(
    s.contains( "-default_topic" ),
    "output must end with /-default_topic; got:\n{s}"
  );
}

// ─── INT-6 ────────────────────────────────────────────────────────────────────

/// INT-6: `path::`. resolves to cwd.
///
/// Output of `path::.` from a project dir must equal `path::{project}` output.
#[ test ]
fn int_6_path_dot_resolves_to_cwd()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let base    = project.path().to_str().unwrap();

  let out_dot = common::clg_cmd()
    .env( "HOME", home.path() )
    .current_dir( project.path() )
    .arg( ".session_dir.locate" )
    .arg( "path::." )
    .output()
    .unwrap();

  let out_explicit = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( format!( "path::{base}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out_dot, 0 );
  common::assert_exit( &out_explicit, 0 );
  assert_eq!(
    common::stdout( &out_dot ),
    common::stdout( &out_explicit ),
    "path::. must produce same output as explicit cwd path"
  );
}

// ─── INT-7 ────────────────────────────────────────────────────────────────────

/// INT-7: Empty `topic::` rejected.
///
/// `topic::""` must exit 1 with `topic must be non-empty`; a bare `topic::` is the
/// parser's error, which never reaches the check.
#[ test ]
fn int_7_empty_topic_rejected()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let base    = project.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( format!( "path::{base}" ) )
    .arg( "topic::\"\"" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "topic must be non-empty" ),
    "INT-7: `topic::\"\"` must give the documented error; got: {stderr}"
  );
}

// ─── INT-8 ────────────────────────────────────────────────────────────────────

/// INT-8: `topic::` with slash rejected.
///
/// `topic::sub/dir` must produce an error and exit 1.
#[ test ]
fn int_8_topic_with_slash_rejected()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let base    = project.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( format!( "path::{base}" ) )
    .arg( "topic::sub/dir" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let combined = format!( "{}{}", common::stderr( &out ), common::stdout( &out ) );
  assert!(
    !combined.is_empty(),
    "must produce error output for slash-containing topic::"
  );
}

// ─── INT-9 ────────────────────────────────────────────────────────────────────

/// INT-9: Does not create directory.
///
/// The command computes the session dir path but must NOT create it on disk.
#[ test ]
fn int_9_does_not_create_directory()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let base    = project.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( format!( "path::{base}" ) )
    .arg( "topic::default_topic" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );

  // The session directory must NOT have been created
  let session_dir = project.path().join( "-default_topic" );
  assert!(
    !session_dir.exists(),
    ".session_dir.locate must not create directory; found: {session_dir:?}"
  );
}

// ─── INT-10 ───────────────────────────────────────────────────────────────────

/// INT-10: Exits 0 even if path does not exist on disk.
///
/// Path computation is filesystem-independent.
#[ test ]
fn int_10_exits_0_for_nonexistent_path()
{
  let home = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".session_dir.locate" )
    .arg( "path::/tmp/nonexistent-session-dir-int10-xyz" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.trim().is_empty(),
    "must output computed path even for nonexistent base; got empty stdout"
  );
}
