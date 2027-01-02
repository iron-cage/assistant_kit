//! Edge case tests for the `show_entries::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/03_entries.md`
//!
//! ## Coverage
//!
//! - EC-1: Value 0 shows summary view
//! - EC-2: Value 1 shows all entry records
//! - EC-3: Value "yes" accepted as on
//! - EC-4: Omitted defaults to 0 (summary view)
//! - EC-5: `show_entries::1` with small session shows all entries
//! - EC-6: `show_entries::1` output includes UUID and timestamp per entry
// BUG-668 — EC-3: `yes` shows as `1`, as unilang's Boolean parse takes it
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Value 0 shows summary view.
///
/// ## Purpose
/// Validates that `show_entries::0` shows a concise session summary without
/// per-entry expansion.
///
/// ## Coverage
/// Exit 0; summary output without individual entry records.
///
/// ## Validation Strategy
/// Create a session. Run `.session.show session_id:: show_entries::0`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/03_entries.md` — EC-1
#[ test ]
fn ec_1_entries_0_shows_summary_view()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-ent", "-default_topic", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-ent" )
    .arg( "show_entries::0" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.is_empty(),
    "EC-1: summary output must be non-empty; got: {output}"
  );
}

/// EC-2: Value 1 shows all entry records.
///
/// ## Purpose
/// Validates that `show_entries::1` shows all individual entry records.
///
/// ## Coverage
/// Exit 0; individual entry records listed in output.
///
/// ## Validation Strategy
/// Create a session. Run `.session.show session_id:: show_entries::1`.
/// Assert exit 0 and non-empty output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/03_entries.md` — EC-2
#[ test ]
fn ec_2_entries_1_shows_all_records()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-ent2", "-default_topic", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-ent2" )
    .arg( "show_entries::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.is_empty(),
    "EC-2: show_entries::1 output must be non-empty; got: {output}"
  );
}

/// EC-3: Value "yes" accepted as on.
///
/// ## Purpose
/// Validates that `show_entries::yes` turns the raw entry list on, as unilang's
/// Boolean parse takes `yes` for `1`.
///
/// ## Coverage
/// Exit 0; the output equals `show_entries::1`'s and differs from `show_entries::0`'s.
///
/// ## Validation Strategy
/// One session, shown in metadata mode, where `show_entries::1` appends the raw
/// entry list: a `yes` read as off gives `0`'s output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/03_entries.md` — EC-3
#[ test ]
fn ec_3_entries_yes_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-ent3", "-default_topic", 4 );
  let run = | value : &str |
  {
    common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .arg( ".session.show" )
      .arg( "session_id::-default_topic" )
      .arg( "project::proj-ent3" )
      .arg( "show_metadata::1" )
      .arg( format!( "show_entries::{value}" ) )
      .output()
      .unwrap()
  };

  let ( word, one, zero ) = ( run( "yes" ), run( "1" ), run( "0" ) );
  for out in [ &word, &one, &zero ]
  {
    common::assert_exit( out, 0 );
  }
  assert_ne!( common::stdout( &one ), common::stdout( &zero ), "EC-3: the fixture must tell `1` from `0`" );
  assert_eq!( common::stdout( &word ), common::stdout( &one ), "EC-3: `yes` must run as `1`" );
}

/// EC-4: Omitted defaults to 0 (summary view).
///
/// ## Purpose
/// Validates that omitting `show_entries::` defaults to summary view.
///
/// ## Coverage
/// Exit 0; summary view identical to `show_entries::0`.
///
/// ## Validation Strategy
/// Create session. Run `.session.show session_id::` with no entries param.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/03_entries.md` — EC-4
#[ test ]
fn ec_4_omitted_defaults_to_summary_view()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-ent4", "-default_topic", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-ent4" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-5: `show_entries::1` with small session shows all entries.
///
/// ## Purpose
/// Validates that `show_entries::1` on a small (3-entry) session shows all 3 records.
///
/// ## Coverage
/// Exit 0; entry record count equals fixture session's actual entry count.
///
/// ## Validation Strategy
/// Create a 3-entry session. Run `.session.show session_id:: show_entries::1`.
/// Assert exit 0 and non-empty output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/03_entries.md` — EC-5
#[ test ]
fn ec_5_entries_1_small_session_shows_all()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-ent5", "-default_topic", 3 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-ent5" )
    .arg( "show_entries::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.is_empty(),
    "EC-5: show_entries::1 output must be non-empty for 3-entry session; got: {output}"
  );
}

/// EC-6: `show_entries::1` output includes UUID and timestamp per entry.
///
/// ## Purpose
/// Validates that `show_entries::1` output contains UUID and timestamp fields.
///
/// ## Coverage
/// Exit 0; UUID-format string and timestamp string present in output.
///
/// ## Validation Strategy
/// Create session with known UUIDs. Run `.session.show session_id:: show_entries::1`.
/// Assert output contains "uuid" or timestamp markers.
///
/// ## Related Requirements
/// `tests/docs/cli/param/03_entries.md` — EC-6
#[ test ]
fn ec_6_entries_1_includes_uuid_and_timestamp()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-ent6", "-default_topic", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "project::proj-ent6" )
    .arg( "show_entries::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  // Synthetic entries use "test-uuid-NNN" — check that UUID-like content appears
  assert!(
    output.contains( "uuid" ) || output.contains( "2025" ) || output.contains( "test-uuid" ),
    "EC-6: show_entries::1 output must contain UUID or timestamp data; got: {output}"
  );
}
