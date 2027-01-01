//! Edge case tests for the `min_entries::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/07_min_entries.md`
//!
//! ## Coverage
//!
//! - EC-1: Value 0 accepted (no minimum)
//! - EC-2: Value 1 accepted
//! - EC-3: Large value (e.g., 10000) accepted
//! - EC-4: Negative value rejected
//! - EC-5: Float value rejected
//! - EC-6: String "ten" rejected
//! - EC-7: removed with `.list`'s auto-enabled session display (task 633); the ID stays retired
//! - EC-8: Unset shows all sessions (no threshold)
//!
//! Every case runs on `.project.list`, the filter's remaining listing command;
//! `detail::sessions` is what puts session IDs in its output.

mod common;

use tempfile::TempDir;

/// Isolated home holding one project at `cwd` with `session-short`
/// (2 entries) and `session-long` (6 entries).
fn short_long_fixture() -> ( TempDir, TempDir )
{
  let home = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let storage_root = home.path().join( ".claude" );
  common::write_path_project_session( &storage_root, cwd.path(), "session-short", 2 );
  common::write_path_project_session( &storage_root, cwd.path(), "session-long", 6 );
  ( home, cwd )
}

/// `.project.list detail::sessions scope::global [extra]` in the fixture.
fn list_sessions( home : &TempDir, cwd : &TempDir, extra : &[ &str ] ) -> std::process::Output
{
  let mut args = vec![ ".project.list", "detail::sessions", "scope::global" ];
  args.extend_from_slice( extra );
  common::clg_in( home.path(), cwd.path(), &args )
}

/// Assert `out` succeeded and lists both fixture sessions.
fn assert_lists_both( out : &std::process::Output, case : &str )
{
  common::assert_exit( out, 0 );
  let output = common::stdout( out );
  assert!(
    output.contains( "session-short" ) && output.contains( "session-long" ),
    "{case}: both sessions must be listed; got: {output}"
  );
}

/// EC-1: Value 0 accepted (no minimum).
///
/// ## Purpose
/// Validates that `min_entries::0` is accepted and filters nothing out.
///
/// ## Coverage
/// Exit 0; both the 2-entry and the 6-entry session listed.
///
/// ## Validation Strategy
/// Two sessions of different lengths. Run the listing with `min_entries::0`.
/// Assert both session IDs appear.
///
/// ## Related Requirements
/// `tests/docs/cli/param/07_min_entries.md` — EC-1
#[ test ]
fn ec_1_min_entries_0_no_minimum()
{
  let ( home, cwd ) = short_long_fixture();
  assert_lists_both( &list_sessions( &home, &cwd, &[ "min_entries::0" ] ), "EC-1" );
}

/// EC-2: Value 1 accepted.
///
/// ## Purpose
/// Validates the smallest threshold that can exclude anything: every
/// non-empty session passes `min_entries::1`.
///
/// ## Coverage
/// Exit 0; both sessions listed.
///
/// ## Validation Strategy
/// Two sessions of different lengths. Run the listing with `min_entries::1`.
/// Assert both session IDs appear.
///
/// ## Related Requirements
/// `tests/docs/cli/param/07_min_entries.md` — EC-2
#[ test ]
fn ec_2_min_entries_1_accepted()
{
  let ( home, cwd ) = short_long_fixture();
  assert_lists_both( &list_sessions( &home, &cwd, &[ "min_entries::1" ] ), "EC-2" );
}

/// EC-3: Large value (e.g., 10000) accepted.
///
/// ## Purpose
/// Validates that a threshold above every session's length is accepted and
/// filters everything out, rather than being rejected as out of range.
///
/// ## Coverage
/// Exit 0; neither session listed.
///
/// ## Validation Strategy
/// Two sessions of different lengths. Run the listing with
/// `min_entries::10000`. Assert exit 0 and no session IDs in output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/07_min_entries.md` — EC-3
#[ test ]
fn ec_3_min_entries_large_value_accepted()
{
  let ( home, cwd ) = short_long_fixture();
  let out = list_sessions( &home, &cwd, &[ "min_entries::10000" ] );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.contains( "session-short" ) && !output.contains( "session-long" ),
    "EC-3: no session reaches 10000 entries, so none may be listed; got: {output}"
  );
}

/// EC-4: Negative value rejected.
///
/// ## Purpose
/// Validates that `min_entries::-1` is rejected by the command's own
/// non-negative check.
///
/// ## Coverage
/// Exit 1; error `Invalid min_entries: -1. Must be non-negative`.
///
/// ## Validation Strategy
/// Run `.project.list min_entries::-1`. Assert exit 1 and the error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/07_min_entries.md` — EC-4
#[ test ]
fn ec_4_min_entries_negative_rejected()
{
  let ( home, cwd ) = short_long_fixture();
  let out = common::clg_in( home.path(), cwd.path(), &[ ".project.list", "min_entries::-1" ] );

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "Invalid min_entries: -1. Must be non-negative" ),
    "EC-4: negative min_entries must be rejected; got: {err}"
  );
}

/// EC-5: Float value rejected.
///
/// ## Purpose
/// Validates that `min_entries::2.5` fails Integer coercion.
///
/// ## Coverage
/// Exit 1; the error names the `min_entries` argument and its Integer type.
///
/// ## Validation Strategy
/// Run `.project.list min_entries::2.5`. Assert exit 1 and the coercion error.
///
/// ## Related Requirements
/// `tests/docs/cli/param/07_min_entries.md` — EC-5
#[ test ]
fn ec_5_min_entries_float_rejected()
{
  let ( home, cwd ) = short_long_fixture();
  let out = common::clg_in( home.path(), cwd.path(), &[ ".project.list", "min_entries::2.5" ] );

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "'min_entries'" ) && err.contains( "Integer" ),
    "EC-5: float min_entries must fail Integer coercion; got: {err}"
  );
}

/// EC-6: String "ten" rejected.
///
/// ## Purpose
/// Validates that a non-numeric word fails Integer coercion.
///
/// ## Coverage
/// Exit 1; the error names the `min_entries` argument and its Integer type.
///
/// ## Validation Strategy
/// Run `.project.list min_entries::ten`. Assert exit 1 and the coercion error.
///
/// ## Related Requirements
/// `tests/docs/cli/param/07_min_entries.md` — EC-6
#[ test ]
fn ec_6_min_entries_string_rejected()
{
  let ( home, cwd ) = short_long_fixture();
  let out = common::clg_in( home.path(), cwd.path(), &[ ".project.list", "min_entries::ten" ] );

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "'min_entries'" ) && err.contains( "Integer" ),
    "EC-6: word min_entries must fail Integer coercion; got: {err}"
  );
}

/// EC-8: Unset shows all sessions (no threshold).
///
/// ## Purpose
/// Validates that omitting `min_entries::` applies no threshold at all.
///
/// ## Coverage
/// Exit 0; both sessions listed.
///
/// ## Validation Strategy
/// Two sessions of different lengths. Run the listing with no
/// `min_entries::`. Assert both session IDs appear.
///
/// ## Related Requirements
/// `tests/docs/cli/param/07_min_entries.md` — EC-8
#[ test ]
fn ec_8_min_entries_unset_shows_all()
{
  let ( home, cwd ) = short_long_fixture();
  assert_lists_both( &list_sessions( &home, &cwd, &[] ), "EC-8" );
}
