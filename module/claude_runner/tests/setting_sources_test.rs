//! `--setting-sources` Integration Tests
//!
//! Covers EC-1 through EC-7 from `tests/docs/cli/param/095_setting_sources.md`.
//! BUG-594: `clr run` had no way to restrict which settings sources claude loads,
//! so a caller could not stop an untrusted cwd's `.claude/` hooks, skills, and
//! `.mcp.json` from being loaded.

mod cli_binary_test_helpers;
use cli_binary_test_helpers::{ run_cli, run_cli_with_env };

// ── EC-1: --setting-sources user → forwarded to assembled command ───────────

/// EC-1: `--setting-sources user` appears in the assembled command.
#[ doc = "bug_reproducer(BUG-594)" ]
#[ test ]
fn ec1_setting_sources_forwarded()
{
  let out = run_cli( &[ "--dry-run", "--setting-sources", "user", "Fix bug" ] );
  assert!( out.status.success(), "exit must be 0: {out:?}" );
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    stdout.contains( "--setting-sources" ),
    "assembled command must contain --setting-sources. Got:\n{stdout}"
  );
  assert!(
    stdout.contains( "user" ),
    "assembled command must contain the value user. Got:\n{stdout}"
  );
}

// ── EC-2: --setting-sources without value → exit 1 ──────────────────────────

/// EC-2: `--setting-sources` without a value → exit 1 with a missing-value error.
#[ test ]
fn ec2_setting_sources_missing_value()
{
  let out = run_cli( &[ "--setting-sources" ] );
  assert_eq!(
    out.status.code(),
    Some( 1 ),
    "exit must be 1 when --setting-sources has no value: {out:?}"
  );
}

// ── EC-3: --setting-sources at end of argv → exit 1 ─────────────────────────

/// EC-3: `--setting-sources` at end of argv → exit 1 (missing value).
#[ test ]
fn ec3_setting_sources_at_end_of_argv()
{
  let out = run_cli( &[ "Fix bug", "--setting-sources" ] );
  assert_eq!(
    out.status.code(),
    Some( 1 ),
    "exit must be 1 when --setting-sources appears at end of argv: {out:?}"
  );
}

// ── EC-4: Any value string accepted ──────────────────────────────────────────

/// EC-4: Comma-separated value `user,project` accepted; no validation of
/// recognised source names (claude itself validates at spawn time).
#[ test ]
fn ec4_setting_sources_any_value_accepted()
{
  let out = run_cli( &[ "--dry-run", "--setting-sources", "user,project", "Fix bug" ] );
  assert!( out.status.success(), "exit must be 0 for comma-separated value: {out:?}" );
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    stdout.contains( "--setting-sources" ),
    "assembled command must contain --setting-sources. Got:\n{stdout}"
  );
  assert!(
    stdout.contains( "user,project" ),
    "assembled command must contain the value user,project. Got:\n{stdout}"
  );
}

// ── EC-5: `--help` lists `--setting-sources` ─────────────────────────────────

/// EC-5: `clr --help` output contains `--setting-sources`.
#[ test ]
fn ec5_setting_sources_help_listed()
{
  let out = run_cli( &[ "--help" ] );
  assert!( out.status.success(), "clr --help must exit 0" );
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    stdout.contains( "--setting-sources" ),
    "`clr --help` must list --setting-sources. Got:\n{stdout}"
  );
}

// ── EC-6: Without --setting-sources → flag absent ────────────────────────────

/// EC-6: Without `--setting-sources`, the assembled command does NOT contain it —
/// claude's own default (loading all sources) is unchanged unless the caller opts in.
#[ test ]
fn ec6_setting_sources_absent_by_default()
{
  let out = run_cli( &[ "--dry-run", "Fix bug" ] );
  assert!( out.status.success(), "exit must be 0: {out:?}" );
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    !stdout.contains( "--setting-sources" ),
    "assembled command must NOT contain --setting-sources without explicit flag. Got:\n{stdout}"
  );
}

// ── EC-7: CLR_SETTING_SOURCES=user env var → forwarded ───────────────────────

/// EC-7: `CLR_SETTING_SOURCES=user` env var causes `--setting-sources user` to appear.
#[ test ]
fn ec7_setting_sources_env_var_forwarded()
{
  let out = run_cli_with_env(
    &[ "--dry-run", "Fix bug" ],
    &[ ( "CLR_SETTING_SOURCES", "user" ) ],
  );
  assert!( out.status.success(), "exit must be 0: {out:?}" );
  let stdout = String::from_utf8_lossy( &out.stdout );
  assert!(
    stdout.contains( "--setting-sources" ),
    "assembled command must contain --setting-sources from env var. Got:\n{stdout}"
  );
  assert!(
    stdout.contains( "user" ),
    "assembled command must contain the value user. Got:\n{stdout}"
  );
}
