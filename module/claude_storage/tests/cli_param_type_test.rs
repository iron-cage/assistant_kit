//! Edge case tests for the `type::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/18_type.md`
//!
//! ## Coverage
//!
//! - EC-1: Value "uuid" accepted
//! - EC-2: Value "path" accepted
//! - EC-3: Value "all" accepted
//! - EC-4: Value "PATH" accepted (case-insensitive)
//! - EC-5: Invalid value "both" rejected with error
//! - EC-6: Omitted defaults to "all"
//! - EC-7: `type::uuid` returns only UUID-named projects
//!
//! Every case runs on `.project.list`, the parameter's only command.

mod common;

use tempfile::TempDir;

/// UUID-named project directory used by the fixture.
const UUID_PROJECT : &str = "feed0001-0000-4000-8000-000000000001";

/// Isolated home holding two projects: UUID-named `UUID_PROJECT` with session
/// `uuidsess`, and the path-encoded project for `cwd` with session `pathsess`.
fn mixed_fixture() -> ( TempDir, TempDir )
{
  let home = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let storage_root = home.path().join( ".claude" );
  common::write_test_session( &storage_root, UUID_PROJECT, "uuidsess", 2 );
  common::write_path_project_session( &storage_root, cwd.path(), "pathsess", 2 );
  ( home, cwd )
}

/// `.project.list detail::sessions scope::global [extra]` in the fixture.
fn list_sessions( home : &TempDir, cwd : &TempDir, extra : &[ &str ] ) -> std::process::Output
{
  let mut args = vec![ ".project.list", "detail::sessions", "scope::global" ];
  args.extend_from_slice( extra );
  common::clg_in( home.path(), cwd.path(), &args )
}

/// Assert `out` succeeded, then return which fixture sessions it listed as
/// `( uuidsess listed, pathsess listed )`.
fn listed( out : &std::process::Output ) -> ( bool, bool )
{
  common::assert_exit( out, 0 );
  let output = common::stdout( out );
  ( output.contains( "uuidsess" ), output.contains( "pathsess" ) )
}

/// EC-1: Value "uuid" accepted.
///
/// ## Purpose
/// Validates that `type::uuid` is a recognized value.
///
/// ## Coverage
/// Exit 0; the UUID-named project's session listed.
///
/// ## Validation Strategy
/// One UUID-named and one path-encoded project. Run the listing with
/// `type::uuid`. Assert exit 0 and `uuidsess` appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param/18_type.md` — EC-1
#[ test ]
fn ec_1_type_uuid_accepted()
{
  let ( home, cwd ) = mixed_fixture();
  let ( uuid_listed, _ ) = listed( &list_sessions( &home, &cwd, &[ "type::uuid" ] ) );
  assert!( uuid_listed, "EC-1: type::uuid must list the UUID-named project" );
}

/// EC-2: Value "path" accepted.
///
/// ## Purpose
/// Validates that `type::path` keeps path-encoded projects and drops
/// UUID-named ones.
///
/// ## Coverage
/// Exit 0; `pathsess` listed, `uuidsess` absent.
///
/// ## Validation Strategy
/// One UUID-named and one path-encoded project. Run the listing with
/// `type::path`. Assert only the path project's session appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param/18_type.md` — EC-2
#[ test ]
fn ec_2_type_path_accepted()
{
  let ( home, cwd ) = mixed_fixture();
  let ( uuid_listed, path_listed ) = listed( &list_sessions( &home, &cwd, &[ "type::path" ] ) );
  assert!( path_listed, "EC-2: type::path must list the path project" );
  assert!( !uuid_listed, "EC-2: type::path must drop the UUID-named project" );
}

/// EC-3: Value "all" accepted.
///
/// ## Purpose
/// Validates that `type::all` keeps both project kinds.
///
/// ## Coverage
/// Exit 0; both sessions listed.
///
/// ## Validation Strategy
/// One UUID-named and one path-encoded project. Run the listing with
/// `type::all`. Assert both sessions appear.
///
/// ## Related Requirements
/// `tests/docs/cli/param/18_type.md` — EC-3
#[ test ]
fn ec_3_type_all_accepted()
{
  let ( home, cwd ) = mixed_fixture();
  let ( uuid_listed, path_listed ) = listed( &list_sessions( &home, &cwd, &[ "type::all" ] ) );
  assert!( uuid_listed && path_listed, "EC-3: type::all must list both project kinds" );
}

/// EC-4: Value "PATH" accepted (case-insensitive).
///
/// ## Purpose
/// Validates that the value is matched case-insensitively.
///
/// ## Coverage
/// Exit 0; `type::PATH` lists exactly what `type::path` lists.
///
/// ## Validation Strategy
/// One UUID-named and one path-encoded project. Run the listing with
/// `type::PATH` and with `type::path`. Assert the uppercase run keeps only the
/// path project and that both outputs match once relative times are normalized.
///
/// ## Related Requirements
/// `tests/docs/cli/param/18_type.md` — EC-4
#[ test ]
fn ec_4_type_uppercase_accepted()
{
  let ( home, cwd ) = mixed_fixture();
  let out_upper = list_sessions( &home, &cwd, &[ "type::PATH" ] );
  let out_lower = list_sessions( &home, &cwd, &[ "type::path" ] );

  let ( uuid_listed, path_listed ) = listed( &out_upper );
  assert!( path_listed && !uuid_listed, "EC-4: type::PATH must keep only the path project" );
  common::assert_exit( &out_lower, 0 );
  assert_eq!(
    common::normalize_relative_time( &common::stdout( &out_upper ) ),
    common::normalize_relative_time( &common::stdout( &out_lower ) ),
    "EC-4: type::PATH must filter exactly like type::path"
  );
}

/// EC-5: Invalid value "both" rejected with error.
///
/// ## Purpose
/// Validates that an unknown value is rejected with the valid set named.
///
/// ## Coverage
/// Exit 1; error `type must be uuid|path|all, got both`.
///
/// ## Validation Strategy
/// Run `.project.list type::both`. Assert exit 1 and the error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/18_type.md` — EC-5
#[ test ]
fn ec_5_type_both_rejected()
{
  let ( home, cwd ) = mixed_fixture();
  let out = common::clg_in( home.path(), cwd.path(), &[ ".project.list", "type::both" ] );

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "type must be uuid|path|all, got both" ),
    "EC-5: invalid type must be rejected naming the valid set; got: {err}"
  );
}

/// EC-6: Omitted defaults to "all".
///
/// ## Purpose
/// Validates that omitting `type::` keeps both project kinds.
///
/// ## Coverage
/// Exit 0; both sessions listed.
///
/// ## Validation Strategy
/// One UUID-named and one path-encoded project. Run the listing with no
/// `type::`. Assert both sessions appear.
///
/// ## Related Requirements
/// `tests/docs/cli/param/18_type.md` — EC-6
#[ test ]
fn ec_6_type_omitted_defaults_to_all()
{
  let ( home, cwd ) = mixed_fixture();
  let ( uuid_listed, path_listed ) = listed( &list_sessions( &home, &cwd, &[] ) );
  assert!( uuid_listed && path_listed, "EC-6: omitted type:: must list both project kinds" );
}

/// EC-7: `type::uuid` returns only UUID-named projects.
///
/// ## Purpose
/// Validates the exclusive half of `type::uuid`: path-encoded projects drop
/// out entirely.
///
/// ## Coverage
/// Exit 0; `pathsess` and the path project absent; exactly one project found.
///
/// ## Validation Strategy
/// One UUID-named and one path-encoded project. Run the listing with
/// `type::uuid`. Assert the path project's session is absent and the header
/// reports one project.
///
/// ## Related Requirements
/// `tests/docs/cli/param/18_type.md` — EC-7
#[ test ]
fn ec_7_type_uuid_returns_only_uuid_projects()
{
  let ( home, cwd ) = mixed_fixture();
  let out = list_sessions( &home, &cwd, &[ "type::uuid" ] );

  let ( _, path_listed ) = listed( &out );
  let output = common::stdout( &out );
  assert!( !path_listed, "EC-7: type::uuid must drop the path project; got: {output}" );
  assert!( output.contains( "Found 1 project" ), "EC-7: exactly the UUID-named project must remain; got: {output}" );
}
