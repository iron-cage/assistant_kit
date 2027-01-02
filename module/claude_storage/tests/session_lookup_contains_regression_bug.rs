//! Bug reproducers for session-ID lookup: a non-prefix substring anywhere in
//! the ID must not match (BUG-490), and an exact ID must win over the longer
//! IDs it prefixes (BUG-654, documented on its own test below).
//!
//! The module-level sections below document BUG-490.
//!
//! ## Root Cause
//!
//! `find_session_mut()` (`src/cli/storage.rs`) and `count_routine`'s own
//! duplicated "entries" lookup (`src/cli/count.rs`) both use
//! `s.id() == id || s.id().contains(id)`. Commit `a405168a` ("docs: restructure
//! CLI documentation...") accidentally changed both call sites from
//! `starts_with` to `contains` while performing unrelated refactor work in the
//! same commit — the doc comment directly above `find_session_mut` still reads
//! "Checks `s.id() == session_id || s.id().starts_with(session_id)`", and three
//! separate CLI docs (`17_session_show.md`, `05_session_search.md`, `06_session_export.md`) still
//! describe "prefix matching" as the contract.
//!
//! ## Why Not Caught
//!
//! Every existing partial-ID test (`test_show_partial_uuid_matching`,
//! `test_search_session_partial_uuid_match`) supplies a genuine prefix (the
//! UUID's own first 8 characters), which matches under both `starts_with` and
//! `contains` — so neither test can distinguish the two behaviors. No test
//! supplied a substring drawn from the middle of a session ID, which is the
//! only input that exposes the divergence.
//!
//! ## Fix Applied
//!
//! Reverted both call sites from `s.id().contains(id)` back to
//! `s.id().starts_with(id)`, restoring Git-style prefix matching for
//! `.show`, `.export`, `.search`, `.tail` (all via the shared
//! `find_session_mut`) and `.count target::entries` (via its own duplicate).
//!
//! ## Prevention
//!
//! When a session/entity lookup predicate is meant to support prefix-only
//! matching, add a negative test asserting that a substring which is NOT a
//! prefix does NOT match — a positive-prefix test alone cannot detect
//! `starts_with`/`contains` regressions.
//!
//! ## Pitfall
//!
//! A commit's stated scope (e.g. "docs: restructure...") is not proof of its
//! actual diff — a mechanical, unrelated one-line logic change can ride along
//! inside a large, legitimately-docs-focused commit and go unnoticed because
//! nothing in the message or review flags it as a behavior change.
// BUG-654 — reproducer, plus the unique-prefix and ambiguous-prefix test

mod common;

use tempfile::TempDir;

/// Test `.session.show` with a mid-string (non-prefix) substring must NOT match (BUG-490)
///
/// ## Root Cause
///
/// `find_session_mut` used `s.id().contains(id)`, so any substring anywhere in
/// the ID matched — not just a leading prefix.
///
/// ## Why Not Caught
///
/// All existing partial-UUID tests used the ID's own first 8 characters (a
/// genuine prefix), which passes under `contains` too.
///
/// ## Fix Applied
///
/// Reverted to `s.id().starts_with(id)` in `find_session_mut`.
///
/// ## Prevention
///
/// Any prefix-matching lookup needs a negative test using a non-leading
/// substring, not only a positive prefix test.
///
/// ## Pitfall
///
/// A `.contains()` predicate silently accepts wrong-but-plausible matches;
/// with short filters and many sessions this can resolve to the wrong session
/// with no indication to the user that a different one was found.
// test_kind: bug_reproducer(BUG-490)
#[ test ]
fn test_show_mid_string_substring_must_not_match()
{
  let storage = TempDir::new().unwrap();
  let session_uuid = "11112222-3333-4444-5555-666677778888";
  // Drawn from the middle of the UUID — not a prefix.
  let mid_substring = "5555-6666";

  common::write_test_session( storage.path(), "contains-regression-proj", session_uuid, 1 );

  let output = common::clg_cmd()
    .args( [ ".session.show", &format!( "session_id::{mid_substring}" ), "project::contains-regression-proj" ] )
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .output()
    .expect( "failed to execute .session.show" );

  let stdout = String::from_utf8_lossy( &output.stdout );
  let stderr = String::from_utf8_lossy( &output.stderr );

  assert!(
    !output.status.success(),
    "A non-prefix substring must not resolve to a session. stdout: {stdout}, stderr: {stderr}"
  );

  assert!(
    stdout.contains( "Session not found" ) || stderr.contains( "Session not found" ),
    "Expected 'Session not found' for a non-prefix substring. stdout: {stdout}, stderr: {stderr}"
  );
}

/// Regression: genuine prefix still matches after the fix (BUG-490)
///
/// ## Purpose
///
/// Confirms reverting to `starts_with` does not break the documented
/// Git-style 8-char UUID prefix feature.
///
/// ## Coverage
///
/// `.session.show` with the session's own leading 8 characters.
///
/// ## Validation Strategy
///
/// Same session as the mid-string test, filtered by its actual prefix.
///
/// ## Related Requirements
///
/// `17_session_show.md` Algorithm step 3: "prefix matching for partial UUIDs
/// (Git-style 8-char prefix)".
#[ test ]
fn test_show_leading_prefix_still_matches()
{
  let storage = TempDir::new().unwrap();
  let session_uuid = "11112222-3333-4444-5555-666677778888";
  let leading_prefix = "11112222";

  common::write_test_session( storage.path(), "contains-regression-prefix-proj", session_uuid, 1 );

  let output = common::clg_cmd()
    .args( [ ".session.show", &format!( "session_id::{leading_prefix}" ), "project::contains-regression-prefix-proj" ] )
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .output()
    .expect( "failed to execute .session.show" );

  let stdout = String::from_utf8_lossy( &output.stdout );
  let stderr = String::from_utf8_lossy( &output.stderr );

  assert!(
    output.status.success(),
    "A genuine leading prefix must still resolve the session. stderr: {stderr}"
  );

  assert!(
    !stdout.contains( "Session not found" ),
    "Leading prefix must not report 'Session not found'. stdout: {stdout}"
  );
}

/// Test `.storage.count target::entries` with a mid-string substring must NOT match (BUG-490)
///
/// ## Root Cause
///
/// `count_routine`'s own duplicated lookup (`src/cli/count.rs`) independently
/// used `s.id().contains(sess_id)`, the same regression as `find_session_mut`
/// but in a separately-maintained copy of the logic.
///
/// ## Why Not Caught
///
/// `count_command_bug_fix.rs`'s only `session::` test uses a full exact
/// session ID (caught by the `==` branch), never a substring.
///
/// ## Fix Applied
///
/// Reverted to `s.id().starts_with(sess_id)` in `count_routine`.
///
/// ## Prevention
///
/// Duplicated lookup logic must carry the same negative-substring test as the
/// shared implementation it was copied from.
///
/// ## Pitfall
///
/// Duplicating a lookup predicate instead of calling the shared helper means
/// a regression fixed in one copy silently persists in the other.
// test_kind: bug_reproducer(BUG-490)
#[ test ]
fn test_count_entries_mid_string_substring_must_not_match()
{
  let storage = TempDir::new().unwrap();
  let session_uuid = "11112222-3333-4444-5555-666677778888";
  let mid_substring = "5555-6666";

  common::write_test_session( storage.path(), "contains-regression-count-proj", session_uuid, 3 );

  let output = common::clg_cmd()
    .args( [
      ".storage.count",
      "target::entries",
      "project::contains-regression-count-proj",
      &format!( "session::{mid_substring}" ),
    ] )
    .env( "CLAUDE_STORAGE_ROOT", storage.path() )
    .output()
    .expect( "failed to execute .storage.count" );

  let stdout = String::from_utf8_lossy( &output.stdout );
  let stderr = String::from_utf8_lossy( &output.stderr );

  assert!(
    !output.status.success(),
    "A non-prefix substring must not resolve to a session. stdout: {stdout}, stderr: {stderr}"
  );

  assert!(
    stdout.contains( "Session not found" ) || stderr.contains( "Session not found" ),
    "Expected 'Session not found' for a non-prefix substring. stdout: {stdout}, stderr: {stderr}"
  );
}

/// One assistant record whose only text is `TEXT OF [<session_id>]`, so the
/// session a command resolved to can be read back from its output.
fn marked_session_line( session_id : &str ) -> String
{
  format!
  (
    concat!
    (
      r#"{{"type":"assistant","uuid":"a-{id}","parentUuid":null,"timestamp":"2025-01-01T00:01:00Z","#,
      r#""cwd":"/tmp","sessionId":"{id}","version":"2.0.0","userType":"external","isSidechain":false,"#,
      r#""requestId":"r-{id}","message":{{"role":"assistant","model":"m","id":"msg-{id}","#,
      r#""content":[{{"type":"text","text":"TEXT OF [{id}]"}}],"stop_reason":"end_turn","stop_sequence":null,"#,
      r#""usage":{{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}"#,
    ),
    id = session_id,
  )
}

/// Five sessions for one project: `-work`, written first, then four IDs it prefixes.
///
/// Returns `( storage root, project directory )`; run `clg` from the project directory.
fn prefix_family() -> ( TempDir, TempDir )
{
  let root = TempDir::new().unwrap();
  let cwd = TempDir::new().unwrap();
  for id in [ "-work", "-work2", "-workshop", "-work_notes", "-workday" ]
  {
    common::write_raw_session( root.path(), cwd.path(), id, &[ marked_session_line( id ) ] );
  }
  ( root, cwd )
}

/// Run `clg <args>` from `cwd` against the storage at `root`.
fn clg_from( root : &TempDir, cwd : &TempDir, args : &[ &str ] ) -> std::process::Output
{
  common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .args( args )
    .output()
    .expect( "clg must run" )
}

/// BUG-654 reproducer: an exact session ID or topic resolves to that session,
/// never to a longer ID it happens to prefix.
///
/// ## Root Cause
///
/// `find_session_mut` returned the first session whose ID equals *or starts
/// with* the query, in the order `Project::all_sessions()` lists them — raw
/// `read_dir` order, which no code sorts. Asked for `-work`, it returned
/// whichever of `-work`, `-workday`, `-workshop`, … the directory listed
/// first; `.session.tail topic::work` went through the same lookup.
///
/// ## Why Not Caught
///
/// Every lookup test had one session per prefix, so "first match" and "the
/// match" coincided. Directory order is not something a fixture controls, and
/// on the filesystem a test happens to run on, `-work` may well come first.
///
/// ## Fix Applied
///
/// `find_session_mut` now takes an exact ID over any prefix match, resolves a
/// prefix only when exactly one session starts with it, and reports an
/// ambiguous prefix with its candidates. `topic::` names `-{topic}` exactly.
///
/// ## Prevention
///
/// A lookup that accepts a prefix ranks an exact match first and treats more
/// than one prefix match as an error, never as "the first one the listing
/// returned".
///
/// ## Pitfall
///
/// Directory listings are unordered; a "first match" over one is a choice the
/// filesystem makes. `-work` is written first here, so a filesystem that lists
/// newest entries first puts every longer ID ahead of it.
// test_kind: bug_reproducer(BUG-654)
#[ test ]
fn bug_654_exact_session_id_wins_over_ids_it_prefixes()
{
  let ( root, cwd ) = prefix_family();

  for args in [ [ ".session.tail", "topic::work" ], [ ".session.show", "session_id::-work" ] ]
  {
    let out = clg_from( &root, &cwd, &args );
    let stdout = common::stdout( &out );
    common::assert_exit( &out, 0 );
    assert!(
      stdout.contains( "TEXT OF [-work]" ),
      "BUG-654: `{}` must show session -work itself:\n{stdout}", args.join( " " )
    );
  }
}

/// A unique prefix still resolves; an ambiguous one is rejected with its candidates.
///
/// ## Purpose
///
/// The other half of BUG-654's lookup rules: prefix matching stays for IDs
/// nothing else shares a prefix with, and a prefix several sessions share is
/// an error rather than a guess. `topic::` is an exact name, never a prefix.
///
/// ## Coverage
///
/// `session_id::-works` shows `-workshop`; `session_id::-wor` exits 1 naming
/// all five candidates; `topic::wor` exits 1 as "not found", though five
/// sessions start with `-wor`.
///
/// ## Validation Strategy
///
/// The same five-session family as the reproducer.
///
/// ## Related Requirements
///
/// `docs/cli/param/14_session_id.md` — prefix matching; `docs/cli/param/17_topic.md` — exact naming
#[ test ]
fn test_unique_prefix_resolves_and_ambiguous_prefix_is_rejected()
{
  let ( root, cwd ) = prefix_family();

  let unique = clg_from( &root, &cwd, &[ ".session.show", "session_id::-works" ] );
  common::assert_exit( &unique, 0 );
  assert!( common::stdout( &unique ).contains( "TEXT OF [-workshop]" ), "a unique prefix must resolve" );

  let ambiguous = clg_from( &root, &cwd, &[ ".session.show", "session_id::-wor" ] );
  let stderr = common::stderr( &ambiguous );
  common::assert_exit( &ambiguous, 1 );
  assert!(
    stderr.contains( "session_id '-wor' matches 5 sessions: -work, -work2, -work_notes, -workday, -workshop" ),
    "an ambiguous prefix must be rejected with its candidates, got:\n{stderr}"
  );

  let topic = clg_from( &root, &cwd, &[ ".session.tail", "topic::wor" ] );
  common::assert_exit( &topic, 1 );
  assert!(
    common::stderr( &topic ).contains( "Session not found for topic: wor" ),
    "topic:: must name a session exactly, got:\n{}", common::stderr( &topic )
  );
}
