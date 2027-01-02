//! Integration tests for the `clg .project.show` command.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/command/03_project_show.md`
//!
//! `.project.show` is the project-overview half of the former `.show`; the
//! session-detail half is `.session.show` (`cli_cmd_session_show_test.rs`).
//! Test IDs keep the numbering they had under `.show` (task 633).
//!
//! ## Coverage
//!
//! - INT-1: No args shows current project's overview
//! - INT-3: `project::` selects explicit project
//! - INT-7: Exit code 1 when cwd has no project
//! - INT-8: `project::` with path-encoded ID
//! - T06: retired by task 633 — `scope::` is no longer a `.project.show` parameter; its rejection is `command_naming_test.rs` T11
//! - T07: bare `.project.show` → summary block + last 10 messages from most-recently-active session, no per-session list
//! - T08: `detail::sessions` → T07 output plus the full per-session list appended (byte-for-byte)
//! - T09: `detail::bogus` → exit 1, canonical validation error
//! - T10: `last::25` → last 25 messages instead of the default 10
//! - T11: `last::0` → all messages from the most-recently-active session, uncapped
//! - T12: `show_entries::1` (bare) → tail window rendered as a raw UUID/type/timestamp list
//! - T13: multiple sessions of differing recency → tail window comes from the latest-`last_timestamp` session specifically
//! - T14: `project::X` → identical summary+tail+detail behavior as Case 1
//! - T16: hyphen-encoded storage dir → summary path line shows the decoded human path, never `Project: {:?}`
//! - T17: `detail::sessions last::0` combined → both effects apply together
//! - T18: project with zero sessions → summary shows zero counts, no tail-window section, no crash
//! - INT-20: `fields::` applies to the project-overview tail window
//! - EC-7 (index): `index::` counts within the `last::`-windowed slice, not the full session
//! - T21: `index::` against a zero-session project rejected (canonical 0-entry error, no crash)
//! - EC-8 (last): `l::N` alias produces byte-identical output to `last::N`
//! - F3b: a nonexistent `project::` renders the plain identifier, never the `ProjectId` Debug format
//! - INT-24: a user entry holding only a successful tool result says so
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// INT-1: No args shows current project's overview.
///
/// ## Purpose
/// Verify that `.project.show` with no arguments uses the cwd to identify the
/// current project and shows its overview (task 526: summary + tail window;
/// per-session enumeration moved behind `detail::sessions`).
///
/// ## Coverage
/// Tail-window content for the cwd-matched project's session appears; exit 0.
///
/// ## Validation Strategy
/// Write a path-encoded project whose path is the temp dir itself.
/// Run `.project.show` with `current_dir` set to that path and `CLAUDE_STORAGE_ROOT`
/// pointing to the fixture. Assert the session's tail-window content appears.
///
/// ## Related Requirements
/// `tests/docs/cli/command/03_project_show.md` — INT-1
#[ test ]
fn int_1_no_args_shows_current_project_sessions()
{
  let root  = TempDir::new().unwrap();
  let cwd   = TempDir::new().unwrap();

  common::write_path_project_session(
    root.path(), cwd.path(), "-default_topic", 4
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-1: .project.show with no args must produce output for cwd project; stderr: {}",
    common::stderr( &out )
  );
  // Task 526: default project-overview output no longer enumerates session IDs
  // (that moved behind detail::sessions) — the cwd project's resolution is now
  // proven by its tail-window content instead.
  assert!(
    s.contains( "entry 0" ),
    "INT-1: cwd project's tail-window content must appear in .project.show output; got:\n{s}"
  );
}

/// INT-3: `project::` selects explicit project.
///
/// ## Purpose
/// Verify that `project::alpha` shows the overview for alpha regardless of
/// cwd, without mixing in content from other projects.
///
/// ## Coverage
/// Alpha's own path appears; beta's path absent; cwd is unrelated; exit 0.
///
/// ## Validation Strategy
/// Write projects alpha and beta. Run `.project.show project::alpha` from a cwd that
/// matches neither. Assert alpha's path segment appears and beta's is absent —
/// per-session IDs no longer appear in default output (task 526: moved behind
/// `detail::sessions`), so project identity is proven via the summary block's
/// own `Path:`/`Storage:` lines instead.
///
/// ## Related Requirements
/// `tests/docs/cli/command/03_project_show.md` — INT-3
#[ test ]
fn int_3_project_param_selects_explicit_project()
{
  let root      = TempDir::new().unwrap();
  let alpha     = root.path().join( "show3-alpha" );
  let beta      = root.path().join( "show3-beta" );
  let alpha_enc = common::write_path_project_session(
    root.path(), &alpha, "alpha-sess", 2
  );
  common::write_path_project_session( root.path(), &beta, "beta-sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    // current_dir does not match any project
    .current_dir( root.path() )
    .arg( ".project.show" )
    .arg( format!( "project::{alpha_enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "show3-alpha" ),
    "INT-3: alpha's own path must appear with project:: selector; got:\n{s}"
  );
  assert!(
    !s.contains( "show3-beta" ),
    "INT-3: beta's path must be absent when project::alpha selected; got:\n{s}"
  );
}

/// INT-7: Exit code 1 when cwd has no project.
///
/// ## Purpose
/// Verify that `.project.show` with no args exits with code 1 and emits an error
/// when the cwd does not match any project in storage.
///
/// ## Coverage
/// Exit code 1; error on stderr.
///
/// ## Validation Strategy
/// Use an empty storage root. Run `.project.show` from `/tmp` (no matching project).
/// Assert exit 1 and stderr non-empty.
///
/// ## Related Requirements
/// `tests/docs/cli/command/03_project_show.md` — INT-7
#[ test ]
fn int_7_exit_code_1_when_cwd_has_no_project()
{
  let root = TempDir::new().unwrap();
  // Empty storage — no projects written

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( "/tmp" )
    .arg( ".project.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    !err.is_empty(),
    "INT-7: .project.show from unmatched cwd must emit error on stderr; got silence"
  );
}

/// INT-8: `project::` with path-encoded ID.
///
/// ## Purpose
/// Verify that supplying a raw path-encoded project ID to `project::` resolves
/// and lists sessions for that project.
///
/// ## Coverage
/// Session list for path-encoded project visible; exit 0.
///
/// ## Validation Strategy
/// Write a project whose path encodes to a known ID (e.g. a temp dir path).
/// Run `.project.show project::{encoded_id}`. Assert session appears in output.
///
/// ## Related Requirements
/// `tests/docs/cli/command/03_project_show.md` — INT-8
#[ test ]
fn int_8_project_param_with_path_encoded_id()
{
  let root      = TempDir::new().unwrap();
  let proj_path = root.path().join( "show8-encoded" );
  let encoded   = common::write_path_project_session(
    root.path(), &proj_path, "enc-session", 2
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( format!( "project::{encoded}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "enc-session" ) || s.contains( &encoded ),
    "INT-8: session for path-encoded project must appear; got:\n{s}"
  );
}

/// Write a single-entry session with an explicit timestamp and content.
///
/// Unlike `write_test_session`/`write_test_session_with_last_message`, both the
/// `timestamp` and the message `content` are caller-controlled independently —
/// needed to build fixtures where cross-session recency ordering must be
/// explicit and unambiguous rather than derived from write order or file mtime.
///
/// # Panics
///
/// Panics if directory creation or file write fails.
fn write_dated_session(
  root       : &std::path::Path,
  project_id : &str,
  session_id : &str,
  timestamp  : &str,
  content    : &str,
)
{
  use std::io::Write as _;

  let dir = root.join( "projects" ).join( project_id );
  std::fs::create_dir_all( &dir ).expect( "create project dir" );
  let path = dir.join( format!( "{session_id}.jsonl" ) );
  let mut file = std::fs::File::create( &path ).expect( "create session file" );

  writeln!(
    file,
    r#"{{"type":"user","uuid":"dated-uuid-0","parentUuid":null,"timestamp":"{timestamp}","cwd":"/tmp","sessionId":"{session_id}","version":"2.0.0","gitBranch":"master","userType":"human","isSidechain":false,"message":{{"role":"user","content":"{content}"}}}}"#
  ).expect( "write dated entry" );
}

/// Compute the exact decoded display string `decode_project_display` produces
/// for a path-encoded project whose real directory does not exist on disk.
///
/// Mirrors `scope.rs`'s `tilde_compress` plus the no-filesystem-match branch of
/// `decode_storage_base` independently, using the public `decode_path` — the
/// same heuristic `decode_project_display` itself wraps.
fn expected_decoded_display( encoded : &str ) -> String
{
  let decoded = claude_storage_core::decode_path( encoded ).expect( "decode_path" );
  if let Ok( home ) = std::env::var( "HOME" )
  {
    if let Ok( rel ) = decoded.strip_prefix( std::path::Path::new( &home ) )
    {
      return format!( "~/{}", rel.display() );
    }
  }
  decoded.display().to_string()
}

/// T07: bare `.project.show` → summary block + last 10 messages, no per-session list.
///
/// ## Purpose
/// Verify the redesigned project-overview default: a summary block (path,
/// storage dir, counts, first/last timestamp) followed by the tail window
/// from the most-recently-active session — never the old unconditional
/// per-session list.
///
/// ## Coverage
/// Summary fields present; tail content present; per-session list absent; exit 0.
///
/// ## Validation Strategy
/// Write one 4-entry session under the cwd-encoded project. Run bare `.project.show`.
/// Assert summary fields, tail content, and absence of the per-session-list marker.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T07
#[ test ]
fn t07_bare_show_summary_block_and_tail_window()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session( root.path(), cwd.path(), "t07-session", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "Path:" ), "T07: summary block must show Path:; got:\n{s}" );
  assert!( s.contains( "Storage:" ), "T07: summary block must show Storage:; got:\n{s}" );
  assert!(
    s.contains( "Sessions: 1 · Main: 1 · Agent: 0" ),
    "T07: summary block must show session counts; got:\n{s}"
  );
  assert!( s.contains( "Total Entries: 4" ), "T07: summary block must show total entries; got:\n{s}" );
  assert!( s.contains( "First Entry:" ), "T07: summary block must show First Entry:; got:\n{s}" );
  assert!( s.contains( "Last Entry:" ), "T07: summary block must show Last Entry:; got:\n{s}" );
  assert!(
    s.contains( "entry 0" ),
    "T07: tail window must show session content (4 entries fit within default last::10); got:\n{s}"
  );
  assert!(
    !s.contains( "entries · last:" ),
    "T07: default detail::projects must NOT append the per-session list; got:\n{s}"
  );
}

/// T08: `detail::sessions` → T07 output plus the full per-session list.
///
/// ## Purpose
/// Prove `detail::sessions` output is exactly the default output with the
/// per-session list appended — a byte-for-byte comparison (AF2), not a
/// length/substring check.
///
/// ## Coverage
/// `detail::sessions` stdout equals the default-mode baseline plus the exact
/// expected appended per-session-list line.
///
/// ## Validation Strategy
/// Capture the default (T07-equivalent) baseline against a known 4-entry
/// fixture, then assert the `detail::sessions` invocation's stdout equals that
/// baseline plus a fully hand-specified appended suffix (fixture-derived, not
/// approximated).
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T08, AF2
#[ test ]
fn t08_detail_sessions_appends_full_list_byte_for_byte()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session( root.path(), cwd.path(), "t08-session", 4 );

  let baseline = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .output()
    .unwrap();
  common::assert_exit( &baseline, 0 );

  let with_detail = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "detail::sessions" )
    .output()
    .unwrap();
  common::assert_exit( &with_detail, 0 );

  let baseline_s = common::stdout( &baseline );
  let with_detail_s = common::stdout( &with_detail );

  // Fixture-derived, fully hand-specified: entry_count=4 (i=0..3) → last
  // timestamp is literally "2025-01-01T00:00:03Z" (write_test_session's own
  // unpadded-but-single-digit format), and 4 entries → plural "entries".
  let expected_appended = "Sessions:\n  - t08-session · 4 entries · last: 2025-01-01T00:00:03Z\n";
  assert_eq!(
    with_detail_s,
    format!( "{baseline_s}{expected_appended}" ),
    "T08: detail::sessions stdout must equal the default baseline plus the exact per-session list"
  );
}

/// T09: `detail::bogus` → exit 1, canonical validation error.
///
/// ## Purpose
/// Verify Phase 1's `detail::` validation is already in force (expected to
/// pass immediately, before Phase 3's rendering rewrite).
///
/// ## Coverage
/// Exit 1; exact canonical error text on stderr.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T09
#[ test ]
fn t09_detail_bogus_rejected_with_canonical_error()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( "/tmp" )
    .arg( ".project.show" )
    .arg( "detail::bogus" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "detail must be projects|sessions, got bogus" ),
    "T09: detail::bogus must produce the canonical error; got: {err}"
  );
}

/// T10: `last::25` → last 25 messages instead of the default 10.
///
/// ## Purpose
/// Verify `last::N` overrides the default window size.
///
/// ## Coverage
/// A 31-entry session's `last::25` window includes entry 6 (window start) and
/// excludes entry 5 (just outside); exit 0.
///
/// ## Validation Strategy
/// Write 30 numbered entries + 1 marker (31 total). `last::25` keeps the last
/// 25 of 31 (indices 6..31). Assert the boundary precisely, not just "some
/// messages shown."
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T10
#[ test ]
fn t10_tail_25_shows_25_messages()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session_with_last_message(
    root.path(), cwd.path(), "t10-session", 30, "T10_MARKER"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "last::25" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "entry 6" ), "T10: last::25 must include entry 6 (25-window boundary); got:\n{s}" );
  assert!( !s.contains( "entry 5" ), "T10: last::25 must exclude entry 5 (outside 25-window); got:\n{s}" );
  assert!( s.contains( "T10_MARKER" ), "T10: tail window must include the final marker entry; got:\n{s}" );
}

/// EC-8: `l::N` alias produces byte-identical output to `last::N` on `.project.show`.
///
/// ## Purpose
/// Verify the `l` alias declared on `last` in `unilang.commands.yaml` reaches
/// `.project.show` as the canonical `last` argument, not just `.session.tail`.
///
/// ## Coverage
/// Exit 0 for both spellings; stdout byte-identical between `l::25` and
/// `last::25` against T10's 31-entry fixture.
///
/// ## Validation Strategy
/// Byte-equality against the same fixture, plus T10's own 25-window boundary
/// assertion applied to the aliased run. The boundary check is what makes the
/// equality meaningful: if `l::25` were silently ignored, both runs would still
/// differ (one windowed at 25, one at the default 10), and if BOTH somehow fell
/// back to the default they would be equal but wrong — `entry 6` present /
/// `entry 5` absent pins the window to exactly 25.
///
/// ## Related Requirements
/// `tests/docs/cli/param/25_last.md` — EC-8
#[ test ]
fn ec_8_l_alias_matches_canonical_last()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session_with_last_message(
    root.path(), cwd.path(), "ec8-session", 30, "EC8_MARKER"
  );

  let run = | arg : &str |
  {
    common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .current_dir( cwd.path() )
      .arg( ".project.show" )
      .arg( arg )
      .output()
      .unwrap()
  };

  let aliased   = run( "l::25" );
  let canonical = run( "last::25" );

  common::assert_exit( &aliased, 0 );
  common::assert_exit( &canonical, 0 );

  assert_eq!(
    common::stdout( &aliased ),
    common::stdout( &canonical ),
    "EC-8: `.project.show l::25` must produce byte-identical output to `.project.show last::25`"
  );

  let s = common::stdout( &aliased );
  assert!( s.contains( "entry 6" ), "EC-8: `l::25` must include entry 6 (25-window boundary); got:\n{s}" );
  assert!( !s.contains( "entry 5" ), "EC-8: `l::25` must exclude entry 5 (outside 25-window); got:\n{s}" );
}

/// T11: `last::0` → all messages from the most-recently-active session, uncapped.
///
/// ## Purpose
/// Verify `last::0` disables the default 10-message cap entirely.
///
/// ## Coverage
/// A 16-entry session's `last::0` window includes entry 0 (would be excluded
/// under the default cap); exit 0.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T11
#[ test ]
fn t11_tail_0_shows_all_messages_uncapped()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session_with_last_message(
    root.path(), cwd.path(), "t11-session", 15, "T11_MARKER"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "last::0" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "entry 0" ),
    "T11: last::0 must show all messages including the very first (16 total, default cap would exclude it); got:\n{s}"
  );
  assert!( s.contains( "T11_MARKER" ), "T11: last::0 must include the final marker entry; got:\n{s}" );
}

/// T12: `show_entries::1` (bare) → tail window rendered as a raw list.
///
/// ## Purpose
/// Verify `show_entries::1` in project-overview mode renders the tail window
/// as a raw UUID/type/timestamp list instead of formatted chat content.
///
/// ## Coverage
/// Raw UUID substring present; formatted message content absent; exit 0.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T12
#[ test ]
fn t12_show_entries_1_renders_raw_list_in_overview()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session( root.path(), cwd.path(), "t12-session", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "show_entries::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "test-uuid-000" ),
    "T12: show_entries::1 in project-overview must render the raw UUID list; got:\n{s}"
  );
  assert!(
    !s.contains( "entry 0" ),
    "T12: raw-list rendering must not show formatted message content; got:\n{s}"
  );
}

/// T13: multiple sessions of differing recency → tail window from the latest.
///
/// ## Purpose
/// Prove the most-recently-active session is selected by latest
/// `SessionStats.last_timestamp` specifically — not the first/alphabetically-
/// first session, not write order, not filesystem mtime (AF1).
///
/// ## Coverage
/// Content unique to the later-timestamped session appears; content unique to
/// the earlier-timestamped session is absent; exit 0.
///
/// ## Validation Strategy
/// Write two sessions with explicit, fixed, clearly-ordered `timestamp` fields
/// (not relying on write order or mtime) and distinct content markers. Assert
/// only the later session's marker appears.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T13, AF1
#[ test ]
fn t13_selects_most_recently_active_session_by_last_timestamp()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  let encoded = claude_storage_core::encode_path( cwd.path() ).expect( "encode project path" );

  // Written in reverse-recency order on purpose — write order must not matter.
  write_dated_session(
    root.path(), &encoded, "t13-session-new", "2025-06-01T00:00:00Z", "T13_NEW_MARKER"
  );
  write_dated_session(
    root.path(), &encoded, "t13-session-old", "2025-01-01T00:00:00Z", "T13_OLD_MARKER"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "T13_NEW_MARKER" ),
    "T13: tail window must show content from the session with the latest last_timestamp; got:\n{s}"
  );
  assert!(
    !s.contains( "T13_OLD_MARKER" ),
    "T13: tail window must NOT show content from the older session; got:\n{s}"
  );
}

/// T14: `project::X` (no `session_id::`) → identical behavior to Case 1.
///
/// ## Purpose
/// Verify Case 3 (explicit `project::`, no `session_id::`) renders the same
/// summary+tail+detail shape as Case 1 (bare `.project.show`).
///
/// ## Coverage
/// Summary fields present; tail content present; per-session list absent
/// (default `detail::projects`); exit 0.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T14
#[ test ]
fn t14_project_param_shows_same_overview_as_case_1()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "t14-proj" );
  let encoded = common::write_path_project_session( root.path(), &proj, "t14-session", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( root.path() ) // cwd matches no project — proves project:: drives the result
    .arg( ".project.show" )
    .arg( format!( "project::{encoded}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "Path:" ), "T14: Case 3 must show the same summary block as Case 1; got:\n{s}" );
  assert!( s.contains( "Total Entries: 4" ), "T14: Case 3 summary must show total entries; got:\n{s}" );
  assert!( s.contains( "entry 0" ), "T14: Case 3 tail window must show session content; got:\n{s}" );
  assert!(
    !s.contains( "entries · last:" ),
    "T14: Case 3 default detail::projects must not append the per-session list; got:\n{s}"
  );
}

/// T16: hyphen-encoded storage dir → summary path shows the decoded path.
///
/// ## Purpose
/// Verify the summary block's path line shows the decoded human path (via
/// `decode_project_display`), never a Debug-formatted `ProjectId` (AF3).
///
/// ## Coverage
/// Exact decoded path string present; no `Path("...")`/`Uuid(...)` Debug
/// substring present; exit 0.
///
/// ## Validation Strategy
/// Compute the expected decoded string independently via the public
/// `claude_storage_core::decode_path` (the same heuristic
/// `decode_project_display` wraps), not by asserting mere absence of a
/// Debug-format pattern.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T16, AF3
#[ test ]
fn t16_summary_path_shows_decoded_path_not_debug_format()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "t16-hyphen-encoded-proj" );
  let encoded = common::write_path_project_session( root.path(), &proj, "t16-session", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( format!( "project::{encoded}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  let expected = expected_decoded_display( &encoded );
  assert!(
    s.contains( &expected ),
    "T16: summary path line must show the exact decoded path '{expected}'; got:\n{s}"
  );
  assert!(
    !s.contains( "Path(\"" ) && !s.contains( "Uuid(" ),
    "T16: summary path line must never show a Debug-formatted ProjectId; got:\n{s}"
  );
}

/// T17: `detail::sessions last::0` combined → both effects apply together.
///
/// ## Purpose
/// Verify the two new parameters compose independently — `detail::sessions`
/// appends the per-session list AND `last::0` uncaps the tail window, in the
/// same invocation.
///
/// ## Coverage
/// Uncapped tail content present (entry 0); per-session list appended; exit 0.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T17
#[ test ]
fn t17_detail_sessions_and_tail_0_combine()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session_with_last_message(
    root.path(), cwd.path(), "t17-session", 15, "T17_MARKER"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "detail::sessions" )
    .arg( "last::0" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "entry 0" ), "T17: last::0 must show all messages including the first; got:\n{s}" );
  assert!( s.contains( "T17_MARKER" ), "T17: tail window must include the final marker entry; got:\n{s}" );
  assert!(
    s.contains( "entries · last:" ),
    "T17: detail::sessions must append the per-session list; got:\n{s}"
  );
}

/// T18: project with zero sessions → zero counts, no crash.
///
/// ## Purpose
/// Verify the zero-session edge case is handled gracefully — a project
/// directory that exists but contains no session files.
///
/// ## Coverage
/// Zero session/entry counts shown; exit 0 (no crash).
///
/// ## Validation Strategy
/// Create the project storage directory directly (no session files written),
/// bypassing the fixture helpers which always write at least one session.
///
/// ## Related Requirements
/// `task/claude_storage/526_show_project_overview_tail_detail.md` — T18
#[ test ]
fn t18_zero_session_project_shows_zero_counts_no_crash()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  let encoded = claude_storage_core::encode_path( cwd.path() ).expect( "encode project path" );
  std::fs::create_dir_all( root.path().join( "projects" ).join( &encoded ) ).expect( "create empty project dir" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "Sessions: 0 · Main: 0 · Agent: 0" ),
    "T18: zero-session project must show zero session counts; got:\n{s}"
  );
  assert!( s.contains( "Total Entries: 0" ), "T18: zero-session project must show zero total entries; got:\n{s}" );
  assert!(
    s.contains( "First Entry: unknown" ) && s.contains( "Last Entry: unknown" ),
    "T18: zero-session project must show unknown First/Last Entry, not a tail window; got:\n{s}"
  );
}

/// T10/INT-20/EC-10: `fields::` applies to the project-overview tail window.
///
/// ## Purpose
/// Verify `fields::` is not session-detail-only — it also projects the
/// project-overview tail window's entries.
///
/// ## Coverage
/// Summary block present; last 5 entries rendered as field-projection blocks
/// (not chat-log content); exit 0.
///
/// ## Validation Strategy
/// Write a 6-entry cwd-resolved project. Run bare `.project.show fields::timestamp
/// last::5`. Assert exactly 5 `timestamp ·` lines and the earliest entry's
/// timestamp (outside the window) is absent.
///
/// ## Related Requirements
/// `tests/docs/cli/command/03_project_show.md` INT-20; `tests/docs/cli/param/32_fields.md` EC-10
#[ test ]
fn int_20_fields_applies_to_project_overview_tail_window()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  common::write_path_project_session( root.path(), cwd.path(), "-fa-tail", 6 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "fields::timestamp" )
    .arg( "last::5" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "Path:" ) || s.contains( "Sessions:" ), "T10: summary block must still appear; got:\n{s}" );
  assert_eq!( s.matches( "timestamp · " ).count(), 5, "T10: exactly 5 field-projection blocks expected; got:\n{s}" );
  // Entry 0's raw timestamp legitimately appears once, in the summary block's
  // own "First Entry:" line (full-session bound, unaffected by last::) — only
  // a field-projection *line* for entry 0 would prove the tail window leaked it.
  assert!(
    !s.contains( "timestamp · 2025-01-01T00:00:00Z" ),
    "T10: entry 0 (outside the 5-window) must not get its own field-projection line; got:\n{s}"
  );
  assert!( !s.contains( "entry 0\n" ) && !s.contains( "· User:\nentry 0" ), "T10: chat-log content must not appear; got:\n{s}" );
}

/// T17/EC-7: `index::` counts within the `last::`-windowed slice, not the full session.
///
/// ## Purpose
/// Verify `last::5 index::1` selects the 1st message of the 5-entry tail
/// window — the 16th message of the full 20-entry session — not the 1st
/// message of the session's complete history.
///
/// ## Coverage
/// The windowed 1st message (`entry 15`, 0-based) appears; the session's
/// true 1st message (`entry 0`) and the window's other members are absent; exit 0.
///
/// ## Validation Strategy
/// Write a 20-entry cwd-resolved project (generic alternating content, 0-based
/// `entry N` text). Run bare `.project.show last::5 index::1`. Assert only `entry 15` appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param/33_index.md` EC-7
#[ test ]
fn index_counts_within_tail_window_not_full_session()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  common::write_path_project_session( root.path(), cwd.path(), "-fa-window", 20 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "last::5" )
    .arg( "index::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "entry 15" ), "T17: the tail window's 1st message (entry 15) must appear; got:\n{s}" );
  for other in [ "entry 0\n", "entry 16", "entry 17", "entry 18", "entry 19" ]
  {
    assert!( !s.contains( other ), "T17: only the windowed 1st message expected, found {other:?}; got:\n{s}" );
  }
}

/// T21: `index::` against a zero-session project is rejected, not a crash.
///
/// ## Purpose
/// Verify `index::` composed with a project that has zero sessions still
/// produces the canonical out-of-range error (0 entries), never a panic or
/// silent success.
///
/// ## Coverage
/// stderr contains `index out of range: 1 · 0 entries`; stdout empty; exit 1.
///
/// ## Validation Strategy
/// Create an empty path-encoded project directory (no session files). Run
/// bare `.project.show index::1`. Assert the canonical zero-entry error.
///
/// ## Related Requirements
/// `task/claude_storage/527_show_fields_index_projection.md` — T21 (pitfall-review addition)
#[ test ]
fn index_zero_session_project_out_of_range_rejected()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  let encoded = claude_storage_core::encode_path( cwd.path() ).expect( "encode project path" );
  std::fs::create_dir_all( root.path().join( "projects" ).join( &encoded ) ).expect( "create empty project dir" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "index::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "index out of range: 1 · 0 entries" ),
    "T21: canonical zero-entry error expected; got:\n{}", common::stderr( &out )
  );
  assert!( common::stdout( &out ).is_empty(), "T21: stdout must be empty on error" );
}

/// F3b: A nonexistent `project::` renders the plain identifier, never the
/// `ProjectId` enum's Debug format.
///
/// ## Purpose
/// Verify the F3b fix: `project::does-not-exist-project` reports the error
/// against the plain string the user typed, not `Uuid("does-not-exist-project")`
/// (the internal enum variant leaking through `{:?}`).
///
/// ## Coverage
/// stderr contains the plain identifier; stderr does not contain `Uuid(`; exit 1.
///
/// ## Validation Strategy
/// Run `.project.show project::does-not-exist-project` against an empty storage root
/// (no project directory created). Assert the error text.
///
/// ## Related Requirements
/// UX/DX round 1, Finding F3
#[ test ]
fn f3b_project_not_found_error_omits_debug_format()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".project.show" )
    .arg( "project::does-not-exist-project" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "Failed to load project does-not-exist-project:" ),
    "F3b: error must report the plain identifier; got:\n{}", common::stderr( &out )
  );
  assert!(
    !common::stderr( &out ).contains( "Uuid(" ),
    "F3b: error must not leak ProjectId's Debug format; got:\n{}", common::stderr( &out )
  );
}

/// INT-24: A user entry holding only a successful tool result says so.
///
/// ## Purpose
/// `.session.tail` folds a successful `tool_result` onto the `⚙` line of the call it
/// answers, so it never prints one on its own. `.project.show`'s chat-log view has no
/// call to fold onto, and suppressing the block there left a `User:` header
/// standing over a blank line — two lines that say nothing, and no way to tell
/// an empty entry from a broken one.
///
/// ## Coverage
/// Exit 0; the entry's header is followed by `↳ tool result`, not a blank line.
///
/// ## Validation Strategy
/// Write a raw two-record session — an assistant `tool_use` and the user
/// `tool_result` answering it — then read it back with `.project.show last::2`.
///
/// ## Related Requirements
/// UX/DX round 2 — manual testing observation M18
#[ test ]
fn int_24_show_marks_a_tool_result_only_entry_instead_of_leaving_it_blank()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();
  let session = "cccccccc-dddd-eeee-ffff-000000000000";

  let lines = vec!
  [
    format!(
      r#"{{"type":"assistant","uuid":"a-1","parentUuid":null,"timestamp":"2025-01-01T00:01:00Z","cwd":"/tmp","sessionId":"{session}","version":"2.0.0","gitBranch":"master","userType":"external","isSidechain":false,"requestId":"r-1","message":{{"role":"assistant","model":"claude-test","id":"m-1","content":[{{"type":"tool_use","id":"toolu_31","name":"Bash","input":{{"command":"true"}}}}],"stop_reason":"tool_use","stop_sequence":null,"usage":{{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}"#
    ),
    format!(
      r#"{{"type":"user","uuid":"u-1","parentUuid":null,"timestamp":"2025-01-01T00:02:00Z","cwd":"/tmp","sessionId":"{session}","version":"2.0.0","gitBranch":"master","userType":"human","isSidechain":false,"message":{{"role":"user","content":[{{"type":"tool_result","tool_use_id":"toolu_31","content":"ok","is_error":false}}]}}}}"#
    ),
  ];
  common::write_raw_session( root.path(), cwd.path(), session, &lines );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".project.show" )
    .arg( "last::2" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let text = common::stdout( &out );
  assert!( text.contains( "↳ tool result" ), "INT-24: suppressed body must be named:\n{text}" );
  assert!( !text.contains( "User:\n\n" ), "INT-24: no bare header over a blank line:\n{text}" );
}
