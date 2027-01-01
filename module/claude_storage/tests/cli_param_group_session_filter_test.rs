//! Interaction tests for the Session Filter parameter group.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param_group/04_session_filter.md`
//!
//! ## Coverage
//!
//! - CC-1..CC-4: removed with `.list`'s auto-enabled session display and its `show_sessions::` override (task 633); the IDs stay retired
//! - CC-5: `session::` + `agent::` combined filters sessions by both
//! - CC-6: `session::` + `min_entries::` combined filters by both criteria
//! - CC-7: All three filters are AND-combined (not OR)
//!
//! Every case runs on `.project.list`, the group's only full implementor;
//! `detail::sessions` is what puts session IDs in its output.

mod common;

use tempfile::TempDir;

/// Isolated home plus a project directory `cwd`; returns the storage root
/// and the encoded project ID sessions are written under.
fn empty_project() -> ( TempDir, TempDir, std::path::PathBuf, String )
{
  let home = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let storage_root = home.path().join( ".claude" );
  let encoded = claude_storage_core::encode_path( cwd.path() ).expect( "encode project path" );
  ( home, cwd, storage_root, encoded )
}

/// `.project.list detail::sessions scope::global [filters]` in the fixture.
fn list_sessions( home : &TempDir, cwd : &TempDir, filters : &[ &str ] ) -> std::process::Output
{
  let mut args = vec![ ".project.list", "detail::sessions", "scope::global" ];
  args.extend_from_slice( filters );
  common::clg_in( home.path(), cwd.path(), &args )
}

/// CC-5: `session::` + `agent::` combined filters sessions by both.
///
/// ## Purpose
/// Verify that `session::commit agent::1` keeps only sessions that match
/// BOTH the "commit" substring AND the agent filter.
///
/// ## Coverage
/// AND combination of `session::` and `agent::`; only the dual-matching session listed; exit 0.
///
/// ## Validation Strategy
/// Main `main-commit` (fails `agent::1`), agent `agent-commit-123` (passes
/// both), agent `agent-other-456` (fails `session::commit`). Assert only the
/// dual match appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/04_session_filter.md` — CC-5
#[ test ]
fn cc_5_session_and_agent_combined_filters_by_both()
{
  let ( home, cwd, root, encoded ) = empty_project();
  common::write_test_session( &root, &encoded, "main-commit", 2 );
  common::write_flat_agent_session( &root, &encoded, "commit-123", "main-commit", 2 );
  common::write_flat_agent_session( &root, &encoded, "other-456", "main-commit", 2 );
  let out = list_sessions( &home, &cwd, &[ "session::commit", "agent::1" ] );

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "agent-commit-123" ), "CC-5: agent-commit-123 must appear (matches both filters); got:\n{s}" );
  assert!( !s.contains( "agent-other-456" ), "CC-5: agent-other-456 must not appear (no 'commit' substring); got:\n{s}" );
  assert!( !s.contains( "main-commit" ), "CC-5: main-commit must not appear (fails agent::1); got:\n{s}" );
}

/// CC-6: `session::` + `min_entries::` combined filters by both criteria.
///
/// ## Purpose
/// Verify that `session::commit min_entries::5` keeps only sessions that
/// match BOTH the "commit" substring AND have at least 5 entries.
///
/// ## Coverage
/// AND combination of `session::` and `min_entries::`; only the dual-qualifying session listed; exit 0.
///
/// ## Validation Strategy
/// `short-commit` (3 entries, fails `min_entries::5`), `long-commit`
/// (8 entries, passes both), `long-default` (8 entries, fails
/// `session::commit`). Assert only the dual match appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/04_session_filter.md` — CC-6
#[ test ]
fn cc_6_session_and_min_entries_combined_filters_by_both_criteria()
{
  let ( home, cwd, root, encoded ) = empty_project();
  common::write_test_session( &root, &encoded, "short-commit", 3 );
  common::write_test_session( &root, &encoded, "long-commit", 8 );
  common::write_test_session( &root, &encoded, "long-default", 8 );
  let out = list_sessions( &home, &cwd, &[ "session::commit", "min_entries::5" ] );

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "long-commit" ), "CC-6: long-commit must appear (matches both criteria); got:\n{s}" );
  assert!( !s.contains( "short-commit" ), "CC-6: short-commit must not appear (below min_entries); got:\n{s}" );
  assert!( !s.contains( "long-default" ), "CC-6: long-default must not appear (no 'commit' substring); got:\n{s}" );
}

/// CC-7: All three filters are AND-combined (not OR).
///
/// ## Purpose
/// Verify that `session::commit agent::1 min_entries::5` keeps only sessions
/// satisfying all three conditions at once.
///
/// ## Coverage
/// Strict AND semantics: one candidate passes all three, and each filter
/// alone rejects one other candidate; only the full match listed; exit 0.
///
/// ## Validation Strategy
/// Under a 2-entry main `main-anchor`: agent `agent-commit-long` (6 entries,
/// passes all), agent `agent-other-long` (fails `session::`), agent
/// `agent-commit-short` (2 entries, fails `min_entries::`); plus main
/// `main-commit-long` (6 entries, fails `agent::`). Assert only the full
/// match appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/04_session_filter.md` — CC-7
#[ test ]
fn cc_7_all_three_filters_are_and_combined_not_or()
{
  let ( home, cwd, root, encoded ) = empty_project();
  common::write_test_session( &root, &encoded, "main-anchor", 2 );
  common::write_flat_agent_session( &root, &encoded, "commit-long", "main-anchor", 6 );
  common::write_flat_agent_session( &root, &encoded, "other-long", "main-anchor", 6 );
  common::write_flat_agent_session( &root, &encoded, "commit-short", "main-anchor", 2 );
  common::write_test_session( &root, &encoded, "main-commit-long", 6 );
  let out = list_sessions( &home, &cwd, &[ "session::commit", "agent::1", "min_entries::5" ] );

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "agent-commit-long" ), "CC-7: agent-commit-long must appear (satisfies all three); got:\n{s}" );
  assert!( !s.contains( "agent-other-long" ), "CC-7: agent-other-long must not appear (fails session::); got:\n{s}" );
  assert!( !s.contains( "agent-commit-short" ), "CC-7: agent-commit-short must not appear (fails min_entries::); got:\n{s}" );
  assert!( !s.contains( "main-commit-long" ), "CC-7: main-commit-long must not appear (fails agent::); got:\n{s}" );
}
