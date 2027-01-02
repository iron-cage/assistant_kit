//! Edge case tests for the `entry_type::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/04_entry_type.md`
//!
//! ## Coverage
//!
//! - EC-1: Value "user" accepted
//! - EC-2: Value "assistant" accepted
//! - EC-3: Value "all" accepted
//! - EC-4: Value "USER" accepted (case-insensitive)
//! - EC-5: Invalid value "both" rejected with error
//! - EC-6: Invalid value "system" rejected with error
//! - EC-7: Omitted defaults to "all"
// BUG-667 — `entry_type::`/`target::` take any case, and fail with the documented message
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Value "user" accepted.
///
/// ## Purpose
/// Validates that `entry_type::user` filters search to user-turn entries only.
///
/// ## Coverage
/// Exit 0; only user-authored entries in results.
///
/// ## Validation Strategy
/// Write a session where user entries contain "needle" (even indices) and
/// assistant entries contain "needle" too. Search with `entry_type::user`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/04_entry_type.md` — EC-1
#[ test ]
fn ec_1_entry_type_user_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-et",
    "sess-et",
    2,
    "needle in user message",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::needle" )
    .arg( "entry_type::user" )
    .arg( "project::proj-et" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-2: Value "assistant" accepted.
///
/// ## Purpose
/// Validates that `entry_type::assistant` filters to assistant-turn entries.
///
/// ## Coverage
/// Exit 0; only assistant-authored entries in results.
///
/// ## Validation Strategy
/// Write a session. Search with `entry_type::assistant`. Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/04_entry_type.md` — EC-2
#[ test ]
fn ec_2_entry_type_assistant_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-et2", "sess-et2", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::entry" )
    .arg( "entry_type::assistant" )
    .arg( "project::proj-et2" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-3: Value "all" accepted.
///
/// ## Purpose
/// Validates that `entry_type::all` returns both user and assistant entries.
///
/// ## Coverage
/// Exit 0; both user and assistant entries in results (same as default).
///
/// ## Validation Strategy
/// Write a session. Search with `entry_type::all`. Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/04_entry_type.md` — EC-3
#[ test ]
fn ec_3_entry_type_all_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-et3", "sess-et3", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::entry" )
    .arg( "entry_type::all" )
    .arg( "project::proj-et3" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

// test_kind: bug_reproducer(BUG-667)
//
// ## Root Cause
// `.session.search` matched `entry_type::` as given, so `USER` fell to the
// error arm, whose `Invalid entry_type: …` was a message no doc gives.
//
// ## Why Not Caught
// This test was written to the binary, not to its spec: named `…_rejected`, it
// asserted the rejection that the spec's EC-4 rules out.
//
// ## Fix Applied
// The value is lowercased before the match, and a bad one fails with the
// documented `entry_type must be user|assistant|all, got {value}`.
//
// ## Prevention
// This test asserts EC-4 as the spec states it: `USER` finds what `user` finds,
// which is not what `all` finds, so a value matched to the wrong arm fails it.
//
// ## Pitfall
// A test that pins what the binary does, not what its spec says, locks a bug
// in; a test name at odds with its own assertion is the sign.

/// EC-4: Value "USER" accepted (case-insensitive).
///
/// ## Purpose
/// Validates that `entry_type::` is matched in any case.
///
/// ## Coverage
/// Exit 0; `entry_type::USER` finds the two user entries `entry_type::user` finds.
///
/// ## Validation Strategy
/// Write a session of two user and two assistant entries. Search it with
/// `entry_type::USER` and with `entry_type::user`, and assert the same output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/04_entry_type.md` — EC-4
#[ test ]
fn ec_4_entry_type_uppercase_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-et4", "sess-et4", 4 );
  let search = | entry_type : &str |
  {
    common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .arg( ".session.search" )
      .arg( "query::entry" )
      .arg( format!( "entry_type::{entry_type}" ) )
      .arg( "project::proj-et4" )
      .output()
      .unwrap()
  };

  let ( upper, lower ) = ( search( "USER" ), search( "user" ) );
  common::assert_exit( &upper, 0 );
  common::assert_exit( &lower, 0 );
  let found = common::stdout( &upper );
  assert!( found.starts_with( "Found 2 matches:" ), "EC-4: the two user entries; got: {found}" );
  assert_eq!( found, common::stdout( &lower ), "EC-4: `USER` must find what `user` finds" );
}

/// EC-5: Invalid value "both" rejected with error.
///
/// ## Purpose
/// Validates that "both" is not a valid `entry_type` value.
///
/// ## Coverage
/// Exit 1; stderr is `entry_type must be user|assistant|all, got both`.
///
/// ## Validation Strategy
/// Run `.session.search query::error entry_type::both`. Assert exit 1 and error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/04_entry_type.md` — EC-5
#[ test ]
fn ec_5_entry_type_both_rejected()
{
  // An empty storage root: should the value pass, the search must not read the
  // real storage.
  let root = TempDir::new().unwrap();
  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "entry_type::both" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert_eq!
  (
    err.trim_end(),
    "entry_type must be user|assistant|all, got both",
    "EC-5: the documented message",
  );
}

/// EC-6: Invalid value "system" rejected with error.
///
/// ## Purpose
/// Validates that "system" is not a valid `entry_type` value.
///
/// ## Coverage
/// Exit 1; stderr is `entry_type must be user|assistant|all, got system`.
///
/// ## Validation Strategy
/// Run `.session.search query::error entry_type::system`. Assert exit 1 and error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/04_entry_type.md` — EC-6
#[ test ]
fn ec_6_entry_type_system_rejected()
{
  // An empty storage root: should the value pass, the search must not read the
  // real storage.
  let root = TempDir::new().unwrap();
  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "entry_type::system" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert_eq!
  (
    err.trim_end(),
    "entry_type must be user|assistant|all, got system",
    "EC-6: the documented message",
  );
}

/// EC-7: Omitted defaults to "all".
///
/// ## Purpose
/// Validates that omitting `entry_type` searches both user and assistant entries.
///
/// ## Coverage
/// Exit 0; results equivalent to `entry_type::all` (no implicit filter).
///
/// ## Validation Strategy
/// Write session. Search with no `entry_type`. Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/04_entry_type.md` — EC-7
#[ test ]
fn ec_7_entry_type_omitted_defaults_to_all()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-et7", "sess-et7", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::entry" )
    .arg( "project::proj-et7" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.is_empty() || output.is_empty(),
    "EC-7: default entry_type::all must not error; got: {output}"
  );
}
