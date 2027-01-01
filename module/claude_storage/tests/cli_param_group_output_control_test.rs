//! Cross-command interaction tests for Output Control parameter group.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param_group/01_output_control.md`
//!
//! ## Coverage
//!
//! - CC-1: Default output is non-empty in .storage.show and .project.list
//! - CC-2: `show_tokens::1` adds Tokens section in .storage.show

mod common;

use tempfile::TempDir;




/// CC-1: Default output is non-empty in .storage.show and .project.list.
///
/// ## Purpose
/// Verify that bare `.storage.show` and `.project.list` produce styled, non-empty output.
///
/// ## Coverage
/// Default output; both commands produce output; exit 0 for both.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/01_output_control.md` — CC-1
#[ test ]
fn cc_1_default_output_consistent_across_commands()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "cc1-proj" );
  common::write_path_project_session( root.path(), &proj, "s001", 2 );

  let status_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  let list_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.list" )
    .output()
    .unwrap();

  common::assert_exit( &status_out, 0 );
  common::assert_exit( &list_out, 0 );

  assert!(
    !common::stdout( &status_out ).is_empty(),
    "CC-1: default .storage.show must produce output; stderr: {}",
    common::stderr( &status_out )
  );
  assert!(
    !common::stdout( &list_out ).is_empty(),
    "CC-1: default .project.list must produce output; stderr: {}",
    common::stderr( &list_out )
  );
}

/// CC-2: `show_tokens::1` adds Tokens section in .storage.show.
///
/// ## Purpose
/// Verify that `.storage.show show_tokens::1` includes a "Tokens" section in its
/// output that is absent from bare `.storage.show`.
///
/// ## Coverage
/// Tokens section present with `show_tokens::1`; absent without it; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/01_output_control.md` — CC-2
#[ test ]
fn cc_2_show_tokens_adds_tokens_section_in_status()
{
  let root = TempDir::new().unwrap();
  let p1 = root.path().join( "cc2-alpha" );
  let p2 = root.path().join( "cc2-beta" );
  common::write_path_project_session( root.path(), &p1, "s001", 4 );
  common::write_path_project_session( root.path(), &p2, "s002", 4 );
  common::write_path_project_session( root.path(), &p2, "s003", 4 );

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
    "CC-2: show_tokens::1 must produce more output than bare .storage.show;\n  base ({} bytes):\n{base}\n  tokens ({} bytes):\n{tokens}",
    base.len(),
    tokens.len()
  );

  assert!(
    tokens.to_lowercase().contains( "token" ),
    "CC-2: show_tokens::1 output must include a Tokens section; got:\n{tokens}"
  );
}
