//! Edge case tests for the `agent::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/01_agent.md`
//!
//! ## Coverage
//!
//! - EC-1: Value 0 accepted (main sessions only)
//! - EC-2: Value 1 accepted (agent sessions only)
//! - EC-3: Value 2 rejected
//! - EC-4: String "yes" accepted as truthy
//! - EC-5: Unset returns all session types
//! - EC-6, EC-7: removed with `.list`'s auto-enabled session display (task 633); the IDs stay retired
//! - EC-8: `agent::1` drops projects that hold no agent session
//!
//! Every case runs on `.project.list`, the filter's remaining listing command;
//! `detail::sessions` is what puts session IDs in its output.

mod common;

use tempfile::TempDir;

/// Isolated home holding one project at `cwd`: main session `session-main`
/// plus flat agent session `agent-abc123` attached to it, 2 entries each.
fn agent_fixture() -> ( TempDir, TempDir )
{
  let home = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let storage_root = home.path().join( ".claude" );
  let encoded = common::write_path_project_session( &storage_root, cwd.path(), "session-main", 2 );
  common::write_flat_agent_session( &storage_root, &encoded, "abc123", "session-main", 2 );
  ( home, cwd )
}

/// `.project.list detail::sessions scope::global [extra]` in the fixture.
fn list_sessions( home : &TempDir, cwd : &TempDir, extra : &[ &str ] ) -> std::process::Output
{
  let mut args = vec![ ".project.list", "detail::sessions", "scope::global" ];
  args.extend_from_slice( extra );
  common::clg_in( home.path(), cwd.path(), &args )
}

/// EC-1: Value 0 accepted (main sessions only).
///
/// ## Purpose
/// Validates that `agent::0` keeps main sessions and drops agent sessions,
/// including the agent annotation on the main session's line.
///
/// ## Coverage
/// Exit 0; `session-main` listed; `agent-abc123` and the `[1 agent` annotation absent.
///
/// ## Validation Strategy
/// One main session with an attached flat agent session. Run the listing with
/// `agent::0`. Assert the main ID appears and no trace of the agent does.
///
/// ## Related Requirements
/// `tests/docs/cli/param/01_agent.md` — EC-1
#[ test ]
fn ec_1_agent_0_main_sessions_only()
{
  let ( home, cwd ) = agent_fixture();
  let out = list_sessions( &home, &cwd, &[ "agent::0" ] );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!( output.contains( "session-main" ), "EC-1: main session must appear with agent::0; got: {output}" );
  assert!( !output.contains( "agent-abc123" ), "EC-1: agent session must not appear with agent::0; got: {output}" );
  assert!( !output.contains( "[1 agent" ), "EC-1: agent annotation must not appear with agent::0; got: {output}" );
}

/// EC-2: Value 1 accepted (agent sessions only).
///
/// ## Purpose
/// Validates that `agent::1` lists agent sessions by ID and drops main sessions.
///
/// ## Coverage
/// Exit 0; `agent-abc123` listed; `session-main` absent.
///
/// ## Validation Strategy
/// One main session with an attached flat agent session. Run the listing with
/// `agent::1`. Assert the agent ID appears and the main ID does not.
///
/// ## Related Requirements
/// `tests/docs/cli/param/01_agent.md` — EC-2
#[ test ]
fn ec_2_agent_1_agent_sessions_only()
{
  let ( home, cwd ) = agent_fixture();
  let out = list_sessions( &home, &cwd, &[ "agent::1" ] );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!( output.contains( "agent-abc123" ), "EC-2: agent session must appear with agent::1; got: {output}" );
  assert!( !output.contains( "session-main" ), "EC-2: main session must not appear with agent::1; got: {output}" );
}

/// EC-3: Value 2 rejected.
///
/// ## Purpose
/// Validates that `agent::2` is rejected as an invalid boolean.
///
/// ## Coverage
/// Exit 1; the error names the `agent` argument and its Boolean type.
///
/// ## Validation Strategy
/// Run `.project.list agent::2`. Assert exit 1 and the coercion error on stderr.
///
/// ## Related Requirements
/// `tests/docs/cli/param/01_agent.md` — EC-3
#[ test ]
fn ec_3_agent_2_rejected()
{
  let ( home, cwd ) = agent_fixture();
  let out = common::clg_in( home.path(), cwd.path(), &[ ".project.list", "agent::2" ] );

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "'agent'" ) && err.contains( "Boolean" ),
    "EC-3: agent::2 must fail Boolean coercion naming the argument; got: {err}"
  );
}

/// EC-4: String "yes" accepted as truthy.
///
/// ## Purpose
/// Validates that the Boolean parser accepts `yes` as a truthy spelling, so
/// `agent::yes` filters exactly like `agent::1`.
///
/// ## Coverage
/// Exit 0; output identical to `agent::1` once relative times are normalized.
///
/// ## Validation Strategy
/// One main session with an attached flat agent session. Run the listing with
/// `agent::yes` and with `agent::1`. Assert both succeed and match.
///
/// ## Related Requirements
/// `tests/docs/cli/param/01_agent.md` — EC-4
#[ test ]
fn ec_4_agent_yes_accepted()
{
  let ( home, cwd ) = agent_fixture();
  let out_yes = list_sessions( &home, &cwd, &[ "agent::yes" ] );
  let out_one = list_sessions( &home, &cwd, &[ "agent::1" ] );

  common::assert_exit( &out_yes, 0 );
  common::assert_exit( &out_one, 0 );
  assert_eq!(
    common::normalize_relative_time( &common::stdout( &out_yes ) ),
    common::normalize_relative_time( &common::stdout( &out_one ) ),
    "EC-4: agent::yes must filter exactly like agent::1"
  );
}

/// EC-5: Unset returns all session types.
///
/// ## Purpose
/// Validates that omitting `agent::` keeps both kinds: the main session is
/// listed and its agent session is still counted on that line.
///
/// ## Coverage
/// Exit 0; `session-main` listed with its `[1 agent` annotation.
///
/// ## Validation Strategy
/// One main session with an attached flat agent session. Run the listing with
/// no `agent::`. Assert the main ID and the agent annotation both appear.
///
/// ## Related Requirements
/// `tests/docs/cli/param/01_agent.md` — EC-5
#[ test ]
fn ec_5_unset_returns_all_session_types()
{
  let ( home, cwd ) = agent_fixture();
  let out = list_sessions( &home, &cwd, &[] );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!( output.contains( "session-main" ), "EC-5: main session must appear without agent::; got: {output}" );
  assert!( output.contains( "[1 agent" ), "EC-5: agent session must still be counted without agent::; got: {output}" );
}

/// EC-8: `agent::1` drops projects that hold no agent session.
///
/// ## Purpose
/// Validates that the filter applies at project level too: a project left
/// with no matching session disappears from the listing instead of showing
/// as an empty entry.
///
/// ## Coverage
/// Exit 0; the project with an agent session is listed, the agent-free project is not.
///
/// ## Validation Strategy
/// Two projects: the fixture's (main + agent) and a second one holding only
/// `solo-session`. Run the listing with `agent::1`. Assert the agent session
/// appears and the second project's path and session do not.
///
/// ## Related Requirements
/// `tests/docs/cli/param/01_agent.md` — EC-8
#[ test ]
fn ec_8_agent_1_drops_projects_without_agents()
{
  let ( home, cwd ) = agent_fixture();
  let solo = TempDir::new().unwrap();
  common::write_path_project_session( &home.path().join( ".claude" ), solo.path(), "solo-session", 2 );
  let out = list_sessions( &home, &cwd, &[ "agent::1" ] );

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  let solo_path = solo.path().display().to_string();
  assert!( output.contains( "agent-abc123" ), "EC-8: agent session must appear; got: {output}" );
  assert!( !output.contains( "solo-session" ), "EC-8: agent-free project's session must not appear; got: {output}" );
  assert!( !output.contains( &solo_path ), "EC-8: agent-free project must drop out of the listing; got: {output}" );
}
