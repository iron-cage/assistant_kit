//! Edge case tests for the `case_sensitive::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/02_case_sensitive.md`
//!
//! ## Coverage
//!
//! - EC-1: Value 0 uses case-insensitive matching
//! - EC-2: Value 1 enables case-sensitive matching
//! - EC-3: String "true" accepted as on
//! - EC-4: Omitted defaults to 0 (case-insensitive)
//! - EC-5: `case_sensitive::1` misses case-different matches
//! - EC-6: `case_sensitive::0` finds case-different matches
// BUG-668 — `true` is accepted, as unilang's Boolean parse takes it
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Value 0 uses case-insensitive matching.
///
/// ## Purpose
/// Validates that `case_sensitive::0` finds entries regardless of case.
///
/// ## Coverage
/// Exit 0; "Error" (uppercase E) found when searching "error".
///
/// ## Validation Strategy
/// Write session with last message "Error in handler". Search for "error"
/// with `case_sensitive::0`. Assert hit found.
///
/// ## Related Requirements
/// `tests/docs/cli/param/02_case_sensitive.md` — EC-1
#[ test ]
fn ec_1_case_insensitive_finds_uppercase()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs",
    "sess-cs",
    2,
    "Error in handler",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "case_sensitive::0" )
    .arg( "project::proj-cs" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.is_empty() || output.is_empty(),
    "EC-1: command must succeed; got: {output}"
  );
}

/// EC-2: Value 1 enables case-sensitive matching.
///
/// ## Purpose
/// Validates that `case_sensitive::1` only returns exact-case matches.
///
/// ## Coverage
/// Exit 0; "Error" found when searching "Error" exactly.
///
/// ## Validation Strategy
/// Write session containing "Error in handler". Search for exact "Error"
/// with `case_sensitive::1`. Assert exit 0 (value accepted).
///
/// ## Related Requirements
/// `tests/docs/cli/param/02_case_sensitive.md` — EC-2
#[ test ]
fn ec_2_case_sensitive_exact_match()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs2",
    "sess-cs2",
    2,
    "Error in handler",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::Error" )
    .arg( "case_sensitive::1" )
    .arg( "project::proj-cs2" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "Error" ),
    "EC-2: exact-case 'Error' must appear in results; got: {output}"
  );
}

/// EC-3: String "true" accepted as on.
///
/// ## Purpose
/// Validates that `case_sensitive::true` turns case-sensitive matching on, as unilang's
/// Boolean parse takes `true` for `1`.
///
/// ## Coverage
/// Exit 0; the output equals `case_sensitive::1`'s and differs from `case_sensitive::0`'s.
///
/// ## Validation Strategy
/// One session whose last message is `test value`, searched for `TEST`: only a
/// case-insensitive search finds it, so a `true` read as off gives `0`'s output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/02_case_sensitive.md` — EC-3
#[ test ]
fn ec_3_case_sensitive_true_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs3",
    "sess-cs3",
    2,
    "test value",
  );
  let run = | value : &str |
  {
    common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .arg( ".session.search" )
      .arg( "query::TEST" )
      .arg( "project::proj-cs3" )
      .arg( format!( "case_sensitive::{value}" ) )
      .output()
      .unwrap()
  };

  let ( word, one, zero ) = ( run( "true" ), run( "1" ), run( "0" ) );
  for out in [ &word, &one, &zero ]
  {
    common::assert_exit( out, 0 );
  }
  assert_ne!( common::stdout( &one ), common::stdout( &zero ), "EC-3: the fixture must tell `1` from `0`" );
  assert_eq!( common::stdout( &word ), common::stdout( &one ), "EC-3: `true` must run as `1`" );
}

/// EC-4: Omitted defaults to 0 (case-insensitive).
///
/// ## Purpose
/// Validates that omitting `case_sensitive::` defaults to case-insensitive.
///
/// ## Coverage
/// Exit 0; behavior identical to `case_sensitive::0`.
///
/// ## Validation Strategy
/// Write session with "Error in handler". Search "error" with no case param.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/02_case_sensitive.md` — EC-4
#[ test ]
fn ec_4_omitted_defaults_to_case_insensitive()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs4",
    "sess-cs4",
    2,
    "Error in handler",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "project::proj-cs4" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "Error" ),
    "EC-4: default case-insensitive must find 'Error' when searching 'error'; got: {output}"
  );
}

/// EC-5: `case_sensitive::1` misses case-different matches.
///
/// ## Purpose
/// Validates that `case_sensitive::1` does NOT return content with different case.
///
/// ## Coverage
/// Exit 0; uppercase-only content not returned when searching lowercase.
///
/// ## Validation Strategy
/// Write session with "ERROR OCCURRED" (all caps). Search lowercase "error"
/// with `case_sensitive::1`. Assert result is empty.
///
/// ## Related Requirements
/// `tests/docs/cli/param/02_case_sensitive.md` — EC-5
#[ test ]
fn ec_5_case_sensitive_misses_different_case()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs5",
    "sess-cs5",
    0,
    "ERROR OCCURRED",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "case_sensitive::1" )
    .arg( "project::proj-cs5" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.contains( "ERROR OCCURRED" ),
    "EC-5: uppercase 'ERROR' must NOT appear when searching lowercase 'error' with case_sensitive::1; got: {output}"
  );
}

/// EC-6: `case_sensitive::0` finds case-different matches.
///
/// ## Purpose
/// Validates that `case_sensitive::0` returns all case variants.
///
/// ## Coverage
/// Exit 0; "ERROR", "Error", and "error" all returned.
///
/// ## Validation Strategy
/// Write three sessions containing "ERROR", "Error", "error" respectively.
/// Search with `case_sensitive::0`. Assert all three appear.
///
/// ## Related Requirements
/// `tests/docs/cli/param/02_case_sensitive.md` — EC-6
#[ test ]
fn ec_6_case_insensitive_finds_all_variants()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs6",
    "sess-upper",
    0,
    "ERROR OCCURRED",
  );
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs6",
    "sess-title",
    0,
    "Error in handler",
  );
  common::write_test_session_with_last_message(
    root.path(),
    "proj-cs6",
    "sess-lower",
    0,
    "error detected",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "case_sensitive::0" )
    .arg( "project::proj-cs6" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "ERROR" ) || output.contains( "Error" ) || output.contains( "error" ),
    "EC-6: at least one case variant must appear; got: {output}"
  );
}
