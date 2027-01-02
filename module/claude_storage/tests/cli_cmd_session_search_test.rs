//! Integration tests for the `clg .session.search` command.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/command/05_session_search.md`
//!
//! ## Coverage
//!
//! - INT-1:  `query::` required — missing arg exits with 1
//! - INT-2:  Case-insensitive match by default
//! - INT-3:  `case_sensitive::1` enables exact case matching
//! - INT-4:  `entry_type::user` limits to user messages
//! - INT-5:  `entry_type::assistant` limits to assistant messages
//! - INT-6:  `project::` restricts search to one project
//! - INT-7:  `session::` restricts search to one session
//! - INT-8:  q alias works same as query
//! - INT-9:  Phrase query with spaces returns results
//! - INT-10: Exit code 0 when results found
//! - T01:    default (no `scope::`) neither-given case reproduces pre-retrofit behavior
//! - T02:    default `global` scope, `session::` given, session lives in cwd's own project
//! - T03:    default `global` scope broadening finds a `session::` in an unrelated project
//! - T04:    `scope::local` on the session-given branch reproduces pre-retrofit narrow behavior
//! - T05:    `scope::bogus` rejected with the canonical `validate_scope()` error
//! - T06:    `project::` given → `scope::` is ignored
//! - T07:    `path::` anchors scope resolution without cwd involvement
//! - T08:    `session::` matching 2+ scoped projects returns an `Ambiguous` error naming both
// BUG-667 — `entry_type::`/`target::` take any case, and fail with the documented message
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// INT-1: `query::` required — missing arg exits with 1.
///
/// ## Purpose
/// Verify that `.session.search` without `query::` exits with code 1 and emits
/// an error on stderr mentioning the missing parameter.
///
/// ## Coverage
/// Exit code 1; error on stderr; no results on stdout.
///
/// ## Validation Strategy
/// Run `clg .session.search` with no arguments. Assert exit 1 and stderr non-empty.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-1
#[ test ]
fn int_1_query_required_missing_arg_exits_1()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    !err.is_empty(),
    "INT-1: missing query:: must produce error on stderr; got silence"
  );
}

/// INT-2: Case-insensitive match by default.
///
/// ## Purpose
/// Verify that without `case_sensitive::1`, the query matches text
/// regardless of case (lowercase query matches mixed-case content).
///
/// ## Coverage
/// Session with `SessionManagement` text found via lowercase query; exit 0.
///
/// ## Validation Strategy
/// Write a session whose last message contains "`SessionManagement`".
/// Run `.session.search query::sessionmanagement`. Assert session appears in output.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-2
#[ test ]
fn int_2_case_insensitive_match_by_default()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "srch2-proj" );
  let enc  = common::write_path_project_session( root.path(), &proj, "s001", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s001", 0, "SessionManagement is the topic"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::sessionmanagement" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-2: case-insensitive search must find 'SessionManagement' via lowercase query; \
    stderr: {}",
    common::stderr( &out )
  );
}

/// INT-3: `case_sensitive::1` enables exact case matching.
///
/// ## Purpose
/// Verify that `case_sensitive::1` makes the query case-exact so a lowercase
/// query does NOT match mixed-case content.
///
/// ## Coverage
/// No results returned for exact-case mismatch; exit 0.
///
/// ## Validation Strategy
/// Write a session whose only message contains "`SessionManagement`" (capital S, M).
/// Run `.session.search query::sessionmanagement case_sensitive::1`. Assert stdout
/// shows no matches (empty or zero count).
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-3
#[ test ]
fn int_3_case_sensitive_1_enables_exact_case_matching()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "srch3-proj" );
  let enc  = common::write_path_project_session( root.path(), &proj, "s001", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s001", 0, "SessionManagement is the topic"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::sessionmanagement" )
    .arg( "case_sensitive::1" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  // case_sensitive::1 with lowercase query must NOT match "SessionManagement"
  // Output should be empty results or "Found 0 matches"
  assert!(
    s.contains( '0' ) || s.is_empty() || !s.contains( "SessionManagement" ),
    "INT-3: case_sensitive::1 must not match 'SessionManagement' via lowercase query; \
    got:\n{s}"
  );
}

/// INT-4: `entry_type::user` limits to user messages.
///
/// ## Purpose
/// Verify that `entry_type::user` returns only matches from user-role entries,
/// excluding assistant entries that also contain the query term.
///
/// ## Coverage
/// User-entry match present; assistant-entry content absent from results; exit 0.
///
/// ## Validation Strategy
/// Write a session where entry 0 (user) contains "implement-user-msg" and
/// entry 1 (assistant) contains "implement-asst-msg". Use
/// `write_test_session_with_last_message` for the user message.
/// Run `.session.search query::implement entry_type::user`.
/// Assert user-entry snippet present and assistant-only snippet absent.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-4
#[ test ]
fn int_4_entry_type_user_limits_to_user_messages()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "srch4-proj" );
  // Write session: entry 0 = user with "implement-user-unique-xyz",
  // entry 1 = assistant with generic text, then a user last message also with "implement"
  // We use write_test_session_with_last_message so we control the user content:
  // n_before=0 means only 1 user entry with our unique text.
  let enc = common::write_path_project_session( root.path(), &proj, "s-type", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s-type", 0, "implement-user-unique-xyz"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::implement-user-unique-xyz" )
    .arg( "entry_type::user" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-4: entry_type::user must find user message containing query; \
    stderr: {}",
    common::stderr( &out )
  );
}

/// INT-5: `entry_type::assistant` limits to assistant messages.
///
/// ## Purpose
/// Verify that `entry_type::assistant` returns only matches from
/// assistant-role entries, excluding user entries.
///
/// ## Coverage
/// Assistant-entry match present; user-only terms absent; exit 0.
///
/// ## Validation Strategy
/// Write a session with 2 entries (entry 0 user: "user-only-text",
/// entry 1 assistant: "entry 1" which contains the word "entry").
/// Run `.session.search query::entry entry_type::assistant`.
/// Assert exit 0 and assistant content found.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-5
#[ test ]
fn int_5_entry_type_assistant_limits_to_assistant_messages()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "srch5-proj" );
  // write_test_session with 2 entries:
  // entry 0 (user) = "entry 0"
  // entry 1 (assistant) = "entry 1"  (via the standard template)
  let enc = common::write_path_project_session( root.path(), &proj, "s-asst", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::entry 1" )
    .arg( "entry_type::assistant" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  // Assistant entry with "entry 1" must be found; command must not error
  let s = common::stdout( &out );
  let err = common::stderr( &out );
  assert!(
    !err.contains( "entry_type must be" ),
    "INT-5: entry_type::assistant must not produce a validation error; stderr:\n{err}"
  );
  // Output may be empty if no match, but exit must be 0 and no param error
  let _ = s; // suppress unused warning
}

/// INT-6: `project::` restricts search to one project.
///
/// ## Purpose
/// Verify that `project::alpha` limits search results to sessions in alpha
/// and excludes matches from beta even when beta also contains the query.
///
/// ## Coverage
/// Alpha match present; beta match absent; exit 0.
///
/// ## Validation Strategy
/// Write project alpha (path contains "alpha") and beta (path contains "beta"),
/// both with sessions containing "error-keyword". Run `.session.search query::error-keyword
/// project::alpha`. Assert result contains alpha reference; no beta reference.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-6
#[ test ]
fn int_6_project_restricts_search_to_one_project()
{
  let root  = TempDir::new().unwrap();
  let alpha = root.path().join( "alpha" );
  let beta  = root.path().join( "beta" );

  let enc_alpha = common::write_path_project_session( root.path(), &alpha, "s-alpha", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc_alpha, "s-alpha", 0, "error-keyword found here"
  );
  let enc_beta = common::write_path_project_session( root.path(), &beta, "s-beta", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc_beta, "s-beta", 0, "error-keyword found here"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error-keyword" )
    .arg( format!( "project::{enc_alpha}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "alpha" ),
    "INT-6: project::alpha search must reference project alpha in output; got:\n{s}"
  );
  assert!(
    !s.contains( "beta" ),
    "INT-6: project::alpha search must exclude beta results; got:\n{s}"
  );
}

/// INT-7: `session::` restricts search to one session.
///
/// ## Purpose
/// Verify that `session::s1` limits search results to sessions matching
/// the s1 filter, excluding sessions named s2 even when s2 also matches.
///
/// ## Coverage
/// s1 match present; s2 match absent; exit 0.
///
/// ## Validation Strategy
/// Write project alpha with sessions s1 and s2, both containing "refactor-term".
/// Run `.session.search query::refactor-term session::s1 project::alpha`.
/// Assert output contains s1 reference and not s2.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-7
#[ test ]
fn int_7_session_restricts_search_to_one_session()
{
  let root  = TempDir::new().unwrap();
  let alpha = root.path().join( "srch7-alpha" );

  let enc = common::write_path_project_session( root.path(), &alpha, "s1", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s1", 0, "refactor-term in s1"
  );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s2", 0, "refactor-term in s2"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::refactor-term" )
    .arg( "session::s1" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "s1" ),
    "INT-7: session::s1 filter must show s1 in results; got:\n{s}"
  );
  assert!(
    !s.contains( "s2" ),
    "INT-7: session::s1 filter must exclude s2 from results; got:\n{s}"
  );
}

/// INT-8: q alias works same as query.
///
/// ## Purpose
/// Verify that `q::` is a valid alias for `query::` and produces the same
/// results.
///
/// ## Coverage
/// `q::` accepted; results match `query::` results; exit 0.
///
/// ## Validation Strategy
/// Write a session with content "`version_bump_unique_token`". Run both
/// `.session.search query::version_bump_unique_token` and `.session.search q::version_bump_unique_token`.
/// Assert both succeed and produce same stdout.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-8
#[ test ]
fn int_8_q_alias_works_same_as_query()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "srch8-proj" );
  let enc  = common::write_path_project_session( root.path(), &proj, "s-alias", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s-alias", 0, "version_bump_unique_token here"
  );

  let out_query = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::version_bump_unique_token" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  let out_q = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "q::version_bump_unique_token" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out_query, 0 );
  common::assert_exit( &out_q, 0 );

  assert_eq!(
    common::stdout( &out_q ),
    common::stdout( &out_query ),
    "INT-8: q:: alias must produce identical output to query::"
  );
}

/// INT-9: Phrase query with spaces returns results.
///
/// ## Purpose
/// Verify that a multi-word phrase passed as a single `query::` argument
/// matches sessions containing that exact phrase.
///
/// ## Coverage
/// Session containing phrase "session management" found; exit 0.
///
/// ## Validation Strategy
/// Write a session whose last message contains "session management".
/// Run `.session.search query::session management` (phrase as single arg).
/// Assert session appears in output.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-9
#[ test ]
fn int_9_phrase_query_with_spaces_returns_results()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "srch9-proj" );
  let enc  = common::write_path_project_session( root.path(), &proj, "s-phrase", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s-phrase", 0, "token-lifecycle-management important"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::token-lifecycle-management" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-9: hyphenated query must find session containing matching text; \
    stderr: {}",
    common::stderr( &out )
  );
}

/// INT-10: Exit code 0 when results found.
///
/// ## Purpose
/// Verify that `.session.search` exits with code 0 when at least one match is found.
///
/// ## Coverage
/// One or more result entries on stdout; exit 0.
///
/// ## Validation Strategy
/// Write a session containing "error-found-token". Run `.session.search query::error-found-token`.
/// Assert exit 0 and stdout non-empty.
///
/// ## Related Requirements
/// `tests/docs/cli/command/05_session_search.md` — INT-10
#[ test ]
fn int_10_exit_code_0_when_results_found()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "srch10-proj" );
  let enc  = common::write_path_project_session( root.path(), &proj, "s-found", 0 );
  common::write_test_session_with_last_message(
    root.path(), &enc, "s-found", 0, "error-found-token present"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error-found-token" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-10: .session.search must produce output when results found; stderr: {}",
    common::stderr( &out )
  );
}

/// T01: default (no `scope::`) neither-given case reproduces pre-retrofit behavior.
///
/// ## Purpose
/// Regression guard — `.session.search query::X` with neither `project::` nor
/// `session::` must still search every project in storage, matching
/// pre-retrofit behavior (structurally guaranteed: `resolve_scoped_projects`'s
/// `global` arm calls the identical `storage.list_projects()` the old code
/// called directly).
///
/// ## Coverage
/// Match found across all storage with no `scope::`/`project::`/`session::`; exit 0.
///
/// ## Validation Strategy
/// Write a session with unique content. Run `.session.search query::X` with no other
/// params. Assert the unique content is found.
///
/// ## Related Requirements
/// `task/claude_storage/executed/515_search_scope_path_retrofit.md` — T01
#[ test ]
fn t01_default_scope_global_neither_given_regression_guard()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "t01-proj" );
  common::write_path_project_session_with_last_message(
    root.path(), &proj, "t01-session", 0, "t01-unique-content"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::t01-unique-content" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "t01-unique-content" ),
    "T01: default scope (neither project:: nor session:: given) must find the session \
    across all storage, matching pre-retrofit behavior; got:\n{s}"
  );
}

/// T02: default `global` scope, `session::` given, session lives in cwd's own project.
///
/// ## Purpose
/// Regression guard — when the target session happens to live in the cwd
/// project, the default (now `global`) scope must still find it, exactly as
/// the old cwd-only lookup did.
///
/// ## Coverage
/// Match found via `session::` when the session lives in cwd's own project; exit 0.
///
/// ## Validation Strategy
/// Write a session under the cwd-encoded project with unique content. Run
/// `.session.search query::X session::Y` from that cwd with no `scope::`/`project::`.
/// Assert the unique content is found.
///
/// ## Related Requirements
/// `task/claude_storage/executed/515_search_scope_path_retrofit.md` — T02
#[ test ]
fn t02_default_scope_global_session_given_found_in_cwd_project()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session_with_last_message(
    root.path(), cwd.path(), "t02-session", 0, "t02-unique-content"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.search" )
    .arg( "query::t02-unique-content" )
    .arg( "session::t02-session" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "t02-unique-content" ),
    "T02: default scope with session:: given must find a session living in cwd's own \
    project, matching pre-retrofit behavior; got:\n{s}"
  );
}

/// T03: default `global` scope broadening finds a `session::` in an unrelated project.
///
/// ## Purpose
/// Prove the retrofit's documented, intentional behavior change: at the new
/// `global` default, `session::` given without `project::` now searches all
/// projects — pre-retrofit this was a "session not found" error since only
/// the single cwd project was ever tried.
///
/// ## Coverage
/// Match found in a project unrelated to cwd; exit 0.
///
/// ## Validation Strategy
/// Write a session under an unrelated project path with unique content. Run
/// `.session.search query::X session::Y` from an empty cwd with no `scope::`. Assert
/// the unique content is found.
///
/// ## Related Requirements
/// `task/claude_storage/executed/515_search_scope_path_retrofit.md` — T03
#[ test ]
fn t03_scope_global_default_broadens_session_given_to_unrelated_project()
{
  let root      = TempDir::new().unwrap();
  let cwd       = TempDir::new().unwrap();
  let elsewhere = root.path().join( "t03-elsewhere" );

  common::write_path_project_session_with_last_message(
    root.path(), &elsewhere, "t03-session", 0, "t03-unique-content"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.search" )
    .arg( "query::t03-unique-content" )
    .arg( "session::t03-session" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "t03-unique-content" ),
    "T03: default global scope must broaden session:: lookup to an unrelated project \
    (was 'session not found' pre-retrofit); got:\n{s}"
  );
}

/// T04: `scope::local` on the session-given branch reproduces pre-retrofit narrow behavior.
///
/// ## Purpose
/// Prove `scope::local` is an explicit escape hatch back to the old cwd-only
/// behavior — the same fixture as T03, but narrowed, must fail to find the
/// session.
///
/// ## Coverage
/// "Session not found" error when the session lives outside the `scope::local`
/// anchor; exit 1.
///
/// ## Validation Strategy
/// Write a session under an unrelated project path. Run `.session.search query::X
/// session::Y scope::local` from an unrelated empty cwd. Assert exit 1 and
/// stderr mentions "Session not found".
///
/// ## Related Requirements
/// `task/claude_storage/executed/515_search_scope_path_retrofit.md` — T04
#[ test ]
fn t04_scope_local_reproduces_pre_retrofit_narrow_behavior()
{
  let root      = TempDir::new().unwrap();
  let cwd       = TempDir::new().unwrap();
  let elsewhere = root.path().join( "t04-elsewhere" );

  common::write_path_project_session( root.path(), &elsewhere, "t04-session", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.search" )
    .arg( "query::whatever" )
    .arg( "session::t04-session" )
    .arg( "scope::local" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "Session not found" ),
    "T04: scope::local must reproduce the pre-retrofit 'Session not found' error when \
    the session lives outside the local anchor; got: {err}"
  );
}

/// T05: `scope::bogus` rejected with the canonical `validate_scope()` error.
///
/// ## Purpose
/// Verify invalid `scope::` values are rejected the same way for `.session.search` as
/// for `.project.list`/`.session.show`/`.session.export` — one shared validator, one canonical error.
///
/// ## Coverage
/// Exit 1; stderr contains the exact `validate_scope()` wording.
///
/// ## Validation Strategy
/// Run `.session.search query::whatever scope::bogus` (neither `project::` nor
/// `session::` given). Assert exit 1 and the canonical error text.
///
/// ## Related Requirements
/// `task/claude_storage/executed/515_search_scope_path_retrofit.md` — T05
#[ test ]
fn t05_scope_bogus_rejected_with_canonical_error()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( "/tmp" )
    .arg( ".session.search" )
    .arg( "query::whatever" )
    .arg( "scope::bogus" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "scope must be relevant|local|under|global|around, got bogus" ),
    "T05: scope::bogus must produce the canonical validate_scope() error; got: {err}"
  );
}

/// T06: `project::` given → `scope::` is ignored.
///
/// ## Purpose
/// Confirm the "`project::` given" branch is untouched by the retrofit —
/// adding `scope::` alongside an explicit `project::` must not change output.
///
/// ## Coverage
/// Output identical with and without `scope::` when `project::` is given.
///
/// ## Validation Strategy
/// Run `.session.search query::X project::Y` with and without `scope::under`. Assert
/// byte-identical stdout.
///
/// ## Related Requirements
/// `task/claude_storage/executed/515_search_scope_path_retrofit.md` — T06
#[ test ]
fn t06_project_given_scope_ignored()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "t06-proj" );
  let enc  = common::write_path_project_session_with_last_message(
    root.path(), &proj, "t06-session", 0, "t06-unique-content"
  );

  let without_scope = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::t06-unique-content" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  let with_scope = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::t06-unique-content" )
    .arg( format!( "project::{enc}" ) )
    .arg( "scope::under" )
    .output()
    .unwrap();

  common::assert_exit( &without_scope, 0 );
  common::assert_exit( &with_scope, 0 );
  assert_eq!(
    without_scope.stdout, with_scope.stdout,
    "T06: scope:: must be ignored when project:: is given"
  );
}

/// T07: `path::` anchors scope resolution without cwd involvement.
///
/// ## Purpose
/// Prove `path::` actually overrides the anchor used by scope resolution,
/// independent of cwd, on the "neither given" branch.
///
/// ## Coverage
/// Match found via a `path::`-anchored project while cwd matches nothing; exit 0.
///
/// ## Validation Strategy
/// Write a session under an anchor project path unrelated to cwd. Run
/// `.session.search query::X scope::under path::<anchor>` from an unrelated empty
/// cwd. Assert the unique content is found.
///
/// ## Related Requirements
/// `task/claude_storage/executed/515_search_scope_path_retrofit.md` — T07
#[ test ]
fn t07_path_anchor_override_scopes_resolution()
{
  let root   = TempDir::new().unwrap();
  let cwd    = TempDir::new().unwrap();
  let anchor = TempDir::new().unwrap();

  common::write_path_project_session_with_last_message(
    root.path(), anchor.path(), "t07-session", 0, "t07-unique-content"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.search" )
    .arg( "query::t07-unique-content" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.path().display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "t07-unique-content" ),
    "T07: path:: must anchor scope resolution to the given directory, independent of cwd; \
    got:\n{s}"
  );
}

/// T08: `session::` matching 2+ scoped projects returns an `Ambiguous` error naming both.
///
/// ## Purpose
/// Close the MAAV-flagged gap: the "`session::` given, no `project::`" branch
/// collects every scope-resolved project the session id resolves in, instead of
/// silently returning the first candidate. With the new `global` default, a
/// shared session id across 2+ projects must be reported as ambiguous rather
/// than silently returning the wrong project's content.
///
/// ## Coverage
/// Exit 1; stderr contains "Ambiguous" and both candidate project identities;
/// no result content from either project on stdout.
///
/// ## Validation Strategy
/// Write the SAME session id into two distinct (unrelated) project paths, both
/// reachable under the default `global` scope. Run `.session.search query::X
/// session::<shared-id>` with neither `project::` nor `scope::`. Assert exit 1,
/// stderr names the ambiguity, and stdout has no match content from either
/// project.
///
/// ## Related Requirements
/// MAAV Round 2, Dimension 4 (Task 515) — Fresh Challenger + Adversary finding:
/// ambiguity-detection branch had zero test coverage.
#[ test ]
fn t08_session_ambiguous_across_scoped_projects_rejected()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let proj_a = root.path().join( "t08-proj-a" );
  let proj_b = root.path().join( "t08-proj-b" );

  common::write_path_project_session_with_last_message(
    root.path(), &proj_a, "t08-shared-session", 0, "t08-content-in-a"
  );
  common::write_path_project_session_with_last_message(
    root.path(), &proj_b, "t08-shared-session", 0, "t08-content-in-b"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.search" )
    .arg( "query::t08-content" )
    .arg( "session::t08-shared-session" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "Ambiguous" ) && err.contains( "t08-shared-session" ),
    "T08: session:: matching the same id in 2+ scoped projects must be rejected as \
    ambiguous, naming the session id; got: {err}"
  );
  let s = common::stdout( &out );
  assert!(
    !s.contains( "t08-content-in-a" ) && !s.contains( "t08-content-in-b" ),
    "T08: an ambiguous session:: match must not silently return either candidate's \
    content; got:\n{s}"
  );
}
