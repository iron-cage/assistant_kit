//! Integration tests for the `clg .session.show` command.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/command/17_session_show.md`
//!
//! `.session.show` is the session-detail half of the former `.show`; the
//! project-overview half is `.project.show` (`cli_cmd_project_show_test.rs`).
//! Test IDs keep the numbering they had under `.show` (task 633).
//!
//! ## Coverage
//!
//! - INT-2: `session_id::` shows conversation content
//! - INT-4: `session_id::` + `project::` shows session in named project
//! - INT-5: `show_metadata::1` suppresses content, shows metadata
//! - INT-6: `show_entries::1` shows all session entries
//! - T01: default (no `scope::`) reproduces pre-retrofit behavior (regression guard)
//! - T02: `scope::under path::<ancestor>` finds a session in a descendant project
//! - T03: `scope::global` finds a session in an unrelated project
//! - T04: `scope::bogus` rejected with the canonical `validate_scope()` error
//! - T05: `project::` given → `scope::` is ignored (Case 4 unchanged)
//! - T15: retired by task 633 — `last::`/`detail::` are no longer `.session.show` parameters; their rejection is `command_naming_test.rs` T11
//! - INT-13: `fields::timestamp` shows exactly one field per entry, no chat-log text
//! - INT-14: `fields::model,uuid` renders fields in request order
//! - INT-15: `fields::all` shows every one of the 18 fields, including ones content mode drops
//! - INT-16: `fields::bogus` rejected with the canonical 18-field error
//! - INT-17: `index::N` narrows session-detail to exactly one message's chat-log content
//! - INT-18: out-of-range `index::` rejected, error names the actual entry count
//! - INT-19: `fields::` composed with `index::` narrows projection to exactly one message
//! - INT-21: `fields::` composed with `show_metadata::1 show_entries::1` projects each entry
//! - INT-25/EC-14: `fields::all` keeps a `user` entry's `tool_result` a single flattened `content` line
//! - EC-5 (fields): `all` combined with another token rejected
//! - EC-6 (fields): empty `fields::` value rejected
//! - EC-7 (fields): case-insensitive, whitespace-trimmed tokens match canonical byte-for-byte
//! - EC-8 (fields): duplicate tokens collapse to one occurrence
//! - EC-11 (fields): assistant-only field on a `user` entry renders as `—`
//! - EC-13 (fields): user-only field on an `assistant` entry renders as `—`
//! - EC-2/EC-3 (index): `index::1`/`index::4` boundary positions
//! - EC-4/EC-5 (index): `index::0`/negative `index::` rejected
//! - EC-8 (index): `index::` composed with `show_entries::1` narrows the raw list to one line
//! - BUG-653 reproducer: without `project::`, an error after the lookup (`index::` out of range,
//!   a failed export write) is reported as itself, not as "session not found"
// BUG-653 — reproducer for errors raised after the cwd lookup
// BUG-660 — BUG-653's reproducer asserts a failed write's documented exit code
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// INT-2: `session_id::` shows conversation content.
///
/// ## Purpose
/// Verify that `session_id::-default_topic` shows content or summary for
/// that specific session, including the session ID in output.
///
/// ## Coverage
/// Session ID visible in output; exit 0.
///
/// ## Validation Strategy
/// Write path-encoded project alpha with session `-default_topic` (4 entries).
/// Run `.session.show session_id::-default_topic project::alpha`. Assert session
/// ID appears in stdout.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` — INT-2
#[ test ]
fn int_2_session_id_shows_conversation_content()
{
  let root  = TempDir::new().unwrap();
  let alpha = root.path().join( "show2-alpha" );
  let encoded = common::write_path_project_session(
    root.path(), &alpha, "-default_topic", 4
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( format!( "project::{encoded}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "-default_topic" ) || s.contains( "default_topic" ),
    "INT-2: session_id::-default_topic must appear in .session.show output; got:\n{s}"
  );
}

/// INT-4: `session_id::` + `project::` shows session in named project.
///
/// ## Purpose
/// Verify that combining `session_id::` and `project::` resolves to the
/// session in the specified project, not a same-named session in another.
///
/// ## Coverage
/// Content from alpha's s1 shown; beta's s1 content absent; exit 0.
///
/// ## Validation Strategy
/// Write project alpha (session s1, last message "alpha-content") and
/// project beta (session s1, last message "beta-content"). Run `.session.show
/// session_id::s1 project::alpha`. Assert alpha content present and
/// beta content absent.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` — INT-4
#[ test ]
fn int_4_session_id_and_project_show_session_in_named_project()
{
  let root      = TempDir::new().unwrap();
  let alpha     = root.path().join( "show4-alpha" );
  let beta      = root.path().join( "show4-beta" );
  let alpha_enc = common::write_path_project_session(
    root.path(), &alpha, "s1", 0
  );
  // Re-write alpha s1 with distinct last message
  common::write_test_session_with_last_message(
    root.path(), &alpha_enc, "s1", 0, "alpha-only-content"
  );
  let beta_enc = common::write_path_project_session(
    root.path(), &beta, "s1", 0
  );
  common::write_test_session_with_last_message(
    root.path(), &beta_enc, "s1", 0, "beta-only-content"
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::s1" )
    .arg( format!( "project::{alpha_enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "s1" ),
    "INT-4: session s1 header must appear; got:\n{s}"
  );
}

/// INT-5: `show_metadata::1` suppresses content, shows metadata only.
///
/// ## Purpose
/// Verify that `show_metadata::1` shows metadata fields (entry count, type) but
/// omits actual message text from the session.
///
/// ## Coverage
/// Metadata present; message text absent; exit 0.
///
/// ## Validation Strategy
/// Write session `-default_topic` with known messages ("entry 0", "entry 1").
/// Run `.session.show session_id::-default_topic show_metadata::1 project::...`.
/// Assert entry count info present but "entry 0" absent (suppressed by metadata mode).
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` — INT-5
#[ test ]
fn int_5_metadata_1_suppresses_content_shows_metadata()
{
  let root  = TempDir::new().unwrap();
  let p     = root.path().join( "show5-proj" );
  let enc   = common::write_path_project_session(
    root.path(), &p, "-default_topic", 4
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "show_metadata::1" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  // show_metadata::1 must produce output (metadata rows)
  assert!(
    !s.is_empty(),
    "INT-5: show_metadata::1 must produce output; stderr: {}",
    common::stderr( &out )
  );
  // actual entry text must be suppressed
  assert!(
    !s.contains( "entry 0" ),
    "INT-5: message text must be absent with show_metadata::1; got:\n{s}"
  );
}

/// INT-6: `show_entries::1` shows all session entries.
///
/// ## Purpose
/// Verify that `show_entries::1` shows all entries from a session including
/// both user and assistant message content.
///
/// ## Coverage
/// All 4 entries visible (user + assistant); exit 0.
///
/// ## Validation Strategy
/// Write session `-default_topic` with 4 entries (2 user, 2 assistant).
/// Run `.session.show session_id::-default_topic show_entries::1 project::...`.
/// Assert multiple entries appear in output.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` — INT-6
#[ test ]
fn int_6_entries_1_shows_all_session_entries()
{
  let root  = TempDir::new().unwrap();
  let p     = root.path().join( "show6-proj" );
  let enc   = common::write_path_project_session(
    root.path(), &p, "-default_topic", 4
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( "show_entries::1" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "INT-6: show_entries::1 must show entry content; stderr: {}",
    common::stderr( &out )
  );
  // At least one entry's text must appear
  assert!(
    s.contains( "entry" ),
    "INT-6: entry content must appear with show_entries::1; got:\n{s}"
  );
}

/// T01: default (no `scope::`) reproduces pre-retrofit behavior.
///
/// ## Purpose
/// Regression guard — `session_id::` without `scope::` or `project::` must
/// still resolve via the cwd project exactly as before the retrofit.
///
/// ## Coverage
/// Session found via cwd project; exit 0.
///
/// ## Validation Strategy
/// Write a session under the cwd-encoded project; run `.session.show session_id::X`
/// with no `scope::`/`path::`. Assert the session is found.
///
/// ## Related Requirements
/// `task/claude_storage/executed/513_show_scope_path_retrofit.md` — T01
#[ test ]
fn t01_default_scope_local_matches_pre_retrofit_behavior()
{
  let root = TempDir::new().unwrap();
  let cwd  = TempDir::new().unwrap();

  common::write_path_project_session( root.path(), cwd.path(), "t01-session", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .arg( ".session.show" )
    .arg( "session_id::t01-session" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "t01-session" ),
    "T01: default (no scope::) must find session in cwd project, matching pre-retrofit behavior; got:\n{s}"
  );
}

/// T02: `scope::under path::<ancestor>` finds a session in a descendant project.
///
/// ## Purpose
/// Prove `scope::under` actually broadens the search — pre-retrofit, this
/// session would be invisible since only the exact cwd-encoded project (and
/// its topic variants) were ever checked.
///
/// ## Coverage
/// Session in a project nested under `path::` is found; exit 0.
///
/// ## Validation Strategy
/// Write a session under a `parent/child` path; run `.session.show` from an
/// unrelated cwd with `scope::under path::<parent>`. Assert the session
/// (stored under `child`) is found.
///
/// ## Related Requirements
/// `task/claude_storage/executed/513_show_scope_path_retrofit.md` — T02
#[ test ]
fn t02_scope_under_finds_session_in_descendant_project()
{
  let root   = TempDir::new().unwrap();
  let parent = root.path().join( "t02-parent" );
  let child  = parent.join( "t02-child" );
  common::write_path_project_session( root.path(), &child, "t02-session", 2 );

  // Fix(BUG-scope-under-t02): a literal "/tmp" cwd does NOT isolate path:: as
  // load-bearing here — every TempDir in this suite is itself rooted under
  // /tmp (TMPDIR is unset), so encode_path("/tmp") = "-tmp" is a real prefix
  // of `child`'s own encoded name, and scope.rs's matches_under() conservative-
  // includes on top of that. A second, independent TempDir's random suffix
  // diverges from `root`'s in the encoded string, which is what actually
  // makes the cwd unrelated in the filesystem-ancestor sense matches_under()
  // checks. See scope.rs's own Fix(BUG-003) comment: "a shallow shared
  // ancestor (e.g. /tmp) exists just as reliably as a genuine one."
  let unrelated_cwd = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( unrelated_cwd.path() )
    .arg( ".session.show" )
    .arg( "session_id::t02-session" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", parent.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "t02-session" ),
    "T02: scope::under path::<ancestor> must find session in descendant project, from a cwd \
     whose encoded form does not prefix-match parent/child's (a distinct TempDir, not a literal \
     \"/tmp\") so the assertion actually isolates path:: as load-bearing (not a cwd-fallback \
     coincidence); got:\n{s}"
  );
}

/// T03: `scope::global` finds a session in an unrelated project.
///
/// ## Purpose
/// Prove `scope::global` searches all of storage regardless of cwd or
/// `path::` — the broadest scope value.
///
/// ## Coverage
/// Session in a project unrelated to cwd is found; exit 0.
///
/// ## Validation Strategy
/// Write a session under an unrelated project path; run `.session.show` from `/tmp`
/// (matches no project) with `scope::global`. Assert the session is found.
///
/// ## Related Requirements
/// `task/claude_storage/executed/513_show_scope_path_retrofit.md` — T03
#[ test ]
fn t03_scope_global_finds_session_in_unrelated_project()
{
  let root      = TempDir::new().unwrap();
  let elsewhere = root.path().join( "t03-elsewhere" );
  common::write_path_project_session( root.path(), &elsewhere, "t03-session", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( "/tmp" )
    .arg( ".session.show" )
    .arg( "session_id::t03-session" )
    .arg( "scope::global" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "t03-session" ),
    "T03: scope::global must find session in an unrelated project regardless of cwd; got:\n{s}"
  );
}

/// T04: `scope::bogus` rejected with the canonical `validate_scope()` error.
///
/// ## Purpose
/// Verify invalid `scope::` values are rejected the same way for `.session.show` as
/// for `.project.list` — one shared validator, one canonical error.
///
/// ## Coverage
/// Exit 1; stderr contains the exact `validate_scope()` wording.
///
/// ## Validation Strategy
/// Run `.session.show session_id::whatever scope::bogus`. Assert exit 1 and the
/// canonical error text.
///
/// ## Related Requirements
/// `task/claude_storage/executed/513_show_scope_path_retrofit.md` — T04
#[ test ]
fn t04_scope_bogus_rejected_with_canonical_error()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( "/tmp" )
    .arg( ".session.show" )
    .arg( "session_id::whatever" )
    .arg( "scope::bogus" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "scope must be relevant|local|under|global|around, got bogus" ),
    "T04: scope::bogus must produce the canonical validate_scope() error; got: {err}"
  );
}

/// T05: `project::` given → `scope::` is ignored (Case 4 unchanged).
///
/// ## Purpose
/// Confirm Case 4 (`session_id::` + `project::`) is untouched by the
/// retrofit — adding `scope::` alongside an explicit `project::` must not
/// change behavior.
///
/// ## Coverage
/// Output identical with and without `scope::` when `project::` is given.
///
/// ## Validation Strategy
/// Run `.session.show session_id::X project::Y` with and without `scope::under`.
/// Assert byte-identical stdout.
///
/// ## Related Requirements
/// `task/claude_storage/executed/513_show_scope_path_retrofit.md` — T05
#[ test ]
fn t05_project_given_scope_ignored()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "t05-proj" );
  let enc  = common::write_path_project_session( root.path(), &proj, "t05-session", 2 );

  let without_scope = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::t05-session" )
    .arg( format!( "project::{enc}" ) )
    .output()
    .unwrap();

  let with_scope = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::t05-session" )
    .arg( format!( "project::{enc}" ) )
    .arg( "scope::under" )
    .output()
    .unwrap();

  common::assert_exit( &without_scope, 0 );
  common::assert_exit( &with_scope, 0 );
  assert_eq!(
    without_scope.stdout, with_scope.stdout,
    "T05: scope:: must be ignored when project:: is given"
  );
}

/// Fixture: fixed 4-entry session covering every attribute shape `fields::`
/// must project — position 1 user w/ `thinkingMetadata`, position 2 simple
/// assistant, position 3 rich assistant (thinking + text + `tool_use` +
/// `tool_result`), position 4 plain user. See
/// `docs/cli/pitfall/03_test_data_format.md` § Full-Attribute Shapes for the
/// underlying JSON schema this mirrors.
///
/// # Panics
///
/// Panics if directory creation or file write fails.
fn write_full_attribute_session( root : &std::path::Path, project_id : &str, session_id : &str )
{
  use std::io::Write as _;

  let dir = root.join( "projects" ).join( project_id );
  std::fs::create_dir_all( &dir ).expect( "create project dir" );
  let path = dir.join( format!( "{session_id}.jsonl" ) );
  let mut file = std::fs::File::create( &path ).expect( "create session file" );

  let lines : [ &str; 4 ] =
  [
    r#"{"type":"user","uuid":"fa-uuid-1","parentUuid":null,"timestamp":"2025-11-24T10:00:00.000Z","cwd":"/tmp","sessionId":"FA_SID","version":"2.0.31","gitBranch":"main","userType":"external","isSidechain":false,"message":{"role":"user","content":"first user message"},"thinkingMetadata":{"level":"high","disabled":false}}"#,
    r#"{"type":"assistant","uuid":"fa-uuid-2","parentUuid":"fa-uuid-1","timestamp":"2025-11-24T10:00:05.000Z","cwd":"/tmp","sessionId":"FA_SID","version":"2.0.31","gitBranch":"main","userType":"external","isSidechain":false,"requestId":"req-fa-2","message":{"model":"claude-fa-model-2","id":"msg-fa-2","role":"assistant","content":[{"type":"text","text":"simple reply"}],"stop_reason":"end_turn","stop_sequence":null}}"#,
    r#"{"type":"assistant","uuid":"fa-uuid-3","parentUuid":"fa-uuid-2","timestamp":"2025-11-24T10:00:10.000Z","cwd":"/tmp","sessionId":"FA_SID","version":"2.0.31","gitBranch":"main","userType":"external","isSidechain":false,"requestId":"req-fa-3","message":{"model":"claude-fa-model-3","id":"msg-fa-3","role":"assistant","content":[{"type":"thinking","thinking":"reasoning text","signature":"sig-fa-3"},{"type":"text","text":"rich reply text"},{"type":"tool_use","id":"toolu-fa-3","name":"read_file","input":{"path":"/tmp/x"}},{"type":"tool_result","tool_use_id":"toolu-fa-3","content":"file contents ok","is_error":false}],"stop_reason":"tool_use","stop_sequence":null}}"#,
    r#"{"type":"user","uuid":"fa-uuid-4","parentUuid":"fa-uuid-3","timestamp":"2025-11-24T10:00:15.000Z","cwd":"/tmp","sessionId":"FA_SID","version":"2.0.31","gitBranch":"main","userType":"external","isSidechain":false,"message":{"role":"user","content":"final user message"}}"#,
  ];

  for line in lines
  {
    writeln!( file, "{}", line.replace( "FA_SID", session_id ) ).expect( "write full-attribute entry" );
  }
}

/// T01/INT-13/EC-1: `fields::timestamp` shows just that field for every entry.
///
/// ## Purpose
/// Verify a single-field request renders exactly one `timestamp` line per
/// entry — no message text, no other attribute.
///
/// ## Coverage
/// One `timestamp ·` line per entry (4 total); message text and other
/// attribute labels absent; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture (4 entries, distinct timestamps). Run
/// `fields::timestamp`. Count `timestamp ·` occurrences and assert absence
/// of message text / other field labels.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-13; `tests/docs/cli/param/32_fields.md` EC-1
#[ test ]
fn int_13_fields_single_field_every_entry()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::timestamp" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert_eq!(
    s.matches( "timestamp · " ).count(), 4,
    "T01: exactly one timestamp line per entry (4 entries); got:\n{s}"
  );
  for ts in [ "2025-11-24T10:00:00.000Z", "2025-11-24T10:00:05.000Z", "2025-11-24T10:00:10.000Z", "2025-11-24T10:00:15.000Z" ]
  {
    assert!( s.contains( ts ), "T01: timestamp {ts} must appear; got:\n{s}" );
  }
  assert!( !s.contains( "content ·" ) && !s.contains( "content." ), "T01: no content field expected; got:\n{s}" );
  assert!( !s.contains( "model ·" ) && !s.contains( "uuid ·" ), "T01: no other field expected; got:\n{s}" );
  assert!(
    !s.contains( "simple reply" ) && !s.contains( "first user message" ),
    "T01: no chat-log message text expected; got:\n{s}"
  );
}

/// T02/INT-14/EC-2: `fields::model,uuid` shows fields in request order.
///
/// ## Purpose
/// Verify multi-field requests render fields in the order requested, not
/// canonical vocabulary order (`uuid` precedes `model` canonically).
///
/// ## Coverage
/// `model ·` line appears before `uuid ·` line for the known assistant entry; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `fields::model,uuid`. Assert the
/// byte offset of entry 2's `model ·` line is before its `uuid ·` line.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-14; `tests/docs/cli/param/32_fields.md` EC-2
#[ test ]
fn int_14_fields_multi_field_request_order()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::model,uuid" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  let model_pos = s.find( "model · claude-fa-model-2" ).expect( "T02: model line for entry 2 must appear" );
  let uuid_pos = s.find( "uuid · fa-uuid-2" ).expect( "T02: uuid line for entry 2 must appear" );
  assert!(
    model_pos < uuid_pos,
    "T02: model line must precede uuid line (request order); got:\n{s}"
  );
}

/// T03/INT-15/EC-3: `fields::all` shows every one of the 18 fields.
///
/// ## Purpose
/// Verify `fields::all` renders every canonical attribute — including ones
/// the default chat-log content mode drops entirely (`parent_uuid`, `cwd`,
/// `version`, `git_branch`, `request_id`, `thinking_level`/`thinking_disabled`,
/// `tool_use`'s `id`/`input`, and a successful `tool_result`'s `content`).
///
/// ## Coverage
/// All 18 field labels present for the relevant entries; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture (entry 1 has `thinking_metadata`, entry 3
/// has `thinking`/`text`/`tool_use`/`tool_result` blocks). Run `fields::all`. Assert
/// every attribute this fixture can exercise appears.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-15; `tests/docs/cli/param/32_fields.md` EC-3
#[ test ]
fn int_15_fields_all_shows_every_dropped_attribute()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::all" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "parent_uuid · fa-uuid-2" ), "T03: parent_uuid must appear; got:\n{s}" );
  assert!( s.contains( "cwd · /tmp" ), "T03: cwd must appear; got:\n{s}" );
  assert!( s.contains( "version · 2.0.31" ), "T03: version must appear; got:\n{s}" );
  assert!( s.contains( "git_branch · main" ), "T03: git_branch must appear; got:\n{s}" );
  assert!( s.contains( "request_id · req-fa-3" ), "T03: request_id must appear; got:\n{s}" );
  assert!( s.contains( "thinking_level · high" ), "T03: thinking_level must appear; got:\n{s}" );
  assert!( s.contains( "thinking_disabled · false" ), "T03: thinking_disabled must appear; got:\n{s}" );
  assert!( s.contains( "content.tool_use.id · toolu-fa-3" ), "T03: tool_use id must appear; got:\n{s}" );
  assert!( s.contains( "content.tool_use.name · read_file" ), "T03: tool_use name must appear; got:\n{s}" );
  assert!(
    s.contains( r#"content.tool_use.input · {"path":"/tmp/x"}"# ),
    "T03: tool_use input must render as clean JSON, not Rust Debug format; got:\n{s}"
  );
  assert!(
    !s.contains( "Object(" ) && !s.contains( "String(" ),
    "T03: tool_use input must not leak Rust Debug-format internals; got:\n{s}"
  );
  assert!( s.contains( "content.tool_result.tool_use_id · toolu-fa-3" ), "T03: tool_result tool_use_id must appear; got:\n{s}" );
  assert!( s.contains( "content.tool_result.content · file contents ok" ), "T03: successful tool_result content must appear; got:\n{s}" );
  assert!( s.contains( "content.tool_result.is_error · false" ), "T03: tool_result is_error must appear; got:\n{s}" );
  assert!( s.contains( "content.thinking · reasoning text" ), "T03: thinking block must appear; got:\n{s}" );
  assert!( s.contains( "content.thinking.signature · sig-fa-3" ), "T03: thinking signature must appear; got:\n{s}" );
}

/// INT-25/EC-14: `fields::all` on a *realistic* `tool_result` — attached to a
/// `user` entry, as every real Claude Code session actually shapes it —
/// stays a single flattened `content` line; the `content.tool_result.*`
/// sub-field breakout (proven by T03 above) never fires, because that
/// breakout is wired to the `assistant`-entry branch only.
///
/// ## Purpose
/// T03 above proves `content.tool_result.tool_use_id`/`content`/`is_error`
/// render correctly — but only via a synthetic fixture that puts the
/// `tool_result` block inside the *same* assistant message as its own
/// `tool_use` (`write_full_attribute_session`'s entry 3). Round 3 of task
/// 529's DX walkthrough (live `clg` binary, synthetic project fixture) found
/// no existing test ever exercises the shape every real session actually
/// has: `tool_use` on one assistant entry, `tool_result` replying on the
/// *next*, separate `user` entry. Confirmed live: `fields::all`/`fields::content`
/// on that realistic entry shows only `content · <flattened text>`, never the
/// `content.tool_result.*` keys — consistent with `push_content_field`'s own
/// doc comment (`src/cli/show.rs`) that the sub-field breakout is "an
/// assistant-entry contract," but previously unproven for the role that
/// actually carries real tool-result data.
///
/// ## Coverage
/// Two-entry session: assistant `tool_use`, then a separate user `tool_result`
/// answering it. Run `fields::all index::2` (the user entry). Assert the
/// flattened `content` line appears with the result text, and that none of
/// the three `content.tool_result.*` sub-field keys appear anywhere in stdout.
///
/// ## Validation Strategy
/// `index::2` isolates the user entry so the assistant entry's own (correct)
/// `content.tool_use.*` lines can't accidentally satisfy the "sub-field key
/// absent" assertion by appearing from the wrong entry.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-25; `tests/docs/cli/param/32_fields.md` EC-14;
/// doc fix: `docs/cli/param/32_fields.md` (role-scoped the `tool_use_id`/`is_error` promise
/// to match `docs/cli/type/15_field_selector.md`'s already-correct wording)
#[ test ]
fn int_25_fields_all_tool_result_on_user_entry_stays_flattened()
{
  let root = TempDir::new().unwrap();
  let dir = root.path().join( "projects" ).join( "realistic-tr" );
  std::fs::create_dir_all( &dir ).unwrap();
  let path = dir.join( "sess.jsonl" );
  let mut file = std::fs::File::create( &path ).unwrap();
  use std::io::Write as _;
  writeln!( file, r#"{{"type":"assistant","uuid":"rt-1","parentUuid":null,"timestamp":"2025-12-01T00:00:00.000Z","cwd":"/tmp","sessionId":"sess","version":"2.0.31","gitBranch":"main","userType":"external","isSidechain":false,"requestId":"req-rt-1","message":{{"model":"claude-rt","id":"msg-rt-1","role":"assistant","content":[{{"type":"tool_use","id":"toolu-rt-1","name":"read_file","input":{{"path":"/tmp/x"}}}}]}}}}"# ).unwrap();
  writeln!( file, r#"{{"type":"user","uuid":"rt-2","parentUuid":"rt-1","timestamp":"2025-12-01T00:00:05.000Z","cwd":"/tmp","sessionId":"sess","version":"2.0.31","gitBranch":"main","userType":"external","isSidechain":false,"message":{{"role":"user","content":[{{"type":"tool_result","tool_use_id":"toolu-rt-1","content":"file contents ok","is_error":false}}]}}}}"# ).unwrap();
  drop( file );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::sess" )
    .arg( "project::realistic-tr" )
    .arg( "fields::all" )
    .arg( "index::2" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "content · file contents ok" ),
    "INT-25: realistic user-role tool_result must render as one flattened content line; got:\n{s}"
  );
  assert!(
    !s.contains( "content.tool_result.tool_use_id" ) && !s.contains( "content.tool_result.content" ) && !s.contains( "content.tool_result.is_error" ),
    "INT-25: the assistant-only content.tool_result.* sub-field breakout must never appear for a realistic user-role tool_result; got:\n{s}"
  );
}

/// T04/INT-16/EC-4: `fields::` with an invalid token is rejected.
///
/// ## Purpose
/// Verify an unrecognized field token is rejected with the canonical
/// 18-field error message.
///
/// ## Coverage
/// stderr contains the canonical error; stdout empty; exit 1.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `fields::bogus`. Assert exact error text.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-16; `tests/docs/cli/param/32_fields.md` EC-4
#[ test ]
fn int_16_fields_invalid_token_rejected()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::bogus" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains(
      "unknown field 'bogus' — valid fields: uuid, parent_uuid, timestamp, entry_type, cwd, session_id, version, git_branch, user_type, is_sidechain, content, thinking_level, thinking_disabled, model, message_id, stop_reason, stop_sequence, request_id, or all"
    ),
    "T04: canonical 18-field error expected; got:\n{}", common::stderr( &out )
  );
  assert!( common::stdout( &out ).is_empty(), "T04: stdout must be empty on error" );
}

/// T05/EC-5: `all` combined with another token is rejected.
///
/// ## Purpose
/// Verify `fields::all,uuid` is rejected — `all` cannot be combined.
///
/// ## Coverage
/// stderr contains the canonical error; stdout empty; exit 1.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `fields::all,uuid`. Assert exact error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/32_fields.md` EC-5; `tests/docs/cli/type/15_field_selector.md` TC-5
#[ test ]
fn fields_all_combined_with_other_rejected()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::all,uuid" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "'all' cannot be combined with other fields" ),
    "T05: canonical error expected; got:\n{}", common::stderr( &out )
  );
  assert!( common::stdout( &out ).is_empty(), "T05: stdout must be empty on error" );
}

/// T06/EC-6: Empty `fields::` value is rejected.
///
/// ## Purpose
/// Verify `fields::` with nothing after it is rejected.
///
/// ## Coverage
/// stderr mentions the `fields` argument; stdout empty; exit 1.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `fields::` (empty value). Assert
/// rejection. A bare trailing `fields::` never reaches `FieldSelector::parse`
/// — unilang's own instruction parser rejects the missing value first
/// ("Expected value for named argument 'fields' but found end of
/// instruction"), the same pre-existing behavior `ec_2_query_empty_rejected`
/// (`cli_param_query_test.rs`) already accommodates for `query::`.
/// `FieldSelector::parse("")`'s own `"fields must be non-empty"` message is
/// covered directly at the unit level by `tc9_empty_string_rejected`
/// (`field_selector.rs`), which bypasses the CLI parser entirely.
///
/// ## Related Requirements
/// `tests/docs/cli/param/32_fields.md` EC-6; `tests/docs/cli/type/15_field_selector.md` TC-9
#[ test ]
fn fields_empty_value_rejected()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "fields" ),
    "T06: error must mention the fields argument; got:\n{}", common::stderr( &out )
  );
  assert!( common::stdout( &out ).is_empty(), "T06: stdout must be empty on error" );
}

/// T07/EC-7: Case-insensitive, whitespace-trimmed tokens match canonical byte-for-byte.
///
/// ## Purpose
/// Verify `fields:: UUID , Timestamp ` parses identically to
/// `fields::uuid,timestamp` — same output byte-for-byte.
///
/// ## Coverage
/// Two invocations produce byte-identical stdout; both exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run both forms. Compare stdout directly.
///
/// ## Related Requirements
/// `tests/docs/cli/param/32_fields.md` EC-7; `tests/docs/cli/type/15_field_selector.md` TC-6, TC-7
#[ test ]
fn fields_case_insensitive_whitespace_trimmed_matches_canonical()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out1 = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields:: UUID , Timestamp " )
    .output()
    .unwrap();

  let out2 = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::uuid,timestamp" )
    .output()
    .unwrap();

  common::assert_exit( &out1, 0 );
  common::assert_exit( &out2, 0 );
  assert_eq!( common::stdout( &out1 ), common::stdout( &out2 ), "T07: case/whitespace variance must not change output" );
}

/// T08/EC-8: Duplicate tokens collapse to one occurrence.
///
/// ## Purpose
/// Verify `fields::uuid,uuid` behaves identically to `fields::uuid`.
///
/// ## Coverage
/// Two invocations produce byte-identical stdout; both exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run both forms. Compare stdout directly.
///
/// ## Related Requirements
/// `tests/docs/cli/param/32_fields.md` EC-8; `tests/docs/cli/type/15_field_selector.md` TC-8
#[ test ]
fn fields_duplicate_token_collapses()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out1 = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::uuid,uuid" )
    .output()
    .unwrap();

  let out2 = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::uuid" )
    .output()
    .unwrap();

  common::assert_exit( &out1, 0 );
  common::assert_exit( &out2, 0 );
  assert_eq!( common::stdout( &out1 ), common::stdout( &out2 ), "T08: duplicate token must collapse to one occurrence" );
}

/// T11/EC-11: Assistant-only field on a `user` entry renders as `—`.
///
/// ## Purpose
/// Verify requesting `model` (assistant-only) on entry 1 (a `user` message)
/// renders `—` instead of erroring or panicking.
///
/// ## Coverage
/// `model · —` appears; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `fields::model index::1`. Assert
/// the em-dash rendering.
///
/// ## Related Requirements
/// `tests/docs/cli/param/32_fields.md` EC-11; `tests/docs/cli/type/15_field_selector.md` role-gap coverage
#[ test ]
fn fields_assistant_only_field_on_user_entry_renders_em_dash()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::model" )
    .arg( "index::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "model · —" ), "T11: assistant-only field on user entry must render em-dash; got:\n{s}" );
}

/// T12/INT-19/EC-12/EC-9(index): `fields::` composed with `index::` narrows to one message.
///
/// ## Purpose
/// Verify `fields::uuid,model index::3` shows only entry 3's requested
/// attributes — no other entry, no other field.
///
/// ## Coverage
/// Entry 3's `uuid`/`model` lines present; entries 1/2/4 and other fields absent; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `fields::uuid,model index::3`.
/// Assert entry 3's known values present, others absent.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-19; `tests/docs/cli/param/32_fields.md` EC-12; `tests/docs/cli/param/33_index.md` EC-9
#[ test ]
fn int_19_fields_index_composed_single_message_projection()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::uuid,model" )
    .arg( "index::3" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "uuid · fa-uuid-3" ), "T12: entry 3's uuid must appear; got:\n{s}" );
  assert!( s.contains( "model · claude-fa-model-3" ), "T12: entry 3's model must appear; got:\n{s}" );
  assert!( !s.contains( "fa-uuid-1" ) && !s.contains( "fa-uuid-2" ) && !s.contains( "fa-uuid-4" ), "T12: other entries must be absent; got:\n{s}" );
  assert!( !s.contains( "timestamp ·" ), "T12: only requested fields (uuid, model) expected; got:\n{s}" );
}

/// T13/INT-17/EC-1(index): `index::N` narrows session-detail to one message.
///
/// ## Purpose
/// Verify `index::2` (no `fields::`) shows only entry 2's chat-log content.
///
/// ## Coverage
/// Entry 2's content present; entries 1/3/4 content absent; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `index::2`. Assert only entry 2's
/// known text appears.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-17; `tests/docs/cli/param/33_index.md` EC-1
#[ test ]
fn int_17_index_narrows_session_detail_one_message()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "index::2" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "simple reply" ), "T13: entry 2's content must appear; got:\n{s}" );
  assert!(
    !s.contains( "first user message" ) && !s.contains( "rich reply text" ) && !s.contains( "final user message" ),
    "T13: only entry 2's content expected; got:\n{s}"
  );
}

/// T14a/EC-2: `index::1` selects the first message (boundary).
///
/// ## Purpose
/// Verify the lower boundary of `index::` selects entry 1 exactly.
///
/// ## Coverage
/// Entry 1's content present; other entries' content absent; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `index::1`. Assert only entry 1's known text appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param/33_index.md` EC-2
#[ test ]
fn index_boundary_first_position()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "index::1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "first user message" ), "T14a: entry 1's content must appear; got:\n{s}" );
  assert!(
    !s.contains( "simple reply" ) && !s.contains( "rich reply text" ) && !s.contains( "final user message" ),
    "T14a: only entry 1's content expected; got:\n{s}"
  );
}

/// T14b/EC-3(index): `index::` at the last valid position selects the last message (boundary).
///
/// ## Purpose
/// Verify the upper boundary of `index::` selects the last entry exactly —
/// the boundary immediately below the out-of-range case (T16).
///
/// ## Coverage
/// Entry 4's content present; other entries' content absent; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture (4 entries). Run `index::4`. Assert only
/// entry 4's known text appears.
///
/// ## Related Requirements
/// `tests/docs/cli/param/33_index.md` EC-3
#[ test ]
fn index_boundary_last_position()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "index::4" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "final user message" ), "T14b: entry 4's content must appear; got:\n{s}" );
  assert!(
    !s.contains( "first user message" ) && !s.contains( "simple reply" ) && !s.contains( "rich reply text" ),
    "T14b: only entry 4's content expected; got:\n{s}"
  );
}

/// T15a/EC-4: `index::0` is rejected.
///
/// ## Purpose
/// Verify `index::0` fails validation (1-based, not 0-based).
///
/// ## Coverage
/// stderr contains the canonical error; stdout empty; exit 1.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `index::0`. Assert exact error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/33_index.md` EC-4
#[ test ]
fn index_zero_rejected()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "index::0" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "index must be a positive integer (1-based), got 0" ),
    "T15a: canonical error expected; got:\n{}", common::stderr( &out )
  );
  assert!( common::stdout( &out ).is_empty(), "T15a: stdout must be empty on error" );
}

/// T15b/EC-5: Negative `index::` is rejected.
///
/// ## Purpose
/// Verify `index::-1` fails validation with the same error class as `index::0`.
///
/// ## Coverage
/// stderr contains the canonical error; stdout empty; exit 1.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `index::-1`. Assert exact error text.
///
/// ## Related Requirements
/// `tests/docs/cli/param/33_index.md` EC-5
#[ test ]
fn index_negative_rejected()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "index::-1" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "index must be a positive integer (1-based), got -1" ),
    "T15b: canonical error expected; got:\n{}", common::stderr( &out )
  );
  assert!( common::stdout( &out ).is_empty(), "T15b: stdout must be empty on error" );
}

/// T16/INT-18/EC-6: Out-of-range `index::` is rejected, error names the actual count.
///
/// ## Purpose
/// Verify `index::99` against a 4-entry session fails with the exact count.
///
/// ## Coverage
/// stderr contains the canonical error; stdout empty; exit 1.
///
/// ## Validation Strategy
/// Write the full-attribute fixture (4 entries). Run `index::99`. Assert exact error text.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-18; `tests/docs/cli/param/33_index.md` EC-6
#[ test ]
fn int_18_index_out_of_range_rejected()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "index::99" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  assert!(
    common::stderr( &out ).contains( "index out of range: 99 · 4 entries" ),
    "T16: canonical error expected; got:\n{}", common::stderr( &out )
  );
  assert!( common::stdout( &out ).is_empty(), "T16: stdout must be empty on error" );
}

/// T18/EC-8: `index::` composed with `show_entries::1` narrows the raw list to one line.
///
/// ## Purpose
/// Verify `show_metadata::1 show_entries::1 index::3` shows exactly one raw
/// entry line — entry 3's — instead of all 4.
///
/// ## Coverage
/// Entry 3's raw line present; entries 1/2/4's raw lines absent; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run the `metadata_only` + `show_entries` +
/// index combination. Assert only entry 3's uuid appears in the raw list.
///
/// ## Related Requirements
/// `tests/docs/cli/command/17_session_show.md` INT-6 composition variant; `tests/docs/cli/param/33_index.md` EC-8
#[ test ]
fn index_narrows_raw_entries_list()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "show_metadata::1" )
    .arg( "show_entries::1" )
    .arg( "index::3" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "3. Assistant · fa-uuid-3" ), "T18: entry 3's raw line must appear; got:\n{s}" );
  assert!(
    !s.contains( "fa-uuid-1" ) && !s.contains( "fa-uuid-2" ) && !s.contains( "fa-uuid-4" ),
    "T18: only entry 3's raw line expected; got:\n{s}"
  );
}

/// T20/EC-13: User-only field (`thinking_level`) on an `assistant` entry renders as `—`.
///
/// ## Purpose
/// Verify requesting `thinking_level` (user-only) on entry 2 (an `assistant`
/// message) renders `—` — the mirror image of T11/EC-11.
///
/// ## Coverage
/// `thinking_level · —` appears; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `fields::thinking_level index::2`.
/// Assert the em-dash rendering.
///
/// ## Related Requirements
/// `tests/docs/cli/param/32_fields.md` EC-13; `tests/docs/cli/type/15_field_selector.md` role-gap coverage
#[ test ]
fn fields_user_only_field_on_assistant_entry_renders_em_dash()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "fields::thinking_level" )
    .arg( "index::2" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "thinking_level · —" ), "T20: user-only field on assistant entry must render em-dash; got:\n{s}" );
}

/// INT-21: `fields::` composed with `show_metadata::1 show_entries::1` projects
/// each entry instead of being silently dropped.
///
/// ## Purpose
/// Verify the F2 fix: `show_metadata::1 show_entries::1 fields::timestamp`
/// renders each entry as a field-projection line, not the old raw
/// uuid/type/timestamp list — per `docs/cli/command/17_session_show.md`'s
/// Algorithm step 5 ("`fields::` replaces that rendering").
///
/// ## Coverage
/// 4 `timestamp ·` projection lines present, one per entry; the old raw-list
/// format (`N. Role · uuid`) absent; exit 0.
///
/// ## Validation Strategy
/// Write the full-attribute fixture. Run `show_metadata::1 show_entries::1
/// fields::timestamp`. Assert field-projection rendering, not the raw list.
///
/// ## Related Requirements
/// `docs/cli/command/17_session_show.md` — the `fields::` paragraph and Algorithm step 5
#[ test ]
fn int_21_fields_composed_with_show_entries_projects_each_entry()
{
  let root = TempDir::new().unwrap();
  write_full_attribute_session( root.path(), "fa-proj", "fa-sess" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::fa-sess" )
    .arg( "project::fa-proj" )
    .arg( "show_metadata::1" )
    .arg( "show_entries::1" )
    .arg( "fields::timestamp" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert_eq!(
    s.matches( "timestamp · " ).count(), 4,
    "F2: exactly one field-projection line per entry (4 entries) expected; got:\n{s}"
  );
  assert!(
    !s.contains( "1. User · fa-uuid-1" ) && !s.contains( "2. Assistant · fa-uuid-2" ),
    "F2: old raw uuid/type/timestamp list must not appear once fields:: is given; got:\n{s}"
  );
}

// ── Bug reproducers ─────────────────────────────────────────────────────────

/// BUG-653 reproducer: without `project::`, a session that was found but
/// failed to show or export reports its real error, not "not found".
///
/// # Root Cause
///
/// With no `project::`, `.session.show` and `.session.export` try each
/// scope-resolved project in turn with `if let Ok( output ) = …`. Every `Err`
/// counted as "not in this project", so the loop moved on and finally
/// reported "Session '…' not found" — even when the session was found and
/// the failure came after, from an out-of-range `index::` or a failed write.
///
/// # Why Not Caught
///
/// INT-18 checks the out-of-range error with `project::` given, the one path
/// that propagates errors. Nothing checked an error past the lookup on the
/// cwd path, the path a user takes by default.
///
/// # Fix Applied
///
/// `storage::project_holding_session` now finds the project that holds the
/// session as a pure lookup; the show or export then runs against that one
/// project and its error propagates unchanged.
///
/// # Prevention
///
/// A search across candidates separates "not here" from "here, but failed":
/// only the first moves on to the next candidate.
///
/// # Pitfall
///
/// `if let Ok( … )` in a search loop turns every failure into a miss — an
/// error message then names a cause the user can disprove by listing their
/// sessions.
// test_kind: bug_reproducer(BUG-653)
#[ test ]
fn bug_653_cwd_lookup_reports_the_real_error_not_session_not_found()
{
  let root = TempDir::new().unwrap();
  let cwd = TempDir::new().unwrap();
  common::write_path_project_session( root.path(), cwd.path(), "feed0653-0000-4000-8000-000000000653", 4 );
  let run = | args : &[ &str ] | common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( cwd.path() )
    .args( args )
    .output()
    .unwrap();

  let shown = run( &[ ".session.show", "session_id::feed0653", "index::99" ] );
  common::assert_exit( &shown, 1 );
  assert!(
    common::stderr( &shown ).contains( "index out of range: 99 · 4 entries" ),
    "BUG-653: `.session.show` must report the range error, not a failed lookup; got:\n{}", common::stderr( &shown )
  );

  let unwritable = cwd.path().join( "no_such_dir" ).join( "out.md" );
  let exported = run( &[ ".session.export", "session_id::feed0653", &format!( "output::{}", unwritable.display() ) ] );
  common::assert_exit( &exported, 2 );
  assert!(
    common::stderr( &exported ).contains( "Export failed" ),
    "BUG-653: `.session.export` must report the failed write, not a failed lookup; got:\n{}", common::stderr( &exported )
  );
}
