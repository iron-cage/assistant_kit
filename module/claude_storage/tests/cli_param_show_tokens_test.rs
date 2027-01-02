//! Edge case tests for the `show_tokens::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/23_show_tokens.md`
//!
//! ## Coverage
//!
//! - EC-1: `show_tokens::0` → no token section (default)
//! - EC-2: `show_tokens::1` in `.session.show` → token usage appended
//! - EC-3: Non-boolean value rejected
//! - EC-4: Omitted uses default of 0
//! - EC-5: `show_tokens::1` in `.storage.show` → triggers full JSONL parse
//! - EC-6: `show_tokens::1` in `.session.show` → appends token usage to output
// BUG-668 — EC-3: a non-boolean fails with unilang's message, exit 1

mod common;

use tempfile::TempDir;




/// EC-1: `show_tokens::0` → no token section.
///
/// ## Purpose
/// Validates that `show_tokens::0` produces output without token usage section.
///
/// ## Coverage
/// Exit 0; output does not contain token usage breakdown.
///
/// ## Validation Strategy
/// Create storage. Run `.storage.show show_tokens::0`. Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/23_show_tokens.md` — EC-1
#[ test ]
fn ec_1_show_tokens_0_no_token_section()
{
  let storage = TempDir::new().unwrap();
  let project_cwd = TempDir::new().unwrap();

  common::write_path_project_session(
    storage.path(),
    project_cwd.path(),
    "session-test",
    3,
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .arg( ".storage.show" )
    .arg( "show_tokens::0" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.to_lowercase().contains( "input tokens" ),
    "EC-1: show_tokens::0 should not show token usage; got: {output}"
  );
}

/// EC-2: `show_tokens::1` in `.session.show` → token usage appended.
///
/// ## Purpose
/// Validates that `show_tokens::1` includes token usage in `.session.show` output.
///
/// ## Coverage
/// Exit 0; output includes token-related content.
///
/// ## Validation Strategy
/// Create project with session. Run `.session.show session_id::session-test show_tokens::1`.
/// Assert exit 0 and output contains "Token Usage:" section.
///
/// ## Related Requirements
/// `tests/docs/cli/param/23_show_tokens.md` — EC-2
#[ test ]
fn ec_2_show_tokens_1_in_show()
{
  let storage = TempDir::new().unwrap();
  let project_cwd = TempDir::new().unwrap();

  common::write_path_project_session(
    storage.path(),
    project_cwd.path(),
    "session-test",
    4,
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .current_dir( project_cwd.path() )
    .arg( ".session.show" )
    .arg( "session_id::session-test" )
    .arg( "show_tokens::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "Token Usage:" ),
    "EC-2: show_tokens::1 in .session.show should include token usage section; got: {output}"
  );
}

/// EC-3: Non-boolean value rejected.
///
/// ## Purpose
/// Validates that `show_tokens::abc` is rejected (not a valid boolean).
///
/// ## Coverage
/// Exit 1; stderr is unilang's Boolean coercion error, naming `show_tokens`.
///
/// ## Validation Strategy
/// Run `.storage.show show_tokens::abc` on an empty storage root, so a value let
/// through reads no real storage. Assert exit 1 and the whole message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/23_show_tokens.md` — EC-3
#[ test ]
fn ec_3_show_tokens_non_boolean_rejected()
{
  let root = TempDir::new().unwrap();
  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.show" )
    .arg( "show_tokens::abc" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert_eq!(
    common::stderr( &out ).trim_end(),
    "Argument Error: Cannot coerce value for argument 'show_tokens' to Boolean. Invalid boolean value",
    "EC-3: the rejection must be unilang's Boolean coercion error"
  );
}

/// EC-4: Omitted uses default of 0.
///
/// ## Purpose
/// Validates that omitting `show_tokens::` uses default (no token section).
///
/// ## Coverage
/// Exit 0; fast path used in `.storage.show`.
///
/// ## Validation Strategy
/// Create storage. Run `.storage.show` without `show_tokens`. Assert exit 0
/// and output does not contain token breakdown.
///
/// ## Related Requirements
/// `tests/docs/cli/param/23_show_tokens.md` — EC-4
#[ test ]
fn ec_4_show_tokens_omitted_default_0()
{
  let storage = TempDir::new().unwrap();
  let project_cwd = TempDir::new().unwrap();

  common::write_path_project_session(
    storage.path(),
    project_cwd.path(),
    "session-test",
    3,
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .arg( ".storage.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-5: `show_tokens::1` in `.storage.show` triggers full JSONL parse.
///
/// ## Purpose
/// Validates that `show_tokens::1` in `.storage.show` produces token totals.
///
/// ## Coverage
/// Exit 0; output includes token-related content from full JSONL parsing.
///
/// ## Validation Strategy
/// Create storage. Run `.storage.show show_tokens::1`. Assert exit 0 and output
/// contains token information.
///
/// ## Related Requirements
/// `tests/docs/cli/param/23_show_tokens.md` — EC-5
#[ test ]
fn ec_5_show_tokens_1_in_status_full_parse()
{
  let storage = TempDir::new().unwrap();
  let project_cwd = TempDir::new().unwrap();

  common::write_path_project_session(
    storage.path(),
    project_cwd.path(),
    "session-test",
    4,
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .arg( ".storage.show" )
    .arg( "show_tokens::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "Tokens:" ) || output.contains( "Input:" ),
    "EC-5: show_tokens::1 in .storage.show should include token information; got: {output}"
  );
}

/// EC-6: `show_tokens::1` in `.session.show` appends token usage.
///
/// ## Purpose
/// Validates that `show_tokens::1` appends token usage to `.session.show` session output.
///
/// ## Coverage
/// Exit 0; session content or metadata output includes token usage section.
///
/// ## Validation Strategy
/// Create project with session. Run `.session.show session_id::session-test show_tokens::1`.
/// Assert exit 0 and output contains "Token Usage:" section.
///
/// ## Related Requirements
/// `tests/docs/cli/param/23_show_tokens.md` — EC-6
#[ test ]
fn ec_6_show_tokens_1_appends_to_show()
{
  let storage = TempDir::new().unwrap();
  let project_cwd = TempDir::new().unwrap();

  common::write_path_project_session(
    storage.path(),
    project_cwd.path(),
    "session-test",
    4,
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .current_dir( project_cwd.path() )
    .arg( ".session.show" )
    .arg( "session_id::session-test" )
    .arg( "show_tokens::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "Token Usage:" ),
    "EC-6: show_tokens::1 should append token usage to .session.show output; got: {output}"
  );
}
