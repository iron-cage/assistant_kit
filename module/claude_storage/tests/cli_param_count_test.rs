//! Edge case tests for the `count::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/21_count.md`
//!
//! ## Coverage
//!
//! - EC-1..EC-6: removed with `.list`, whose `count::1` counted every listed project (task 633); the IDs stay retired
//! - EC-7: `ids::1 count::1` outputs the bare-integer count of the IDs `ids::1` lists
//! - EC-8: `count::0` leaves the `ids::1` listing unchanged
//! - EC-9: `count::2` rejected
//! - EC-10: `count::true` accepted as truthy
//! - EC-11: `ids::1 count::1` on a project with no sessions outputs `0`
//! - EC-12: `count::1` without `ids::1` has no effect
//!
//! Every case runs on `.project.list`, the parameter's only command.

mod common;

use tempfile::TempDir;

/// Isolated home holding one project at `cwd` with three 2-entry sessions
/// and no agent sessions.
fn three_session_fixture() -> ( TempDir, TempDir )
{
  let home = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let storage_root = home.path().join( ".claude" );
  for id in [ "session-a", "session-b", "session-c" ]
  {
    common::write_path_project_session( &storage_root, cwd.path(), id, 2 );
  }
  ( home, cwd )
}

/// `.project.list project::<cwd> ids::1 [extra]` in the fixture.
fn list_ids( home : &TempDir, cwd : &TempDir, extra : &[ &str ] ) -> std::process::Output
{
  let project = format!( "project::{}", cwd.path().display() );
  let mut args = vec![ ".project.list", project.as_str(), "ids::1" ];
  args.extend_from_slice( extra );
  common::clg_in( home.path(), cwd.path(), &args )
}

/// EC-7: `ids::1 count::1` outputs the bare-integer count of the IDs `ids::1` lists.
///
/// ## Purpose
/// Validates that count mode replaces the ID listing with its length and
/// nothing else.
///
/// ## Coverage
/// Exit 0; stdout is exactly `3` (plus newline), matching the 3 lines the
/// same query lists without `count::`.
///
/// ## Validation Strategy
/// One project with three sessions. Run `ids::1` with and without
/// `count::1`. Assert the listing has 3 lines and the count output is the
/// bare integer `3`.
///
/// ## Related Requirements
/// `tests/docs/cli/param/21_count.md` — EC-7
#[ test ]
fn ec_7_count_1_outputs_bare_integer()
{
  let ( home, cwd ) = three_session_fixture();
  let listing = list_ids( &home, &cwd, &[] );
  let counted = list_ids( &home, &cwd, &[ "count::1" ] );

  common::assert_exit( &listing, 0 );
  common::assert_exit( &counted, 0 );
  let listed_lines = common::stdout( &listing ).lines().filter( | line | !line.is_empty() ).count();
  assert_eq!( listed_lines, 3, "EC-7: fixture must list 3 IDs; got: {}", common::stdout( &listing ) );
  assert_eq!( common::stdout( &counted ).trim(), "3", "EC-7: count::1 must print only the bare count" );
}

/// EC-8: `count::0` leaves the `ids::1` listing unchanged.
///
/// ## Purpose
/// Validates that the explicit default is the same as omitting `count::`.
///
/// ## Coverage
/// Exit 0; `count::0` output byte-identical to the plain `ids::1` listing.
///
/// ## Validation Strategy
/// One project with three sessions. Run `ids::1` with `count::0` and with no
/// `count::`. Assert identical stdout containing the session IDs.
///
/// ## Related Requirements
/// `tests/docs/cli/param/21_count.md` — EC-8
#[ test ]
fn ec_8_count_0_keeps_id_listing()
{
  let ( home, cwd ) = three_session_fixture();
  let explicit = list_ids( &home, &cwd, &[ "count::0" ] );
  let omitted  = list_ids( &home, &cwd, &[] );

  common::assert_exit( &explicit, 0 );
  let output = common::stdout( &explicit );
  assert!( output.contains( "session-a" ), "EC-8: count::0 must keep the ID listing; got: {output}" );
  assert_eq!( output, common::stdout( &omitted ), "EC-8: count::0 must equal omitting count::" );
}

/// EC-9: `count::2` rejected.
///
/// ## Purpose
/// Validates that a value outside the Boolean set fails coercion.
///
/// ## Coverage
/// Exit 1; the error names the `count` argument and its Boolean type.
///
/// ## Validation Strategy
/// Run `.project.list ids::1 count::2` against the fixture project. Assert
/// exit 1 and the coercion error on stderr.
///
/// ## Related Requirements
/// `tests/docs/cli/param/21_count.md` — EC-9
#[ test ]
fn ec_9_count_2_rejected()
{
  let ( home, cwd ) = three_session_fixture();
  let out = list_ids( &home, &cwd, &[ "count::2" ] );

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "'count'" ) && err.contains( "Boolean" ),
    "EC-9: count::2 must fail Boolean coercion naming the argument; got: {err}"
  );
}

/// EC-10: `count::true` accepted as truthy.
///
/// ## Purpose
/// Validates that the Boolean parser's word spelling turns count mode on.
///
/// ## Coverage
/// Exit 0; stdout is the bare integer `3`, same as `count::1`.
///
/// ## Validation Strategy
/// One project with three sessions. Run `ids::1 count::true`. Assert the
/// bare count.
///
/// ## Related Requirements
/// `tests/docs/cli/param/21_count.md` — EC-10
#[ test ]
fn ec_10_count_true_accepted()
{
  let ( home, cwd ) = three_session_fixture();
  let out = list_ids( &home, &cwd, &[ "count::true" ] );

  common::assert_exit( &out, 0 );
  assert_eq!( common::stdout( &out ).trim(), "3", "EC-10: count::true must behave like count::1" );
}

/// EC-11: `ids::1 count::1` on a project with no sessions outputs `0`.
///
/// ## Purpose
/// Validates the empty case prints a zero rather than nothing or an error,
/// so scripts can compare it numerically.
///
/// ## Coverage
/// Exit 0; stdout is exactly `0` (plus newline).
///
/// ## Validation Strategy
/// Create an empty UUID-named project directory. Run `.project.list
/// project::<uuid> ids::1 count::1`. Assert exit 0 and `0`.
///
/// ## Related Requirements
/// `tests/docs/cli/param/21_count.md` — EC-11
#[ test ]
fn ec_11_count_1_empty_project_outputs_zero()
{
  let home = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let project_id = "feed0002-0000-4000-8000-000000000002";
  std::fs::create_dir_all( home.path().join( ".claude" ).join( "projects" ).join( project_id ) )
    .expect( "create empty project dir" );
  let project = format!( "project::{project_id}" );
  let out = common::clg_in( home.path(), cwd.path(), &[ ".project.list", &project, "ids::1", "count::1" ] );

  common::assert_exit( &out, 0 );
  assert_eq!( common::stdout( &out ).trim(), "0", "EC-11: an empty project must count as 0" );
}

/// EC-12: `count::1` without `ids::1` has no effect.
///
/// ## Purpose
/// Validates that count mode is scoped to the `ids::` scripting path: a
/// regular listing ignores it instead of collapsing to a number.
///
/// ## Coverage
/// Exit 0; output identical to the same listing without `count::`, once
/// relative times are normalized.
///
/// ## Validation Strategy
/// One project with three sessions. Run `.project.list scope::global` with
/// and without `count::1`. Assert the outputs match and are not a bare integer.
///
/// ## Related Requirements
/// `tests/docs/cli/param/21_count.md` — EC-12
#[ test ]
fn ec_12_count_1_without_ids_has_no_effect()
{
  let ( home, cwd ) = three_session_fixture();
  let with_count    = common::clg_in( home.path(), cwd.path(), &[ ".project.list", "scope::global", "count::1" ] );
  let without_count = common::clg_in( home.path(), cwd.path(), &[ ".project.list", "scope::global" ] );

  common::assert_exit( &with_count, 0 );
  let output = common::stdout( &with_count );
  assert!( output.trim().parse::< u64 >().is_err(), "EC-12: count::1 alone must not collapse the listing; got: {output}" );
  assert_eq!(
    common::normalize_relative_time( &output ),
    common::normalize_relative_time( &common::stdout( &without_count ) ),
    "EC-12: count::1 without ids::1 must leave the listing unchanged"
  );
}
