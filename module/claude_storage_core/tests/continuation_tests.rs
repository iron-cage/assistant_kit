//! Integration tests for continuation detection.
//!
//! These tests verify that `check_continuation` and `to_storage_path_for`
//! correctly detect conversation history in `~/.claude/projects/`.
//!
//! # Test Strategy
//!
//! Tests create real storage directories under a temporary home directory using
//! the canonical `encode_path` encoding, write fixture files, run detection,
//! and verify the result. `HOME` is overridden per-test via `set_var`.
//! Under nextest each test runs in its own process so no lock is needed, but
//! under `cargo test` threads share a process — all tests that mutate `HOME`
//! acquire `ENV_LOCK` to prevent the env-var race.
//!
//! # Encoding Note
//!
//! Storage paths use v1 lossy encoding via `encode_path()`. Only `/` and `_`
//! are replaced with `-`. Characters like `.@#%&` pass through unchanged.
//! This matches Claude Code's actual storage behavior.

use std::path::{ Path, PathBuf };
use tempfile::TempDir;
use claude_storage_core::{ encode_path, continuation, SessionId };

/// Serializes tests that mutate `HOME` (or `CLAUDE_HOME`) so they run safely
/// under `cargo test` thread-parallelism as well as nextest process-isolation.
static ENV_LOCK : std::sync::Mutex< () > = std::sync::Mutex::new( () );

/// Fix(BUG-632): a minimal real-turn `.jsonl` line — `most_recent_session_in_dir()`
/// now requires at least one `"type":"user"`/`"type":"assistant"` line to qualify a
/// candidate, so any test asserting `Some(...)` needs genuine turn content instead of
/// the bare `b"{}"` placeholder every pre-fix test in this file used.
const ONE_TURN_FIXTURE : &str = r#"{"type":"user","message":{"role":"user","content":"hi"}}"#;

// ============================================================================
// to_storage_path_for
// ============================================================================

#[ test ]
fn to_storage_path_for_constructs_home_relative_path()
{
  let session_dir = Path::new( "/home/user/project" );
  let storage = continuation::to_storage_path_for( session_dir );

  let Some( path ) = storage else
  {
    panic!( "to_storage_path_for returned None (HOME not set?)" );
  };

  let path_str = path.display().to_string();
  assert!( path_str.contains( ".claude/projects/" ), "path must be under .claude/projects/: {path_str}" );
  assert!( path_str.ends_with( "-home-user-project" ), "must end with encoded path: {path_str}" );
}

#[ test ]
fn to_storage_path_for_returns_none_for_empty_path()
{
  // encode_path fails for empty paths, so to_storage_path_for returns None
  let session_dir = Path::new( "/" );
  let result = continuation::to_storage_path_for( session_dir );

  // Either None (encode fails) or a path — just verify no panic
  // encode_path("/") returns Err, so this should be None
  assert!( result.is_none(), "empty/root path should return None" );
}

// ============================================================================
// check_continuation — basic cases
// ============================================================================

#[ test ]
fn check_continuation_returns_false_for_nonexistent_directory()
{
  let temp_dir = TempDir::new().unwrap();
  let session_dir = temp_dir.path().join( "nonexistent" );

  assert!( !continuation::check_continuation( &session_dir ) );
}

#[ test ]
fn check_continuation_returns_false_without_conversation_files()
{
  let _guard   = ENV_LOCK.lock().unwrap();
  let temp_dir = TempDir::new().unwrap();
  let home_dir = TempDir::new().unwrap();
  std::env::set_var( "HOME", home_dir.path() );
  let session_dir = temp_dir.path().join( "test-session" );
  std::fs::create_dir_all( &session_dir ).unwrap();

  let claude_storage = make_claude_storage( &session_dir, home_dir.path() );
  std::fs::create_dir_all( &claude_storage ).unwrap();

  // No conversation files — should return false
  assert!( !continuation::check_continuation( &session_dir ) );
}

#[ test ]
fn check_continuation_returns_true_with_jsonl_conversation_file()
{
  let _guard   = ENV_LOCK.lock().unwrap();
  let temp_dir = TempDir::new().unwrap();
  let home_dir = TempDir::new().unwrap();
  std::env::set_var( "HOME", home_dir.path() );
  let session_dir = temp_dir.path().join( "test-session" );
  std::fs::create_dir_all( &session_dir ).unwrap();

  let claude_storage = make_claude_storage( &session_dir, home_dir.path() );
  std::fs::create_dir_all( &claude_storage ).unwrap();
  std::fs::write(
    claude_storage.join( "feed0006-0000-4000-8000-000000000006.jsonl" ),
    r#"{"message":"test"}"#,
  ).unwrap();

  assert!( continuation::check_continuation( &session_dir ) );
}

// ============================================================================
// check_continuation — excluded file types
// ============================================================================

#[ test ]
fn check_continuation_skips_agent_definition_files()
{
  let _guard   = ENV_LOCK.lock().unwrap();
  let temp_dir = TempDir::new().unwrap();
  let home_dir = TempDir::new().unwrap();
  std::env::set_var( "HOME", home_dir.path() );
  let session_dir = temp_dir.path().join( "test-session-agent" );
  std::fs::create_dir_all( &session_dir ).unwrap();

  let claude_storage = make_claude_storage( &session_dir, home_dir.path() );
  std::fs::create_dir_all( &claude_storage ).unwrap();
  std::fs::write(
    claude_storage.join( "agent-custom.jsonl" ),
    r#"{"agent":"definition"}"#,
  ).unwrap();

  // Agent definition files don't count as conversations
  assert!( !continuation::check_continuation( &session_dir ) );
}

#[ test ]
fn check_continuation_skips_empty_files()
{
  let _guard   = ENV_LOCK.lock().unwrap();
  let temp_dir = TempDir::new().unwrap();
  let home_dir = TempDir::new().unwrap();
  std::env::set_var( "HOME", home_dir.path() );
  let session_dir = temp_dir.path().join( "test-session-empty" );
  std::fs::create_dir_all( &session_dir ).unwrap();

  let claude_storage = make_claude_storage( &session_dir, home_dir.path() );
  std::fs::create_dir_all( &claude_storage ).unwrap();
  std::fs::write(
    claude_storage.join( "empty.jsonl" ),
    "",  // 0-byte file (crash artifact)
  ).unwrap();

  // Empty files don't count as valid conversations
  assert!( !continuation::check_continuation( &session_dir ) );
}

// ============================================================================
// check_continuation — conversation file variants
// ============================================================================

#[ test ]
fn check_continuation_detects_conversation_json()
{
  let _guard   = ENV_LOCK.lock().unwrap();
  let temp_dir = TempDir::new().unwrap();
  let home_dir = TempDir::new().unwrap();
  std::env::set_var( "HOME", home_dir.path() );
  let session_dir = temp_dir.path().join( "test-session-conv-json" );
  std::fs::create_dir_all( &session_dir ).unwrap();

  let claude_storage = make_claude_storage( &session_dir, home_dir.path() );
  std::fs::create_dir_all( &claude_storage ).unwrap();
  std::fs::write(
    claude_storage.join( "conversation.json" ),
    r#"{"test":true}"#,
  ).unwrap();

  assert!( continuation::check_continuation( &session_dir ), "conversation.json should be detected" );
}

#[ test ]
fn check_continuation_detects_claude_dotfile()
{
  let _guard   = ENV_LOCK.lock().unwrap();
  let temp_dir = TempDir::new().unwrap();
  let home_dir = TempDir::new().unwrap();
  std::env::set_var( "HOME", home_dir.path() );
  let session_dir = temp_dir.path().join( "test-session-claude-dotfile" );
  std::fs::create_dir_all( &session_dir ).unwrap();

  let claude_storage = make_claude_storage( &session_dir, home_dir.path() );
  std::fs::create_dir_all( &claude_storage ).unwrap();
  std::fs::write(
    claude_storage.join( ".claude_history" ),
    "test content",
  ).unwrap();

  assert!( continuation::check_continuation( &session_dir ), ".claude* file should be detected" );
}

// ============================================================================
// most_recent_session_in_dir
// ============================================================================

#[ test ]
fn most_recent_session_in_dir_empty_dir_returns_none()
{
  let storage = TempDir::new().unwrap();
  let result  = continuation::most_recent_session_in_dir( storage.path() );
  assert!( result.is_none(), "empty dir must return None" );
}

#[ test ]
fn most_recent_session_in_dir_single_file_returns_its_uuid()
{
  let storage = TempDir::new().unwrap();
  // Fix(BUG-632): a real-turn fixture, not bare `b"{}"` — see this file's own
  // `## Why Not Caught` note on `bug_reproducer_632_zero_turn_file_excluded` for why
  // the placeholder content this test used before would now (correctly) yield None.
  std::fs::write( storage.path().join( "uuid-a.jsonl" ), ONE_TURN_FIXTURE ).unwrap();
  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert_eq!( result, Some( SessionId::new( "uuid-a" ) ) );
}

#[ test ]
fn most_recent_session_in_dir_returns_most_recent_of_two()
{
  let storage = TempDir::new().unwrap();
  // Write file A first, then sleep 10ms, then write file B — B is newer.
  // Fix(BUG-632): both need real-turn content now — see note above.
  std::fs::write( storage.path().join( "uuid-a.jsonl" ), ONE_TURN_FIXTURE ).unwrap();
  std::thread::sleep( core::time::Duration::from_millis( 10 ) );
  std::fs::write( storage.path().join( "uuid-b.jsonl" ), ONE_TURN_FIXTURE ).unwrap();

  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert_eq!( result, Some( SessionId::new( "uuid-b" ) ), "must return the more recently written file" );
}

#[ test ]
fn most_recent_session_in_dir_skips_agent_files()
{
  let storage = TempDir::new().unwrap();
  std::fs::write( storage.path().join( "agent-abc.jsonl" ), b"{}" ).unwrap();
  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert!( result.is_none(), "agent-* files must be excluded" );
}

#[ test ]
fn most_recent_session_in_dir_skips_empty_files()
{
  let storage = TempDir::new().unwrap();
  std::fs::write( storage.path().join( "zero.jsonl" ), b"" ).unwrap(); // 0-byte
  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert!( result.is_none(), "0-byte files must be excluded" );
}

#[ test ]
fn most_recent_session_in_dir_skips_non_jsonl()
{
  let storage = TempDir::new().unwrap();
  std::fs::write( storage.path().join( "conversation.json" ), b"{}" ).unwrap();
  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert!( result.is_none(), "non-.jsonl files must be excluded" );
}

#[ test ]
fn most_recent_session_id_encodes_cwd_and_finds_file()
{
  let _guard   = ENV_LOCK.lock().unwrap();
  let home_dir = TempDir::new().unwrap();
  std::env::set_var( "HOME", home_dir.path() );
  let session_dir = TempDir::new().unwrap();
  let claude_storage = make_claude_storage( session_dir.path(), home_dir.path() );
  std::fs::create_dir_all( &claude_storage ).unwrap();
  // Fix(BUG-632): real-turn fixture, not bare `b"{}"` — see ONE_TURN_FIXTURE's own doc.
  std::fs::write( claude_storage.join( "test-uuid.jsonl" ), ONE_TURN_FIXTURE ).unwrap();

  let result = continuation::most_recent_session_id( session_dir.path() );
  assert_eq!( result, Some( SessionId::new( "test-uuid" ) ) );
}

// ============================================================================
// most_recent_session_in_dir — content qualification (BUG-632)
// ============================================================================

// A `.jsonl` file that passes every structural check (right extension, not
// `agent-`-prefixed, non-empty) can still be one a `-p` run left behind after
// recording zero model turns — e.g. only a `"type":"system"` init line, no
// `"type":"user"`/`"type":"assistant"` turn ever written. Before this fix,
// `most_recent_session_in_dir()` selected such a file anyway (mtime was the only
// criterion), `clr` injected `-c` for it, and claude's own real `--resume` logic
// rejected it with "No conversation found to continue"
// (contract/claude_code/docs/version/088_v2_1_187.md:19) — in `run_interactive()`
// and `claude_daemon_core::serve()`'s PTY-based resume, neither of which capture
// subprocess output, that raw rejection reached the user with zero recovery (BUG-428's
// own reactive fallback only exists in `run_print_mode()`, which does capture output).
// This test asserts the FIXED end state: a zero-turn-only file is never selected.
// test_kind: bug_reproducer(BUG-632)
//
// ## Root Cause
// `most_recent_session_in_dir()` (`continuation.rs:109-147`, pre-fix) qualified a
// candidate using only extension/prefix/size and picked by mtime alone — no line of
// the file's actual content was ever read.
//
// ## Why Not Caught
// Every pre-existing test in this file wrote the identical placeholder content
// `b"{}"` regardless of which structural dimension it exercised (BUG-428's own `## Why
// Not Caught` already flagged this); no test ever varied file content, so a suite
// otherwise complete against the function's documented structural rules could not
// surface a gap that depends on content none of them varied.
//
// ## Fix Applied
// Added `has_model_turn()` (`continuation.rs`): an early-exiting scan for a
// `"type":"user"`/`"type":"assistant"` line, reusing the JSON-escaping safety
// invariant already proven by `claude_storage_core::session::Session::count_entries()`.
// `most_recent_session_in_dir()` now collects all structurally-qualifying candidates,
// sorts them by mtime descending, and returns the first that also passes
// `has_model_turn()` — never the raw max-mtime winner regardless of content.
//
// ## Prevention
// Same generalized lesson as BUG-428's own: a local qualification predicate standing
// in for an external system's real acceptance criterion must be verified against that
// system's own documented behavior, not assumed equivalent just because both operate
// on the same class of artifact.
//
// ## Pitfall
// This only catches the one documented zero-model-turn signature — any other,
// currently-unknown content-level rejection reason claude's real engine applies would
// still need BUG-428's reactive `run_print_mode()` fallback as a second line of
// defense (print mode only; still no coverage for interactive/daemon resume).
#[ test ]
fn bug_reproducer_632_zero_turn_file_excluded()
{
  let storage = TempDir::new().unwrap();
  // Structurally qualifies (right ext, not agent-prefixed, non-empty) but records
  // zero model turns — exactly BUG-428's own MRE fixture shape.
  std::fs::write(
    storage.path().join( "00000000-0000-0000-0000-000000000001.jsonl" ),
    r#"{"type":"system","subtype":"init"}"#,
  ).unwrap();

  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert!(
    result.is_none(),
    "a .jsonl file with zero recorded model turns must never qualify as a resume \
     candidate, regardless of mtime — unfixed, this returned Some(...) and caused \
     clr to inject -c for a file claude's own --resume logic would reject",
  );
}

// Companion to `bug_reproducer_632_zero_turn_file_excluded`: confirms the fix skips
// (not just rejects outright) a non-qualifying newest file, falling through to an
// older file that DOES have a real turn — matching `session_exists()`'s actual need
// ("is there ANY real session to resume", not just "is the newest file acceptable").
// test_kind: bug_reproducer(BUG-632)
//
// ## Root Cause
// Same as `bug_reproducer_632_zero_turn_file_excluded` — see that test's own section.
//
// ## Why Not Caught
// Same as `bug_reproducer_632_zero_turn_file_excluded` — see that test's own section.
//
// ## Fix Applied
// `most_recent_session_in_dir()`'s candidate list is sorted by mtime descending and
// walked with `Iterator::find()`, so a non-qualifying newest candidate is skipped —
// not treated as a terminal `None` — and the scan continues to the next-most-recent.
//
// ## Prevention
// Same as `bug_reproducer_632_zero_turn_file_excluded` — see that test's own section.
//
// ## Pitfall
// A naive fix that only special-cased "is the single newest file content-valid" would
// have passed `bug_reproducer_632_zero_turn_file_excluded` alone while still returning
// `None` here instead of falling back — this test exists specifically to catch that
// narrower, incomplete fix shape.
#[ test ]
fn bug_reproducer_632_falls_back_to_older_qualifying_file()
{
  let storage = TempDir::new().unwrap();
  std::fs::write( storage.path().join( "uuid-real.jsonl" ), ONE_TURN_FIXTURE ).unwrap();
  std::thread::sleep( core::time::Duration::from_millis( 10 ) );
  // Newer, but zero real turns — must not shadow the older, genuinely resumable file.
  std::fs::write(
    storage.path().join( "uuid-dead.jsonl" ),
    r#"{"type":"system","subtype":"init"}"#,
  ).unwrap();

  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert_eq!(
    result,
    Some( SessionId::new( "uuid-real" ) ),
    "a newer zero-turn file must be skipped in favor of an older file with a real turn",
  );
}

#[ test ]
fn most_recent_session_in_dir_accepts_assistant_only_turn()
{
  let storage = TempDir::new().unwrap();
  std::fs::write(
    storage.path().join( "uuid-asst.jsonl" ),
    r#"{"type":"assistant","message":{"role":"assistant","content":"hi"}}"#,
  ).unwrap();

  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert_eq!(
    result,
    Some( SessionId::new( "uuid-asst" ) ),
    "an assistant-only turn must qualify just as a user-only turn does",
  );
}

#[ test ]
fn most_recent_session_in_dir_accepts_spaced_type_colon()
{
  let storage = TempDir::new().unwrap();
  // Spaced `"type": "user"` form — matches count_entries()'s own 4-armed tolerance.
  std::fs::write(
    storage.path().join( "uuid-spaced.jsonl" ),
    r#"{"type": "user", "message": {"role": "user", "content": "hi"}}"#,
  ).unwrap();

  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert_eq!( result, Some( SessionId::new( "uuid-spaced" ) ) );
}

// A directory named like a session file satisfies every structural check that existed
// before BUG-632 (matching extension, no `agent-` prefix, non-zero reported length on
// common filesystems) — only the content check added by BUG-632 ever actually opens and
// reads the candidate, so this specific hazard could not have been reached, let alone
// caught, before that change existed.
// test_kind: bug_reproducer(BUG-632)
//
// ## Root Cause
// `most_recent_session_in_dir()`'s structural filter (`continuation.rs`) checked
// extension, `agent-` prefix, and non-zero size, but never `metadata().is_file()` — a
// directory can pass all three. `has_model_turn()` then calls `std::fs::File::open()` on
// the candidate, which succeeds on a directory fd on Linux; every subsequent `read()`
// fails with the same error, and `BufReader::lines()` does not fuse after an `Err` — it
// retries `read_line()` on every `next()` call — so an unguarded directory candidate
// would never return from the scanning loop.
//
// ## Why Not Caught
// Before BUG-632, nothing in this function ever opened a candidate file at all — the
// three pre-existing checks are pure `DirEntry`/`Metadata` inspection, so a directory
// slipping past them had no observable consequence. The hazard only exists because
// BUG-632 added the first code path in this function that reads a candidate's content.
//
// ## Fix Applied
// Added `if !meta.is_file() { continue; }` to the structural filter, right alongside the
// existing non-zero-size check it conceptually belongs with.
//
// ## Prevention
// Adding a new "read this candidate's content" step to an existing "list structurally
// plausible candidates" scan must re-examine every prior structural check for whether it
// was ever actually sufficient to guarantee the new step is safe to run — a check that was
// merely adequate for its OWN original purpose (picking a display name, say) can be
// silently inadequate for a new purpose (opening the entry as a file) layered on top.
//
// ## Pitfall
// This test's own timeout is the proof: if the fix regresses, this test does not fail
// loudly — it hangs the whole test binary, which nextest's own test-level timeout then
// kills. A hang here reads as an infrastructure flake, not a pointed assertion failure,
// unless a future investigator already suspects this exact function.
#[ test ]
fn bug_reproducer_632_directory_candidate_skipped_not_hung()
{
  let storage = TempDir::new().unwrap();
  // Structurally qualifies except for being a directory: right extension, no `agent-`
  // prefix, and a non-empty directory reports a non-zero `len()` on common filesystems.
  let dir_candidate = storage.path().join( "uuid-is-a-dir.jsonl" );
  std::fs::create_dir( &dir_candidate ).unwrap();
  std::fs::write( dir_candidate.join( "placeholder" ), b"x" ).unwrap();
  // A genuine, older, real-turn file must still be found — the directory must be
  // skipped, not merely cause a `None` by accident of being the only candidate.
  std::fs::write( storage.path().join( "uuid-real.jsonl" ), ONE_TURN_FIXTURE ).unwrap();

  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert_eq!(
    result,
    Some( SessionId::new( "uuid-real" ) ),
    "a directory candidate must be skipped (not hung on, not mistaken for a file)",
  );
}

// `has_model_turn()`'s `meta.is_file()` re-check (added for BUG-644, see that
// function's own Fix(BUG-644) comment) only matters in the window where a candidate
// was a genuine regular file when `most_recent_session_in_dir()` collected it, then
// stopped being one before `has_model_turn()`'s own later `File::open()` runs — a
// real TOCTOU race, not reachable by presenting a bad file type up front (that is
// caught earlier, at collection time, by the pre-existing BUG-632 guard instead).
//
// Widens that race into a reliably-hittable window rather than gambling on exact
// timing: a large, newest-mtime "decoy" candidate with no qualifying line forces
// `has_model_turn()` to scan millions of non-matching lines before returning `false`
// and moving to the next candidate — during which a background thread has ample time
// to swap the *next* (target) candidate for a FIFO. Collection for the target has
// already happened (it was a genuine regular file at that point); only its later
// open is raced, which is exactly the window the fix closes.
// test_kind: bug_reproducer(BUG-644)
//
// ## Root Cause
// See `has_model_turn()`'s own Fix(BUG-644) doc comment in `continuation.rs`.
//
// ## Why Not Caught
// BUG-632's own directory test only proves the collection-time guard works when the
// bad type is already in place before the scan starts. Nothing exercised the case
// where the type changes mid-scan, because doing so requires genuine concurrency,
// not a static fixture. An earlier version of this test tried a tight toggle-loop
// race instead of a widened window and was empirically confirmed (by temporarily
// reverting the fix) to pass in ~30ms even without the fix — a near-zero per-call
// race window means blind toggling essentially never lands in it.
//
// ## Fix Applied
// `has_model_turn()` now opens with `O_NONBLOCK` (so a FIFO with no writer returns
// immediately instead of blocking inside `open(2)`) and re-checks `is_file()` on the
// *opened* file's own metadata before reading — a check on an open fd cannot be
// raced the way a bare path can.
//
// ## Prevention
// Whenever a content-qualification step is added downstream of an existing
// structural filter, ask whether the filter's own check and the content step's own
// access happen in the same instant or are separated by any other work (sorting,
// iterating prior candidates) — if separated, the structural filter alone cannot be
// trusted and the content step must re-verify for itself. When testing a TOCTOU race
// under a single-call, no-yield-point production function, widen the window with a
// deliberately slow decoy step rather than hoping a blind toggle loop gets lucky.
//
// ## Pitfall
// Like `bug_reproducer_632_directory_candidate_skipped_not_hung` above, this test's
// real backstop against a regression is nextest's own per-test timeout: an
// `O_NONBLOCK`-less regression here reads as an infrastructure hang, not a pointed
// assertion failure, to anyone who hasn't already read this comment. `#[cfg(unix)]`
// because it shells out to `mkfifo` (no portable equivalent) specifically to exercise
// the unix-only `O_NONBLOCK` guard — matching `has_model_turn`'s own unix-only half.
#[ cfg( unix ) ]
#[ test ]
fn bug_reproducer_644_candidate_swapped_for_fifo_mid_scan_not_hung()
{
  let storage = TempDir::new().unwrap();

  std::fs::write( storage.path().join( "uuid-fallback.jsonl" ), ONE_TURN_FIXTURE ).unwrap();
  std::thread::sleep( core::time::Duration::from_millis( 10 ) );

  let target_path = storage.path().join( "uuid-target.jsonl" );
  std::fs::write( &target_path, ONE_TURN_FIXTURE ).unwrap();
  std::thread::sleep( core::time::Duration::from_millis( 10 ) );

  // Newest candidate: no qualifying line anywhere, large enough that scanning it
  // line-by-line takes a reliably-measurable amount of wall-clock time.
  let mut decoy = String::with_capacity( 3_000_000 * 38 );
  for _ in 0 .. 3_000_000
  {
    decoy.push_str( r#"{"type":"system","subtype":"noise"}"# );
    decoy.push( '\n' );
  }
  std::fs::write( storage.path().join( "uuid-decoy.jsonl" ), decoy ).unwrap();

  let target_for_thread = target_path.clone();
  let swapper = std::thread::spawn( move ||
  {
    // Collection (a cheap stat-only pass over all 3 candidates) is long done by the
    // time the decoy scan itself could plausibly finish; this only needs to land
    // sometime during that scan, not at a precise instant.
    std::thread::sleep( core::time::Duration::from_millis( 50 ) );
    let _ = std::fs::remove_file( &target_for_thread );
    let _ = std::process::Command::new( "mkfifo" ).arg( &target_for_thread ).status();
  } );

  let result = continuation::most_recent_session_in_dir( storage.path() );

  swapper.join().unwrap();
  let _ = std::fs::remove_file( &target_path );

  assert_eq!(
    result,
    Some( SessionId::new( "uuid-fallback" ) ),
    "a candidate swapped for a FIFO mid-scan must be skipped without hanging, falling \
     back to the next genuinely qualifying candidate — got {result:?}",
  );
}

// ============================================================================
// most_recent_session_in_dir — candidate sort (BUG-640)
// ============================================================================

// `most_recent_session_in_dir()` sorted its candidates with a `sort_by` closure that only
// reverses one `Copy` key. Clippy's `unnecessary_sort_by` flags that shape and the level-3
// gate's `-D warnings` makes it a hard failure, yet every nextest run stayed green, because
// no test read the source. This test reads it and asserts the FIXED end state: no
// `sort_by`/`sort_unstable_by` closure in `src/continuation.rs` compares just one key.
// test_kind: bug_reproducer(BUG-640)
//
// ## Root Cause
// BUG-632's fix sorted candidates with `sort_by( | a, b | b.0.cmp( &a.0 ) )`
// (`continuation.rs:182` at f3957d07). A comparator that only reverses one `Copy` key is
// what clippy wants written as `sort_by_key` with `Reverse`, and `-D warnings` turns the
// lint into an error.
//
// ## Why Not Caught
// Missing test type: a source-level check. BUG-632 was verified with a filtered nextest run,
// no nextest test read `continuation.rs`, and only the Clippy stage of `verb/test` /
// `verb/lint` could see the shape; neither ran before that fix landed.
//
// ## Fix Applied
// `candidates.sort_by_key( | a | core::cmp::Reverse( a.0 ) )`: the same stable, descending
// order, written the way the lint asks (`core::`, since the crate also warns on
// `clippy::std_instead_of_core`).
//
// ## Prevention
// This test puts the lint's shape under nextest, so `verb/test_only` catches a regression
// before the level-3 gate does. Its self-check proves the scan still flags the pre-fix line.
//
// ## Pitfall
// A green test run says nothing about the gate: clippy runs only at level 3, so a comparator
// that compiles and sorts correctly can still fail the lint stage.
#[ test ]
fn bug_reproducer_640_no_single_key_sort_by_comparator()
{
  // Self-check: an empty result proves nothing unless the scan flags the exact pre-fix line.
  let pre_fix = "  candidates.sort_by( | a, b | b.0.cmp( &a.0 ) );";
  assert_eq!(
    single_key_sort_by_closures( pre_fix ).len(),
    1,
    "the scan must flag BUG-640's pre-fix comparator",
  );

  let source_path = concat!( env!( "CARGO_MANIFEST_DIR" ), "/src/continuation.rs" );
  let source = std::fs::read_to_string( source_path )
    .expect( "src/continuation.rs must be readable" );
  let offenders = single_key_sort_by_closures( &source );
  assert!(
    offenders.is_empty(),
    "src/continuation.rs sorts with a closure that compares only one key ({offenders:?}); \
     clippy::unnecessary_sort_by fails the -D warnings gate, so use sort_by_key \
     (with core::cmp::Reverse for descending)",
  );
}

// Pins the tie order the `Fix(BUG-640)` comment relies on: `sort_by_key` is stable, so within
// an exact mtime tie the candidate `read_dir()` lists first still wins, as it did under
// BUG-632's `sort_by` and the strict-`>` single pass before it. An older file keeps the tie
// from being the whole list.
#[ test ]
fn most_recent_session_in_dir_exact_mtime_tie_keeps_read_dir_order()
{
  let storage = TempDir::new().unwrap();
  let tied = std::time::SystemTime::UNIX_EPOCH + core::time::Duration::from_secs( 1_700_000_000 );
  let older = tied - core::time::Duration::from_secs( 60 );
  let files = [ ( "uuid-a", tied ), ( "uuid-old", older ), ( "uuid-b", tied ), ( "uuid-c", tied ) ];
  for ( stem, mtime ) in files
  {
    let path = storage.path().join( format!( "{stem}.jsonl" ) );
    std::fs::write( &path, ONE_TURN_FIXTURE ).unwrap();
    std::fs::File::options().write( true ).open( &path ).unwrap().set_modified( mtime ).unwrap();
  }

  // The expected winner is whichever tied file the directory itself lists first.
  let first_tied = std::fs::read_dir( storage.path() )
    .unwrap()
    .map( | entry | entry.unwrap().path() )
    .filter_map( | path | path.file_stem().and_then( | s | s.to_str() ).map( str::to_owned ) )
    .find( | stem | stem != "uuid-old" )
    .unwrap();

  let result = continuation::most_recent_session_in_dir( storage.path() );
  assert_eq!(
    result,
    Some( SessionId::new( first_tied.as_str() ) ),
    "on an exact mtime tie the candidate read_dir() lists first ({first_tied}) must win",
  );
}

// ============================================================================
// session_entrypoint
// ============================================================================

/// The head of a transcript `claude -p` started, in the shape claude v2.1.283 writes it:
/// two queue lines that record no entrypoint, then the first user turn, which records
/// `sdk-cli` after its message.
const PRINT_BORN_HEAD : &str = concat!(
  r#"{"type":"queue-operation","operation":"enqueue","timestamp":"2027-01-02T20:00:00.000Z","sessionId":"s1","content":"hi"}"#, "\n",
  r#"{"type":"queue-operation","operation":"dequeue","timestamp":"2027-01-02T20:00:00.001Z","sessionId":"s1"}"#, "\n",
  r#"{"parentUuid":null,"isSidechain":false,"type":"user","message":{"role":"user","content":"hi"},"uuid":"u1","userType":"external","entrypoint":"sdk-cli","cwd":"/w","sessionId":"s1"}"#, "\n",
);

/// A later turn of the same session, taken interactively (`claude --resume <id>`).
const INTERACTIVE_TURN : &str = r#"{"parentUuid":"u1","isSidechain":false,"type":"user","message":{"role":"user","content":"more"},"uuid":"u2","userType":"external","entrypoint":"cli","cwd":"/w","sessionId":"s1"}"#;

/// Writes `content` to `name` in a fresh directory, returning the directory guard and path.
fn transcript( name : &str, content : &str ) -> ( TempDir, PathBuf )
{
  let dir = TempDir::new().unwrap();
  let path = dir.path().join( name );
  std::fs::write( &path, content ).unwrap();
  ( dir, path )
}

#[ test ]
fn session_entrypoint_of_a_print_started_session_is_sdk_cli()
{
  let ( _dir, path ) = transcript( "s1.jsonl", PRINT_BORN_HEAD );
  assert_eq!( continuation::session_entrypoint( &path ).as_deref(), Some( "sdk-cli" ) );
}

// Claude's interactive `-c` reads the first entrypoint, so a `-p`-born session keeps
// `sdk-cli` however it is continued later.
#[ test ]
fn session_entrypoint_is_the_first_one_recorded()
{
  let ( _dir, path ) = transcript( "s1.jsonl", &format!( "{PRINT_BORN_HEAD}{INTERACTIVE_TURN}\n" ) );
  assert_eq!( continuation::session_entrypoint( &path ).as_deref(), Some( "sdk-cli" ) );
}

#[ test ]
fn session_entrypoint_of_an_interactive_start_is_cli()
{
  let ( _dir, path ) = transcript( "s1.jsonl", INTERACTIVE_TURN );
  assert_eq!( continuation::session_entrypoint( &path ).as_deref(), Some( "cli" ) );
}

#[ test ]
fn session_entrypoint_accepts_spaced_colon()
{
  let ( _dir, path ) = transcript( "s1.jsonl", r#"{"type": "user", "entrypoint": "cli"}"# );
  assert_eq!( continuation::session_entrypoint( &path ).as_deref(), Some( "cli" ) );
}

// Text quoting a field inside a message is escaped in the raw line, so it never reads as one.
#[ test ]
fn session_entrypoint_ignores_the_field_quoted_in_message_text()
{
  let line = r#"{"type":"user","message":{"role":"user","content":"set \"entrypoint\":\"sdk-cli\" here"},"entrypoint":"cli"}"#;
  let ( _dir, path ) = transcript( "s1.jsonl", line );
  assert_eq!( continuation::session_entrypoint( &path ).as_deref(), Some( "cli" ) );
}

#[ test ]
fn session_entrypoint_is_none_when_none_is_recorded()
{
  let ( _dir, path ) = transcript( "s1.jsonl", ONE_TURN_FIXTURE );
  assert_eq!( continuation::session_entrypoint( &path ), None );
}

#[ test ]
fn session_entrypoint_is_none_for_a_missing_file()
{
  let dir = TempDir::new().unwrap();
  assert_eq!( continuation::session_entrypoint( &dir.path().join( "absent.jsonl" ) ), None );
}

#[ test ]
fn session_entrypoint_is_none_for_a_directory()
{
  let dir = TempDir::new().unwrap();
  let path = dir.path().join( "s1.jsonl" );
  std::fs::create_dir( &path ).unwrap();
  assert_eq!( continuation::session_entrypoint( &path ), None );
}

// ============================================================================
// Helper
// ============================================================================

/// Build the `{home_dir}/.claude/projects/{encoded}` path for a given session directory.
///
/// Uses `encode_path()` (v1 lossy encoding: only `/` and `_` → `-`).
fn make_claude_storage( session_dir : &Path, home_dir : &Path ) -> PathBuf
{
  let encoded = encode_path( session_dir ).expect( "path must be encodable" );
  home_dir
    .join( ".claude" )
    .join( "projects" )
    .join( encoded )
}

/// Returns every `sort_by` / `sort_unstable_by` closure in `source` whose body compares only
/// one key of its two arguments, the shape clippy's `unnecessary_sort_by` rewrites. Comment
/// lines are skipped and whitespace is ignored, so each offender comes back compacted.
fn single_key_sort_by_closures( source : &str ) -> Vec< String >
{
  let code : String = source
    .lines()
    .filter( | line | !line.trim_start().starts_with( "//" ) )
    .flat_map( | line | line.chars().filter( | c | !c.is_whitespace() ) )
    .collect();
  let mut offenders = Vec::new();
  for call in [ "sort_by(", "sort_unstable_by(" ]
  {
    let mut rest = code.as_str();
    while let Some( start ) = rest.find( call )
    {
      let after = &rest[ start + call.len().. ];
      // The call's argument runs to its matching `)`.
      let mut depth = 1_usize;
      let end = after
        .char_indices()
        .find_map( | ( index, c ) |
        {
          match c { '(' => depth += 1, ')' => depth -= 1, _ => {} }
          ( depth == 0 ).then_some( index )
        } )
        .unwrap_or( after.len() );
      let closure = &after[ ..end ];
      if is_single_key_comparator( closure ) { offenders.push( closure.to_owned() ); }
      rest = &after[ end.. ];
    }
  }
  offenders
}

/// `true` for `|a,b|b.K.cmp(&a.K)` or `|a,b|a.K.cmp(&b.K)` with one key path `K`
/// (whitespace already removed), whatever the two parameters are named.
fn is_single_key_comparator( closure : &str ) -> bool
{
  let Some( params_and_body ) = closure.strip_prefix( '|' ) else { return false };
  let Some( ( params, body ) ) = params_and_body.split_once( '|' ) else { return false };
  let Some( ( first, second ) ) = params.split_once( ',' ) else { return false };
  [ ( first, second ), ( second, first ) ].iter().any( | &( lhs, rhs ) |
  {
    let Some( ( key, arg ) ) = body
      .strip_prefix( lhs )
      .and_then( | tail | tail.split_once( ".cmp(&" ) )
    else { return false };
    key.starts_with( '.' )
      && arg.strip_prefix( rhs ).and_then( | rest | rest.strip_suffix( ')' ) ) == Some( key )
  } )
}
