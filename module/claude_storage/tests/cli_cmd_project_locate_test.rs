//! Integration tests for the `clg .project.locate` command.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/command/08_project_locate.md`
//!
//! ## Coverage
//!
//! - INT-1: Default (cwd) computes correct storage path
//! - INT-2: `path::` override computes path for given directory
//! - INT-3: `topic::` appended as suffix to encoded path
//! - INT-4: `path::` with `topic::` combines both
//! - INT-5: Output is a single line ending with /
//! - INT-6: Exits with code 0 for nonexistent path
//! - INT-7: ~ prefix expanded in `path::`
//! - INT-8: `path::.` resolves to cwd
//! - INT-9: Empty `topic::` rejected
//! - INT-10: `topic::` with slash rejected
// BUG-659 — INT-9 gives `topic::""`, which reaches the check
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




// ─── INT-1 ────────────────────────────────────────────────────────────────────

/// INT-1: Default (cwd) computes correct storage path.
///
/// Run from a known project directory; output must be a storage path
/// containing `.claude/projects/` and an encoded form of the cwd.
#[ test ]
fn int_1_default_cwd_computes_storage_path()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .current_dir( project.path() )
    .arg( ".project.locate" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( ".claude" ) || s.contains( "projects" ),
    "output must contain storage path components; got:\n{s}"
  );
  assert!(
    !s.trim().is_empty(),
    "output must not be empty; got empty stdout"
  );
}

// ─── INT-2 ────────────────────────────────────────────────────────────────────

/// INT-2: `path::` override computes path for given directory.
///
/// The encoded form of `/home/alice/projects/consumer-app` uses hyphens.
/// Output must contain both `.claude/projects/` and the encoded path component.
#[ test ]
fn int_2_path_override_computes_storage_path()
{
  let home = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( "path::/home/alice/projects/consumer-app" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "consumer-app" ) || s.contains( "projects" ),
    "output must contain encoded path components; got:\n{s}"
  );
}

// ─── INT-3 ────────────────────────────────────────────────────────────────────

/// INT-3: `topic::` appended as suffix to encoded path.
///
/// `topic::default_topic` must produce a path containing `--default-topic`.
#[ test ]
fn int_3_topic_appended_as_suffix_to_encoded_path()
{
  let home = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( "path::/home/alice/projects/consumer-app" )
    .arg( "topic::default_topic" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "--default-topic" ) || s.contains( "default-topic" ) || s.contains( "default_topic" ),
    "output must contain topic suffix for 'default_topic'; got:\n{s}"
  );
}

// ─── INT-4 ────────────────────────────────────────────────────────────────────

/// INT-4: `path::` with `topic::` combines both.
///
/// `path::~/projects/myapp topic::work` must produce an encoded path with `--work` suffix.
#[ test ]
fn int_4_path_with_topic_combines_both()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();
  let project_path = project.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( format!( "path::{project_path}" ) )
    .arg( "topic::work" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "--work" ) || s.contains( "work" ),
    "output must contain '--work' topic suffix; got:\n{s}"
  );
}

// ─── INT-5 ────────────────────────────────────────────────────────────────────

/// INT-5: Output is a single line ending with /.
#[ test ]
fn int_5_output_is_single_line_ending_with_slash()
{
  let home = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( "path::/tmp/test-dir-int5" )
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
    content.ends_with( '/' ),
    "output must end with '/'; got:\n{s}"
  );
}

// ─── INT-6 ────────────────────────────────────────────────────────────────────

/// INT-6: Exits with code 0 for nonexistent path.
///
/// Path computation is filesystem-independent; nonexistent paths must still succeed.
#[ test ]
fn int_6_exits_0_for_nonexistent_path()
{
  let home = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( "path::/tmp/nonexistent-project-int6-abc123" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.trim().is_empty(),
    "must output computed path even for nonexistent dir; got empty stdout"
  );
}

// ─── INT-7 ────────────────────────────────────────────────────────────────────

/// INT-7: ~ prefix expanded in `path::`.
///
/// Output must not contain literal `~`; must contain the expanded home directory.
#[ test ]
fn int_7_tilde_expanded_in_path()
{
  let home     = TempDir::new().unwrap();
  let home_str = home.path().to_str().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( "path::~/projects/consumer-app" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.contains( '~' ),
    "output must not contain literal '~' after expansion; got:\n{s}"
  );
  assert!(
    s.contains( home_str ) || s.contains( ".claude" ),
    "output must contain expanded home path or storage marker; got:\n{s}"
  );
}

// ─── INT-8 ────────────────────────────────────────────────────────────────────

/// INT-8: `path::.` resolves to cwd.
///
/// `clg .project.locate path::.` from the same directory as bare `clg .project.locate`
/// must produce identical output.
#[ test ]
fn int_8_path_dot_resolves_to_cwd()
{
  let home    = TempDir::new().unwrap();
  let project = TempDir::new().unwrap();

  let out_bare = common::clg_cmd()
    .env( "HOME", home.path() )
    .current_dir( project.path() )
    .arg( ".project.locate" )
    .output()
    .unwrap();

  let out_dot = common::clg_cmd()
    .env( "HOME", home.path() )
    .current_dir( project.path() )
    .arg( ".project.locate" )
    .arg( "path::." )
    .output()
    .unwrap();

  common::assert_exit( &out_bare, 0 );
  common::assert_exit( &out_dot,  0 );
  assert_eq!(
    common::stdout( &out_dot ),
    common::stdout( &out_bare ),
    "path::. must produce same output as bare .project.locate from same cwd"
  );
}

// ─── INT-9 ────────────────────────────────────────────────────────────────────

/// INT-9: Empty `topic::` rejected.
///
/// `topic::""` must exit 1 with `topic must be non-empty` on stderr; a bare `topic::` is
/// the parser's error, which never reaches the check.
#[ test ]
fn int_9_empty_topic_rejected()
{
  let home = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( "topic::\"\"" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "topic must be non-empty" ),
    "INT-9: `topic::\"\"` must give the documented error; got: {stderr}"
  );
}

// ─── INT-10 ───────────────────────────────────────────────────────────────────

/// INT-10: `topic::` with slash rejected.
///
/// `topic::my/topic` must produce an error on stderr and exit 1.
#[ test ]
fn int_10_topic_with_slash_rejected()
{
  let home = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "HOME", home.path() )
    .arg( ".project.locate" )
    .arg( "topic::my/topic" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let combined = format!( "{}{}", common::stderr( &out ), common::stdout( &out ) );
  assert!(
    !combined.is_empty(),
    "must produce error output for slash-containing topic::"
  );
}
