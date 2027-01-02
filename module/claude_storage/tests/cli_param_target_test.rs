//! Edge case tests for the `target::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/16_target.md`
//!
//! ## Coverage
//!
//! - EC-1: Value "projects" accepted
//! - EC-2: Value "sessions" accepted
//! - EC-3: Value "entries" accepted
//! - EC-4: Value "SESSIONS" accepted (case-insensitive)
//! - EC-5: Invalid value "files" rejected with error
//! - EC-6: Omitted defaults to "projects"
//! - EC-7: `target::sessions` without `project::` counts all sessions
// BUG-667 — `entry_type::`/`target::` take any case, and fail with the documented message
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Value "projects" accepted.
///
/// ## Purpose
/// Validates that `target::projects` is accepted by .storage.count.
///
/// ## Coverage
/// Exit 0; numeric output representing project count.
///
/// ## Validation Strategy
/// Create fixture with projects. Run `.storage.count target::projects`. Assert exit 0
/// and output is a non-negative integer.
///
/// ## Related Requirements
/// `tests/docs/cli/param/16_target.md` — EC-1
#[ test ]
fn ec_1_target_projects_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-tgt", "sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .arg( "target::projects" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out ).trim().to_owned();
  let count : i64 = output.parse().unwrap_or( -1 );
  assert!(
    count >= 0,
    "EC-1: target::projects must output a non-negative integer; got: {output}"
  );
}

/// EC-2: Value "sessions" accepted.
///
/// ## Purpose
/// Validates that `target::sessions` is accepted by .storage.count.
///
/// ## Coverage
/// Exit 0; numeric output representing session count.
///
/// ## Validation Strategy
/// Create fixture with sessions. Run `.storage.count target::sessions`. Assert exit 0
/// and output is a non-negative integer.
///
/// ## Related Requirements
/// `tests/docs/cli/param/16_target.md` — EC-2
#[ test ]
fn ec_2_target_sessions_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-tgt2", "sess-a", 2 );
  common::write_test_session( root.path(), "proj-tgt2", "sess-b", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .arg( "target::sessions" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out ).trim().to_owned();
  let count : i64 = output.parse().unwrap_or( -1 );
  assert!(
    count >= 0,
    "EC-2: target::sessions must output a non-negative integer; got: {output}"
  );
}

/// EC-3: Value "entries" accepted.
///
/// ## Purpose
/// Validates that `target::entries` is accepted by .storage.count.
///
/// ## Coverage
/// Exit 0; numeric output representing entry count.
///
/// ## Validation Strategy
/// Create session with known entry count. Run `.storage.count target::entries session::-default_topic project::...`.
/// Assert exit 0 and output is a non-negative integer.
///
/// ## Related Requirements
/// `tests/docs/cli/param/16_target.md` — EC-3
#[ test ]
fn ec_3_target_entries_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-tgt3", "-default_topic", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .arg( "target::entries" )
    .arg( "session::-default_topic" )
    .arg( "project::proj-tgt3" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out ).trim().to_owned();
  let count : i64 = output.parse().unwrap_or( -1 );
  assert!(
    count >= 0,
    "EC-3: target::entries must output a non-negative integer; got: {output}"
  );
}

// test_kind: bug_reproducer(BUG-667)
//
// ## Root Cause
// `.storage.count` matched `target::` as given, so `SESSIONS` fell to the error
// arm, whose `Invalid target: …` was a message no doc gives.
//
// ## Why Not Caught
// This test, though named `…_accepted`, asserted exit 1: it was written to the
// binary, not to the spec's EC-4.
//
// ## Fix Applied
// The value is lowercased before the match, and a bad one fails with the
// documented `target must be projects|sessions|entries|conversations, got {value}`.
//
// ## Prevention
// This test asserts EC-4 as the spec states it: `SESSIONS` counts what
// `sessions` counts, which differs here from the project count, so a value
// matched to the wrong arm fails it.
//
// ## Pitfall
// A test that pins what the binary does, not what its spec says, locks a bug
// in; a test name at odds with its own assertion is the sign.

/// EC-4: Value "SESSIONS" accepted (case-insensitive).
///
/// ## Purpose
/// Validates that `target::` is matched in any case.
///
/// ## Coverage
/// Exit 0; `target::SESSIONS` counts the two sessions `target::sessions` counts.
///
/// ## Validation Strategy
/// Create one project of two sessions. Count with `target::SESSIONS` and with
/// `target::sessions`, and assert the same count, `2`.
///
/// ## Related Requirements
/// `tests/docs/cli/param/16_target.md` — EC-4
#[ test ]
fn ec_4_target_uppercase_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-tgt4", "sess-a", 2 );
  common::write_test_session( root.path(), "proj-tgt4", "sess-b", 2 );
  let count = | target : &str |
  {
    common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .arg( ".storage.count" )
      .arg( format!( "target::{target}" ) )
      .output()
      .unwrap()
  };

  let ( upper, lower ) = ( count( "SESSIONS" ), count( "sessions" ) );
  common::assert_exit( &upper, 0 );
  common::assert_exit( &lower, 0 );
  assert_eq!( common::stdout( &upper ).trim(), "2", "EC-4: the two sessions" );
  assert_eq!
  (
    common::stdout( &upper ),
    common::stdout( &lower ),
    "EC-4: `SESSIONS` must count what `sessions` counts",
  );
}

/// EC-5: Invalid value "files" rejected with error.
///
/// ## Purpose
/// Validates that "files" is not a valid target value.
///
/// ## Coverage
/// Exit 1; stderr is `target must be projects|sessions|entries|conversations, got files`.
///
/// ## Validation Strategy
/// Run `.storage.count target::files`. Assert exit 1 and error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/16_target.md` — EC-5
#[ test ]
fn ec_5_target_files_rejected()
{
  // An empty storage root: should the value pass, the count must not read the
  // real storage.
  let root = TempDir::new().unwrap();
  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .arg( "target::files" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert_eq!
  (
    err.trim_end(),
    "target must be projects|sessions|entries|conversations, got files",
    "EC-5: the documented message",
  );
}

/// EC-6: Omitted defaults to "projects".
///
/// ## Purpose
/// Validates that omitting `target::` defaults to counting projects.
///
/// ## Coverage
/// Exit 0; numeric output matching project count (same as `target::projects`).
///
/// ## Validation Strategy
/// Create fixture. Run `.storage.count` and `.storage.count target::projects`.
/// Assert identical output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/16_target.md` — EC-6
#[ test ]
fn ec_6_target_omitted_defaults_to_projects()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-tgt6", "sess", 2 );

  let out_default = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .output()
    .unwrap();

  let out_explicit = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .arg( "target::projects" )
    .output()
    .unwrap();

  common::assert_exit( &out_default, 0 );
  common::assert_exit( &out_explicit, 0 );
  assert_eq!(
    common::stdout( &out_default ).trim(),
    common::stdout( &out_explicit ).trim(),
    "EC-6: omitted target must match target::projects output"
  );
}

/// EC-7: `target::sessions` without `project::` counts all sessions.
///
/// ## Purpose
/// Validates that `target::sessions` without `project::` counts across all projects.
///
/// ## Coverage
/// Exit 0; count reflects all sessions in storage (no implicit project filter).
///
/// ## Validation Strategy
/// Create sessions in two different projects. Run `.storage.count target::sessions`.
/// Assert count >= 2.
///
/// ## Related Requirements
/// `tests/docs/cli/param/16_target.md` — EC-7
#[ test ]
fn ec_7_target_sessions_counts_all_without_project()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-a7", "sess-a", 2 );
  common::write_test_session( root.path(), "proj-b7", "sess-b", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .arg( "target::sessions" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out ).trim().to_owned();
  let count : i64 = output.parse().unwrap_or( 0 );
  assert!(
    count >= 2,
    "EC-7: session count across two projects must be >= 2; got: {count}"
  );
}
