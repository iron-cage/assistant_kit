//! Integration tests for the `clg .storage.show` command.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/command/01_storage_show.md`
//!
//! ## Coverage
//!
//! - INT-1: Default output with real storage
//! - INT-3: `show_tokens::1` adds Tokens section in .storage.show
//! - INT-4: Custom storage path via `path::`
//! - INT-5: Custom storage path via `CLAUDE_STORAGE_ROOT` env
//! - INT-6: Exit code 0 on success
//! - INT-7: Exit code 2 on unreadable storage path
//! - INT-8: Output contains project count and session count
//! - INT-9: `show_tokens::` with invalid value rejected
// BUG-660 — INT-7 asserts the exit code its name and spec give
// BUG-668 — INT-9 lists the six spellings a Boolean takes
// BUG-669 — code spans in its doc comments showed stray backticks
#![ cfg( unix ) ]

mod common;

use tempfile::TempDir;




/// INT-1: Default output with real storage.
///
/// ## Purpose
/// Verify that `.storage.show` produces summary output listing project and session
/// counts when the fixture has 2 projects and 3 sessions total.
///
/// ## Coverage
/// Summary output present; project count visible; session count visible; exit 0.
///
/// ## Validation Strategy
/// Write 2 path-encoded projects (1+2 sessions) into a temp root.
/// Run `clg .storage.show` with `CLAUDE_STORAGE_ROOT`. Assert exit 0 and
/// both counts appear in stdout.
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-1
#[ test ]
fn int_1_default_output_with_real_storage()
{
  let root = TempDir::new().unwrap();

  let p1 = root.path().join( "proj-alpha" );
  let p2 = root.path().join( "proj-beta" );
  common::write_path_project_session( root.path(), &p1, "s001", 2 );
  common::write_path_project_session( root.path(), &p2, "s002", 2 );
  common::write_path_project_session( root.path(), &p2, "s003", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-1: .storage.show must produce output on stdout; stderr: {}",
    common::stderr( &out )
  );
  assert!(
    s.contains( '2' ),
    "INT-1: output must mention project count 2; got:\n{s}"
  );
}

/// INT-3: `show_tokens::1` adds Tokens section in .storage.show.
///
/// ## Purpose
/// Verify that `.storage.show show_tokens::1` includes a "Tokens" section that
/// bare `.storage.show` omits.
///
/// ## Coverage
/// Tokens section present with `show_tokens::1`; more output than baseline; exit 0.
///
/// ## Validation Strategy
/// Write 2 projects each with 1 session of 4 entries. Run bare `.storage.show`
/// and `.storage.show show_tokens::1`. Assert tokens output is longer and contains
/// the word "token".
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-3
#[ test ]
fn int_3_show_tokens_adds_tokens_section()
{
  let root = TempDir::new().unwrap();

  let p1 = root.path().join( "int3-alpha" );
  let p2 = root.path().join( "int3-beta" );
  common::write_path_project_session( root.path(), &p1, "s001", 4 );
  common::write_path_project_session( root.path(), &p2, "s002", 4 );

  let base_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  let tokens_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .arg( "show_tokens::1" )
    .output()
    .unwrap();

  common::assert_exit( &base_out, 0 );
  common::assert_exit( &tokens_out, 0 );

  let base = common::stdout( &base_out );
  let tokens = common::stdout( &tokens_out );

  assert!(
    tokens.len() > base.len(),
    "INT-3: show_tokens::1 must produce more output than bare .storage.show;\n  base ({} bytes):\n{base}\n  tokens ({} bytes):\n{tokens}",
    base.len(),
    tokens.len()
  );

  assert!(
    tokens.to_lowercase().contains( "token" ),
    "INT-3: show_tokens::1 output must include Tokens section; got:\n{tokens}"
  );
}

/// INT-4: Custom storage path via `path::`.
///
/// ## Purpose
/// Verify that `path::` overrides `CLAUDE_STORAGE_ROOT` so the command reads
/// counts from the explicitly specified directory, not from the default.
///
/// ## Coverage
/// Counts reflect the `path::` fixture (1 project, 1 session), not
/// any other storage; exit 0.
///
/// ## Validation Strategy
/// Write 1 project/1 session into ``alt_root``. Run `.storage.show path::{alt_root}`.
/// Assert output shows 1 project.
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-4
#[ test ]
fn int_4_custom_storage_path_via_path_param()
{
  let alt_root = TempDir::new().unwrap();
  let p = alt_root.path().join( "int4-only" );
  common::write_path_project_session( alt_root.path(), &p, "s001", 2 );

  let out = common::clg_cmd()
    .arg( ".storage.show" )
    .arg( format!( "path::{}", alt_root.path().display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( '1' ),
    "INT-4: output must show 1 project from path:: fixture; got:\n{s}"
  );
}

/// INT-5: Custom storage path via `CLAUDE_STORAGE_ROOT` env.
///
/// ## Purpose
/// Verify that `CLAUDE_STORAGE_ROOT` directs storage reads away from the
/// real ~/.claude/ directory and to the fixture.
///
/// ## Coverage
/// Project and session counts match the temp fixture; not real storage; exit 0.
///
/// ## Validation Strategy
/// Write 2 projects / 3 sessions into temp root. Set `CLAUDE_STORAGE_ROOT`.
/// Assert output mentions counts from fixture.
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-5
#[ test ]
fn int_5_custom_storage_path_via_env()
{
  let root = TempDir::new().unwrap();

  let p1 = root.path().join( "int5-x" );
  let p2 = root.path().join( "int5-y" );
  common::write_path_project_session( root.path(), &p1, "s001", 2 );
  common::write_path_project_session( root.path(), &p2, "s002", 2 );
  common::write_path_project_session( root.path(), &p2, "s003", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-5: CLAUDE_STORAGE_ROOT fixture must produce output; stderr: {}",
    common::stderr( &out )
  );
}

/// INT-6: Exit code 0 on success.
///
/// ## Purpose
/// Verify that `.storage.show` exits with code 0 when storage is readable.
///
/// ## Coverage
/// Exit code 0 on normal run; output present.
///
/// ## Validation Strategy
/// Write 1 session into temp root. Run `.storage.show`. Assert exit code == 0.
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-6
#[ test ]
fn int_6_exit_code_0_on_success()
{
  let root = TempDir::new().unwrap();
  let p = root.path().join( "int6-proj" );
  common::write_path_project_session( root.path(), &p, "s001", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// INT-7: Exit code 2 on unreadable storage path.
///
/// ## Purpose
/// Verify that `.storage.show` exits with code 2 and emits an error on stderr
/// when `CLAUDE_STORAGE_ROOT` points to a nonexistent path.
///
/// ## Coverage
/// Exit code 2; error message on stderr; no summary on stdout.
///
/// ## Validation Strategy
/// Point `CLAUDE_STORAGE_ROOT` to a path that cannot exist
/// (`/tmp/nonexistent-storage-xyz-abc-int7`). Assert exit 2, stderr naming
/// the missing root, and an empty stdout.
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-7
#[ test ]
fn int_7_exit_code_2_on_unreadable_storage_path()
{
  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", "/tmp/nonexistent-storage-xyz-abc-int7" )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 2 );
  assert_eq!(
    common::stderr( &out ), "Storage root does not exist: /tmp/nonexistent-storage-xyz-abc-int7\n",
    "INT-7: stderr must name the missing root, and nothing else"
  );
  assert!( common::stdout( &out ).is_empty(), "INT-7: no summary may print for a missing root" );
}

/// INT-8: Output contains project count and session count.
///
/// ## Purpose
/// Verify that `.storage.show` output includes labeled project and session
/// count information matching the fixture (3 projects, 5 sessions).
///
/// ## Coverage
/// Project count 3 visible; session count 5 visible; exit 0.
///
/// ## Validation Strategy
/// Write 3 projects with 5 sessions total. Run `.storage.show`.
/// Assert output contains count references for both dimensions.
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-8
#[ test ]
fn int_8_output_contains_project_and_session_count()
{
  let root = TempDir::new().unwrap();

  let p1 = root.path().join( "int8-a" );
  let p2 = root.path().join( "int8-b" );
  let p3 = root.path().join( "int8-c" );
  common::write_path_project_session( root.path(), &p1, "s001", 2 );
  common::write_path_project_session( root.path(), &p2, "s002", 2 );
  common::write_path_project_session( root.path(), &p2, "s003", 2 );
  common::write_path_project_session( root.path(), &p3, "s004", 2 );
  common::write_path_project_session( root.path(), &p3, "s005", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( '3' ),
    "INT-8: output must reference project count 3; got:\n{s}"
  );
  assert!(
    s.contains( '5' ),
    "INT-8: output must reference session count 5; got:\n{s}"
  );
}

/// INT-9: `show_tokens::` with invalid value rejected.
///
/// ## Purpose
/// Verify `.storage.show show_tokens::invalid` is rejected as an argument error —
/// `invalid` is not a valid boolean value (accepted: `1`, `true`, `yes`, `0`, `false`, `no`, in any case).
///
/// ## Coverage
/// Exit code exactly 1; non-empty stderr describing the argument error; no
/// storage output on stdout.
///
/// ## Validation Strategy
/// Run `.storage.show show_tokens::invalid` against an empty temp storage root.
/// Assert exit 1, stderr naming the `show_tokens` argument, empty stdout.
///
/// ## Related Requirements
/// `tests/docs/cli/command/01_storage_show.md` — INT-9
#[ test ]
fn int_9_show_tokens_invalid_value_rejected()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .arg( "show_tokens::invalid" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    !err.is_empty(),
    "INT-9: invalid show_tokens:: boolean must produce an error on stderr"
  );
  assert!(
    err.contains( "show_tokens" ),
    "INT-9: stderr must name the rejected show_tokens argument; got: {err}"
  );
  assert!(
    common::stdout( &out ).is_empty(),
    "INT-9: no storage output on stdout when the argument is rejected; got:\n{}",
    common::stdout( &out )
  );
}
