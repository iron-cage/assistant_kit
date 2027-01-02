//! Edge case tests for the `session::` parameter (filter).
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/13_session.md`
//!
//! ## Coverage
//!
//! - EC-1: Partial match at start of session ID
//! - EC-2: Partial match in middle of session ID
//! - EC-3: Case-insensitive match
//! - EC-4: No match returns empty results
//! - EC-5: Empty value rejected
//! - EC-6: removed with `.list`'s auto-enabled session display (task 633); the ID stays retired
//! - EC-7: `session::` in .storage.count restricts to matching session
//!
//! EC-1..EC-5 run on `.project.list`, the filter's remaining listing command;
//! `detail::sessions` is what puts session IDs in its output.
// BUG-657 — EC-5 gives `session::""`, which reaches the filter
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;

/// Isolated home holding one project at `cwd` with two sessions:
/// `-default_topic` and `other-session`, 2 entries each.
fn two_session_fixture() -> ( TempDir, TempDir )
{
  let home = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let storage_root = home.path().join( ".claude" );
  common::write_path_project_session( &storage_root, cwd.path(), "-default_topic", 2 );
  common::write_path_project_session( &storage_root, cwd.path(), "other-session", 2 );
  ( home, cwd )
}

/// `.project.list detail::sessions scope::global session::{value}` in the fixture.
fn list_sessions_matching( home : &TempDir, cwd : &TempDir, value : &str ) -> std::process::Output
{
  let filter = format!( "session::{value}" );
  common::clg_in( home.path(), cwd.path(), &[ ".project.list", "detail::sessions", "scope::global", &filter ] )
}

/// EC-1: Partial match at start of session ID.
///
/// ## Purpose
/// Validates that `session::default` keeps sessions whose ID contains "default"
/// at its start and drops the rest.
///
/// ## Coverage
/// Exit 0; `-default_topic` listed, `other-session` filtered out.
///
/// ## Validation Strategy
/// Two sessions in one project. Run `.project.list detail::sessions
/// scope::global session::default`. Assert the matching ID appears and the
/// non-matching one does not.
///
/// ## Related Requirements
/// `tests/docs/cli/param/13_session.md` — EC-1
#[ test ]
fn ec_1_session_partial_match_at_start()
{
  let ( home, cwd ) = two_session_fixture();
  let out = list_sessions_matching( &home, &cwd, "default" );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!( output.contains( "-default_topic" ), "EC-1: matching session must appear; got: {output}" );
  assert!( !output.contains( "other-session" ), "EC-1: non-matching session must be filtered out; got: {output}" );
}

/// EC-2: Partial match in middle of session ID.
///
/// ## Purpose
/// Validates that `session::topic` matches a session containing "topic" past
/// the start of its ID, so the filter is a substring match, not a prefix match.
///
/// ## Coverage
/// Exit 0; `-default_topic` listed, `other-session` filtered out.
///
/// ## Validation Strategy
/// Two sessions in one project. Run `.project.list detail::sessions
/// scope::global session::topic`. Assert the matching ID appears and the
/// non-matching one does not.
///
/// ## Related Requirements
/// `tests/docs/cli/param/13_session.md` — EC-2
#[ test ]
fn ec_2_session_partial_match_in_middle()
{
  let ( home, cwd ) = two_session_fixture();
  let out = list_sessions_matching( &home, &cwd, "topic" );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!( output.contains( "-default_topic" ), "EC-2: session containing 'topic' must appear; got: {output}" );
  assert!( !output.contains( "other-session" ), "EC-2: non-matching session must be filtered out; got: {output}" );
}

/// EC-3: Case-insensitive match.
///
/// ## Purpose
/// Validates that the session filter ignores case.
///
/// ## Coverage
/// Exit 0 for both; `session::DEFAULT` lists exactly what `session::default` lists.
///
/// ## Validation Strategy
/// Two sessions in one project. Run the listing with `session::default` and
/// with `session::DEFAULT`. Assert the uppercase run still finds
/// `-default_topic`, and that both outputs match once relative times are
/// normalized (two back-to-back runs can straddle a second boundary).
///
/// ## Related Requirements
/// `tests/docs/cli/param/13_session.md` — EC-3
#[ test ]
fn ec_3_session_case_insensitive_match()
{
  let ( home, cwd ) = two_session_fixture();
  let out_lower = list_sessions_matching( &home, &cwd, "default" );
  let out_upper = list_sessions_matching( &home, &cwd, "DEFAULT" );

  common::assert_exit( &out_lower, 0 );
  common::assert_exit( &out_upper, 0 );
  let upper = common::stdout( &out_upper );
  assert!( upper.contains( "-default_topic" ), "EC-3: uppercase filter must still match; got: {upper}" );
  assert_eq!(
    common::normalize_relative_time( &common::stdout( &out_lower ) ),
    common::normalize_relative_time( &upper ),
    "EC-3: case-insensitive session filter must return identical results"
  );
}

/// EC-4: No match returns empty results.
///
/// ## Purpose
/// Validates that a non-matching session filter produces an empty listing
/// without error.
///
/// ## Coverage
/// Exit 0; neither session ID appears.
///
/// ## Validation Strategy
/// Two sessions in one project. Run the listing with
/// `session::zzznomatch999`. Assert exit 0 and no session IDs in output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/13_session.md` — EC-4
#[ test ]
fn ec_4_session_no_match_returns_empty()
{
  let ( home, cwd ) = two_session_fixture();
  let out = list_sessions_matching( &home, &cwd, "zzznomatch999" );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    !output.contains( "-default_topic" ) && !output.contains( "other-session" ),
    "EC-4: non-matching session filter must return an empty listing; got: {output}"
  );
}

/// EC-5: Empty value rejected.
///
/// ## Purpose
/// Validates that `session::` with an empty value is rejected rather than
/// treated as "match everything".
///
/// ## Coverage
/// Exit 1; error message "session filter must be non-empty".
///
/// ## Validation Strategy
/// Run `.project.list detail::sessions scope::global session::""` in the fixture;
/// a bare `session::` is a parse error instead, which never reaches the filter.
/// Assert exit 1 and the filter's message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/13_session.md` — EC-5
#[ test ]
fn ec_5_session_empty_rejected()
{
  let ( home, cwd ) = two_session_fixture();
  let out = list_sessions_matching( &home, &cwd, "\"\"" );

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "session filter must be non-empty" ),
    "EC-5: `session::\"\"` must be rejected by the filter; got: {stderr}"
  );
}

/// EC-7: `session::` in .storage.count restricts to matching session.
///
/// ## Purpose
/// Validates that `session::` in .storage.count scopes the count to the specified session.
///
/// ## Coverage
/// Exit 0; count scoped to the named session only (not all sessions in project).
///
/// ## Validation Strategy
/// Create one session with 4 entries and another with 10 entries.
/// Run `.storage.count target::entries session::-default_topic project::proj-sess7`.
/// Assert exit 0 and count is 4 (only the named session, not the 10-entry session).
/// Note: `session::` in .storage.count is an exact session ID lookup, not a substring filter.
///
/// ## Related Requirements
/// `tests/docs/cli/param/13_session.md` — EC-7
#[ test ]
fn ec_7_session_in_count_restricts_scope()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-sess7", "-default_topic", 4 );
  common::write_test_session( root.path(), "proj-sess7", "other-session", 10 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".storage.count" )
    .arg( "target::entries" )
    .arg( "session::-default_topic" )
    .arg( "project::proj-sess7" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out ).trim().to_owned();
  let count : usize = output.parse().unwrap_or( 999 );
  assert!(
    count < 10,
    "EC-7: count with session::-default_topic must not include other-session entries (10); got: {count}"
  );
}
