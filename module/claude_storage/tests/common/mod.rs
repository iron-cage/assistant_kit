//! Shared test utilities for `claude_storage` integration tests.
//!
//! Provides pre-compiled binary resolution to avoid cargo compilation
//! during test execution. Each `cargo run` inside a test triggers a full
//! compilation cycle (300s+), causing timeouts under workspace-wide runs.
//!
//! Fix(issue-claude-storage-timeout)
//! Root cause: 85 `Command::new("cargo").args(["run", ...])` calls across
//! 13 test files each triggered cargo compilation during test execution.
//! Under workspace-wide nextest runs, the 300s timeout was exceeded.
//! Pitfall: Never use `cargo run` or `cargo build` inside tests — use
//! `cargo_bin!()` to get the pre-compiled binary path from nextest.
//!
//! # Binary Name Coupling
//!
//! The helper below and the `[[bin]]` entries in `Cargo.toml` are tightly
//! coupled:
//!
//! | Binary           | `[[bin]] name`   | source file       | helper fn |
//! |------------------|------------------|-------------------|-----------|
//! | `claude_storage` | `claude_storage` | `src/main.rs`     | none      |
//! | `clg`            | `clg`            | `src/bin/clg.rs`  | `clg_cmd` |
//!
//! Both are separate compilation units that delegate to the same
//! `cli_main::run()`, so their behaviour is identical. Every integration test
//! goes through `clg_cmd()` — i.e. through `clg` — which is what keeps the
//! short-name entry point exercised rather than merely declared.
//! `claude_storage` has no helper because nothing needs to spawn it
//! separately; `tests/cli_sanity.rs` covers its presence.
//!
//! If `clg` is renamed, three things must change atomically:
//! 1. `Cargo.toml` — `[[bin]] name`
//! 2. The `cargo_bin!("<name>")` call in the helper
//! 3. The helper function name itself
//!
//! A partial rename compiles locally (cached artefact) but breaks on a
//! clean build because `cargo_bin!` panics when the binary is not found.
// BUG-663 — `yaml_command_specs` reads each command's parameters for the doc check
// BUG-664 — `doc_files` lists the docs both doc checks read
// BUG-669 — `source_files`, `backtick_run` and `closing_run`, shared
// BUG-672 — `Fences`, the doc checks' one reading of code fences

/// Panic if not running inside a container (or escape hatch active).
///
/// Checks three container signals: `/.dockerenv`, `/run/.containerenv`,
/// `RUNBOX_CONTAINER=1`. Honors `VERB_LAYER=l0` escape hatch for host
/// development. Called at the top of every process-spawning helper.
pub fn assert_container()
{
  let in_container = std::path::Path::new( "/.dockerenv" ).exists()
    || std::path::Path::new( "/run/.containerenv" ).exists()
    || std::env::var( "RUNBOX_CONTAINER" ).as_deref() == Ok( "1" );
  let escaped = std::env::var( "VERB_LAYER" ).as_deref() == Ok( "l0" );
  assert!(
    in_container || escaped,
    "\n\nTests must run inside a container.\n\
     Standard invocation: cd module/claude_storage && ./verb/test\n\
     Host bypass:         VERB_LAYER=l0 cargo nextest run --all-features\n"
  );
}

/// Return a Command pointing to the pre-compiled `clg` binary.
///
/// Uses `cargo_bin!()` macro which resolves to the binary built by
/// nextest/cargo-test BEFORE test execution. No compilation at test time.
pub fn clg_cmd() -> std::process::Command
{
  assert_container();
  std::process::Command::new( assert_cmd::cargo::cargo_bin!( "clg" ) )
}


/// Write N synthetic conversation JSONL entries into `<root>/<project_id>/<session_id>.jsonl`.
///
/// Entries alternate user/assistant. Both types use fully-valid formats that
/// `Entry::from_json_line()` can parse:
/// - User: `"message":{"role":"user","content":"entry N"}`
/// - Assistant: `"message":{"role":"assistant","model":"...","id":"...","content":[...]}`
///   with top-level `"requestId"` required by the assistant parser.
///
/// Fix(issue-023)
/// Root cause: The previous format used `"content":"entry N"` for assistant entries
/// (a string), but `parse_assistant_message` requires content to be an array of blocks,
/// and requires top-level `requestId`, `message.model`, and `message.id`. Without
/// these fields, assistant entries silently fail to parse and are dropped by
/// `load_entries()`, making it impossible to test assistant-filtering behavior.
/// Pitfall: Synthetic test sessions must match the production JSON schema exactly.
/// When adding required fields to a parser, update all test helpers simultaneously.
///
/// # Panics
///
/// Panics if directory creation or file write fails.
#[ allow( dead_code ) ]
pub fn write_test_session(
  root : &std::path::Path,
  project_id : &str,
  session_id : &str,
  entry_count : usize,
)
{
  use std::io::Write as _;

  let dir = root.join( "projects" ).join( project_id );
  std::fs::create_dir_all( &dir ).expect( "create project dir" );
  let path = dir.join( format!( "{session_id}.jsonl" ) );
  let mut file = std::fs::File::create( &path ).expect( "create session file" );

  for i in 0..entry_count
  {
    if i % 2 == 0
    {
      // User entry: message.content is a plain string
      writeln!(
        file,
        r#"{{"type":"user","uuid":"test-uuid-{i:03}","parentUuid":null,"timestamp":"2025-01-01T00:00:0{i}Z","cwd":"/tmp","sessionId":"{session_id}","version":"2.0.0","gitBranch":"master","userType":"human","isSidechain":false,"message":{{"role":"user","content":"entry {i}"}}}}"#
      )
      .expect( "write user entry" );
    }
    else
    {
      // Assistant entry: message.content is an array of blocks; requires requestId + model + id
      writeln!(
        file,
        r#"{{"type":"assistant","uuid":"test-uuid-{i:03}","parentUuid":"test-uuid-{prev:03}","timestamp":"2025-01-01T00:00:0{i}Z","cwd":"/tmp","sessionId":"{session_id}","version":"2.0.0","gitBranch":"master","userType":"external","isSidechain":false,"requestId":"req_test_{i:03}","message":{{"role":"assistant","model":"claude-test","id":"msg_test_{i:03}","content":[{{"type":"text","text":"entry {i}"}}],"stop_reason":"end_turn","stop_sequence":null,"usage":{{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}"#,
        prev = i.saturating_sub( 1 )
      )
      .expect( "write assistant entry" );
    }
  }
}

/// Write N synthetic entries for a path-based project (auto-encodes the path).
///
/// Returns the path-encoded project ID so callers can use it in assertions.
///
/// # Panics
///
/// Panics if path encoding or file write fails.
#[ allow( dead_code ) ]
pub fn write_path_project_session(
  root : &std::path::Path,
  project_path : &std::path::Path,
  session_id : &str,
  entry_count : usize,
) -> String
{
  let encoded = claude_storage_core::encode_path( project_path )
    .expect( "encode project path" );
  write_test_session( root, &encoded, session_id, entry_count );
  encoded
}

/// Write a session from caller-supplied raw JSONL lines, auto-encoding the project path.
///
/// The counterpart to [`write_path_project_session`] for cases where the entries'
/// *shape* is the thing under test — shared `message.id` across records, array-form
/// user content, `tool_use`/`tool_result` pairs, unmodelled block types. Those cannot
/// be expressed through an entry count, and hand-rolling the directory encoding in
/// each test file would duplicate this five-line body per test.
///
/// Returns the path-encoded project ID so callers can use it in assertions.
///
/// # Panics
///
/// Panics if path encoding, directory creation, or file write fails.
#[ allow( dead_code ) ]
pub fn write_raw_session(
  root         : &std::path::Path,
  project_path : &std::path::Path,
  session_id   : &str,
  lines        : &[ String ],
) -> String
{
  use std::io::Write as _;

  let encoded = claude_storage_core::encode_path( project_path )
    .expect( "encode project path" );

  let dir = root.join( "projects" ).join( &encoded );
  std::fs::create_dir_all( &dir ).expect( "create project dir" );
  let path = dir.join( format!( "{session_id}.jsonl" ) );
  let mut file = std::fs::File::create( &path ).expect( "create session file" );

  for line in lines
  {
    writeln!( file, "{line}" ).expect( "write raw entry" );
  }

  encoded
}

/// Write a synthetic session with a specific last message text.
///
/// Writes `n_before` standard entries (alternating user/assistant) followed by
/// one user entry whose `content` field is `last_msg`. Total entry count is
/// `n_before + 1`. Useful for testing summary-mode output where the last text
/// entry must be controlled precisely.
///
/// Restriction: `last_msg` must contain only characters safe in a JSON string
/// without escaping (no `"`, `\`, or control characters).
///
/// # Panics
///
/// Panics if directory creation or file write fails.
#[ allow( dead_code ) ]
pub fn write_test_session_with_last_message(
  root       : &std::path::Path,
  project_id : &str,
  session_id : &str,
  n_before   : usize,
  last_msg   : &str,
)
{
  use std::io::Write as _;

  let dir = root.join( "projects" ).join( project_id );
  std::fs::create_dir_all( &dir ).expect( "create project dir" );
  let path = dir.join( format!( "{session_id}.jsonl" ) );
  let mut file = std::fs::File::create( &path ).expect( "create session file" );

  for i in 0..n_before
  {
    if i % 2 == 0
    {
      writeln!(
        file,
        r#"{{"type":"user","uuid":"test-uuid-{i:03}","parentUuid":null,"timestamp":"2025-01-01T00:00:{i:02}Z","cwd":"/tmp","sessionId":"{session_id}","version":"2.0.0","gitBranch":"master","userType":"human","isSidechain":false,"message":{{"role":"user","content":"entry {i}"}}}}"#
      ).expect( "write user entry" );
    }
    else
    {
      let prev = i.saturating_sub( 1 );
      writeln!(
        file,
        r#"{{"type":"assistant","uuid":"test-uuid-{i:03}","parentUuid":"test-uuid-{prev:03}","timestamp":"2025-01-01T00:00:{i:02}Z","cwd":"/tmp","sessionId":"{session_id}","version":"2.0.0","gitBranch":"master","userType":"external","isSidechain":false,"requestId":"req_test_{i:03}","message":{{"role":"assistant","model":"claude-test","id":"msg_test_{i:03}","content":[{{"type":"text","text":"entry {i}"}}],"stop_reason":"end_turn","stop_sequence":null,"usage":{{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}"#
      ).expect( "write assistant entry" );
    }
  }

  let idx = n_before;
  writeln!(
    file,
    r#"{{"type":"user","uuid":"test-uuid-{idx:03}","parentUuid":null,"timestamp":"2025-01-01T01:00:00Z","cwd":"/tmp","sessionId":"{session_id}","version":"2.0.0","gitBranch":"master","userType":"human","isSidechain":false,"message":{{"role":"user","content":"{last_msg}"}}}}"#
  ).expect( "write last message entry" );
}

/// Write a `meta.json` sidecar for an agent session.
///
/// Creates `{dir}/agent-{agent_id}.meta.json` with the given `agent_type`.
/// An empty `agent_type` produces `{}` (malformed — no `agentType` key),
/// useful for testing the fallback-to-"unknown" path.
///
/// # Panics
///
/// Panics if file write fails.
#[ allow( dead_code ) ]
pub fn write_agent_meta_json(
  dir        : &std::path::Path,
  agent_id   : &str,
  agent_type : &str,
)
{
  let path = dir.join( format!( "agent-{agent_id}.meta.json" ) );
  if agent_type.is_empty()
  {
    std::fs::write( &path, b"{}" ).expect( "write empty meta.json" );
  }
  else
  {
    let json = format!( r#"{{"agentType":"{agent_type}"}}"# );
    std::fs::write( &path, json.as_bytes() ).expect( "write meta.json" );
  }
}

/// Write a hierarchical session family: root `.jsonl` + `{uuid}/subagents/` agents.
///
/// Creates:
/// - `{root}/projects/{project_id}/{root_session_id}.jsonl` with `entries_each` entries
/// - `{root}/projects/{project_id}/{root_session_id}/subagents/agent-{id}.jsonl` per agent
/// - `{root}/projects/{project_id}/{root_session_id}/subagents/agent-{id}.meta.json` per agent
///
/// `agents` is `&[(&str, &str)]` where each tuple is `(agent_id, agent_type)`.
///
/// # Panics
///
/// Panics if directory creation or file write fails.
#[ allow( dead_code ) ]
pub fn write_hierarchical_session(
  root             : &std::path::Path,
  project_id       : &str,
  root_session_id  : &str,
  agents           : &[ ( &str, &str ) ],
  entries_each     : usize,
)
{
  use std::io::Write as _;

  // Root session
  write_test_session( root, project_id, root_session_id, entries_each );

  // Subagents directory
  let subagents_dir = root
    .join( "projects" )
    .join( project_id )
    .join( root_session_id )
    .join( "subagents" );
  std::fs::create_dir_all( &subagents_dir ).expect( "create subagents dir" );

  for ( agent_id, agent_type ) in agents
  {
    let agent_file_name = format!( "agent-{agent_id}.jsonl" );
    let agent_path = subagents_dir.join( &agent_file_name );
    let mut file = std::fs::File::create( &agent_path ).expect( "create agent session file" );

    for i in 0..entries_each
    {
      if i % 2 == 0
      {
        writeln!(
          file,
          r#"{{"type":"user","uuid":"agent-uuid-{i:03}","parentUuid":null,"timestamp":"2025-01-01T00:00:0{i}Z","cwd":"/tmp","sessionId":"{root_session_id}","version":"2.0.0","gitBranch":"master","userType":"human","isSidechain":false,"message":{{"role":"user","content":"agent entry {i}"}}}}"#
        ).expect( "write agent user entry" );
      }
      else
      {
        let prev = i.saturating_sub( 1 );
        writeln!(
          file,
          r#"{{"type":"assistant","uuid":"agent-uuid-{i:03}","parentUuid":"agent-uuid-{prev:03}","timestamp":"2025-01-01T00:00:0{i}Z","cwd":"/tmp","sessionId":"{root_session_id}","version":"2.0.0","gitBranch":"master","userType":"external","isSidechain":false,"requestId":"req_agent_{i:03}","message":{{"role":"assistant","model":"claude-test","id":"msg_agent_{i:03}","content":[{{"type":"text","text":"agent entry {i}"}}],"stop_reason":"end_turn","stop_sequence":null,"usage":{{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}"#
        ).expect( "write agent assistant entry" );
      }
    }

    write_agent_meta_json( &subagents_dir, agent_id, agent_type );
  }
}

/// Write a hierarchical session family for a path-based project.
///
/// Auto-encodes the project path. Returns the encoded project ID.
///
/// # Panics
///
/// Panics if path encoding or file write fails.
#[ allow( dead_code ) ]
pub fn write_hierarchical_path_session(
  root             : &std::path::Path,
  project_path     : &std::path::Path,
  root_session_id  : &str,
  agents           : &[ ( &str, &str ) ],
  entries_each     : usize,
) -> String
{
  let encoded = claude_storage_core::encode_path( project_path )
    .expect( "encode project path" );
  write_hierarchical_session( root, &encoded, root_session_id, agents, entries_each );
  encoded
}

/// Write a flat-format agent session at the project root.
///
/// Creates `{root}/projects/{project_id}/agent-{agent_id}.jsonl` with
/// the first JSONL entry containing `"sessionId":"{parent_session_id}"`.
///
/// # Panics
///
/// Panics if directory creation or file write fails.
#[ allow( dead_code ) ]
pub fn write_flat_agent_session(
  root               : &std::path::Path,
  project_id         : &str,
  agent_id           : &str,
  parent_session_id  : &str,
  n_entries          : usize,
)
{
  use std::io::Write as _;

  let dir = root.join( "projects" ).join( project_id );
  std::fs::create_dir_all( &dir ).expect( "create project dir" );
  let path = dir.join( format!( "agent-{agent_id}.jsonl" ) );
  let mut file = std::fs::File::create( &path ).expect( "create flat agent file" );

  for i in 0..n_entries
  {
    if i % 2 == 0
    {
      writeln!(
        file,
        r#"{{"type":"user","uuid":"flat-uuid-{i:03}","parentUuid":null,"timestamp":"2025-01-01T00:00:0{i}Z","cwd":"/tmp","sessionId":"{parent_session_id}","version":"2.0.0","gitBranch":"master","userType":"human","isSidechain":false,"message":{{"role":"user","content":"flat agent entry {i}"}}}}"#
      ).expect( "write flat agent user entry" );
    }
    else
    {
      let prev = i.saturating_sub( 1 );
      writeln!(
        file,
        r#"{{"type":"assistant","uuid":"flat-uuid-{i:03}","parentUuid":"flat-uuid-{prev:03}","timestamp":"2025-01-01T00:00:0{i}Z","cwd":"/tmp","sessionId":"{parent_session_id}","version":"2.0.0","gitBranch":"master","userType":"external","isSidechain":false,"requestId":"req_flat_{i:03}","message":{{"role":"assistant","model":"claude-test","id":"msg_flat_{i:03}","content":[{{"type":"text","text":"flat agent entry {i}"}}],"stop_reason":"end_turn","stop_sequence":null,"usage":{{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}"#
      ).expect( "write flat agent assistant entry" );
    }
  }
}

/// Write a session with a specific last message for a path-based project.
///
/// Auto-encodes the project path and delegates to
/// `write_test_session_with_last_message`. Returns the encoded project ID.
///
/// # Panics
///
/// Panics if path encoding or file write fails.
#[ allow( dead_code ) ]
pub fn write_path_project_session_with_last_message(
  root         : &std::path::Path,
  project_path : &std::path::Path,
  session_id   : &str,
  n_before     : usize,
  last_msg     : &str,
) -> String
{
  let encoded = claude_storage_core::encode_path( project_path )
    .expect( "encode project path" );
  write_test_session_with_last_message( root, &encoded, session_id, n_before, last_msg );
  encoded
}

/// Pin the clock-dependent parts of a listing so two spawns can be compared.
///
/// A test that runs the binary twice and compares stdout is asserting that two
/// invocations are equivalent — never that the wall clock stood still between
/// them. `format_relative_time` (`src/cli/projects.rs`) recomputes elapsed time
/// from `SystemTime::now()` on every call, so two spawns straddling a second
/// boundary legitimately render `0s ago` and `1s ago` for the same session.
/// Under a loaded parallel run that is routine rather than rare, which makes a
/// raw byte comparison a latent flake instead of a stronger assertion.
///
/// Two things are normalized, because the second is derived from the first:
/// every `<digits><unit> ago` token collapses to a fixed placeholder, and runs
/// of whitespace collapse to one space — the column holding the age is sized
/// from the widest age rendered, so `9s ago` → `10s ago` shifts the padding of
/// every row on the line. Column layout is asserted on a single spawn by
/// `projects_overview_test.rs`, where it can be, so nothing is lost here.
#[ allow( dead_code ) ]
pub fn normalize_relative_time( s : &str ) -> String
{
  let mut out = String::with_capacity( s.len() );
  let mut rest = s;
  while let Some( digit_pos ) = rest.find( | c : char | c.is_ascii_digit() )
  {
    out.push_str( &rest[ ..digit_pos ] );
    let tail = &rest[ digit_pos.. ];
    let digits_len = tail.find( | c : char | !c.is_ascii_digit() ).unwrap_or( tail.len() );
    let after_digits = &tail[ digits_len.. ];
    let unit_len = after_digits.find( | c : char | !c.is_ascii_alphabetic() ).unwrap_or( after_digits.len() );
    let unit = &after_digits[ ..unit_len ];
    let after_unit = &after_digits[ unit_len.. ];
    if matches!( unit, "s" | "m" | "h" | "d" | "mo" ) && after_unit.starts_with( " ago" )
    {
      out.push_str( "<AGE> ago" );
      rest = &after_unit[ " ago".len().. ];
    }
    else
    {
      out.push_str( &tail[ ..digits_len + unit_len ] );
      rest = after_unit;
    }
  }
  out.push_str( rest );

  out
    .lines()
    .map( | line | line.split_whitespace().collect::< Vec< _ > >().join( " " ) )
    .collect::< Vec< _ > >()
    .join( "\n" )
}

/// Decode a finished process's stdout as UTF-8, replacing invalid sequences.
#[ allow( dead_code ) ]
pub fn stdout( out : &std::process::Output ) -> String
{
  String::from_utf8_lossy( &out.stdout ).into_owned()
}

/// Decode a finished process's stderr as UTF-8, replacing invalid sequences.
#[ allow( dead_code ) ]
pub fn stderr( out : &std::process::Output ) -> String
{
  String::from_utf8_lossy( &out.stderr ).into_owned()
}

/// Assert a finished process exited with `code`, reporting stderr on mismatch.
///
/// # Panics
///
/// Panics if the exit code differs from `code`, or the process was killed by a
/// signal (reported as `-1`).
#[ allow( dead_code ) ]
pub fn assert_exit( out : &std::process::Output, code : i32 )
{
  assert_eq!(
    out.status.code().unwrap_or( -1 ),
    code,
    "expected exit {code}, got {:?}; stderr: {}",
    out.status.code(),
    stderr( out )
  );
}

/// A `clg` command running from `cwd` against the isolated Claude home `home`.
///
/// Points both storage views at one place: `HOME` (read by the path-computing
/// `.project.locate`/`.session.locate`/`.session_dir.*` commands) and
/// `CLAUDE_STORAGE_ROOT` = `<home>/.claude` (read by the storage-querying
/// commands). `CLAUDE_HOME` is removed so it can't redirect either, which keeps
/// every read and write inside `home` and `cwd`.
#[ allow( dead_code ) ]
pub fn clg_isolated( home : &std::path::Path, cwd : &std::path::Path ) -> std::process::Command
{
  let mut cmd = clg_cmd();
  cmd
    .env( "HOME", home )
    .env( "CLAUDE_STORAGE_ROOT", home.join( ".claude" ) )
    .env_remove( "CLAUDE_HOME" )
    .current_dir( cwd );
  cmd
}

/// Run `clg <args>` through [`clg_isolated`] and capture its output.
///
/// # Panics
///
/// Panics if the binary cannot be spawned.
#[ allow( dead_code ) ]
pub fn clg_in( home : &std::path::Path, cwd : &std::path::Path, args : &[ &str ] ) -> std::process::Output
{
  clg_isolated( home, cwd ).args( args ).output().expect( "clg must run" )
}

/// Write a 6-entry `-default_topic` session for `cwd`'s project into the
/// isolated Claude home `home` (see [`clg_in`]), with the session file's mtime
/// pinned to 2025-01-01T00:00:00Z.
///
/// Pinned because a fresh mtime renders as "0s ago" in `.project.list`'s
/// last-active column, which can tick to "1s ago" between the two back-to-back
/// runs a byte-for-byte comparison makes. Returns the path-encoded project ID.
///
/// # Panics
///
/// Panics if the session cannot be written or its mtime cannot be set.
#[ allow( dead_code ) ]
pub fn write_pinned_session( home : &std::path::Path, cwd : &std::path::Path ) -> String
{
  let root    = home.join( ".claude" );
  let encoded = write_path_project_session( &root, cwd, "-default_topic", 6 );
  let session = root.join( "projects" ).join( &encoded ).join( "-default_topic.jsonl" );
  let pinned  = std::time::UNIX_EPOCH + core::time::Duration::from_secs( 1_735_689_600 );
  std::fs::OpenOptions::new().write( true ).open( &session )
    .expect( "open fixture session for mtime update" )
    .set_times( std::fs::FileTimes::new().set_modified( pinned ) )
    .expect( "pin fixture session mtime" );
  encoded
}

/// A command as `unilang.commands.yaml` declares it.
#[ allow( dead_code ) ]
pub struct YamlCommand
{
  /// The command's name, e.g. `.storage.show`.
  pub name : String,
  /// The command's own aliases: its shortcuts.
  pub aliases : Vec< String >,
  /// Each parameter as `( name, aliases )`, in declaration order.
  pub params : Vec< ( String, Vec< String > ) >,
}

/// Read every command declared in `unilang.commands.yaml`, in declaration order —
/// the same ground truth `build.rs` compiles the registry from.
///
/// Deliberately matches each line by its exact indent, NOT `line.trim()`-first:
/// a column-0 `- name:` line is a command, and each command's `arguments:` list
/// nests its own `- name:` param entries four spaces in, so trimming first would
/// treat every parameter as a command. Likewise the two-space `  aliases:` line
/// is the command's own shortcut list, the six-space `      aliases:` lines its
/// parameters'.
///
/// # Panics
///
/// Panics if `unilang.commands.yaml` cannot be read, or an `aliases:` or
/// parameter line appears before the line that declares its owner.
#[ allow( dead_code ) ]
pub fn yaml_command_specs() -> Vec< YamlCommand >
{
  let yaml_path = std::path::PathBuf::from( env!( "CARGO_MANIFEST_DIR" ) ).join( "unilang.commands.yaml" );
  let yaml_content = std::fs::read_to_string( &yaml_path )
    .unwrap_or_else( | e | panic!( "Failed to read {}: {e}", yaml_path.display() ) );

  let mut commands : Vec< YamlCommand > = Vec::new();
  for line in yaml_content.lines()
  {
    if let Some( rest ) = line.strip_prefix( "- name:" )
    {
      commands.push( YamlCommand { name : yaml_scalar( rest ), aliases : Vec::new(), params : Vec::new() } );
    }
    else if let Some( rest ) = line.strip_prefix( "  aliases:" )
    {
      let command = commands.last_mut().expect( "command-level aliases: before any - name:" );
      command.aliases.extend( yaml_list( rest ) );
    }
    else if let Some( rest ) = line.strip_prefix( "    - name:" )
    {
      let command = commands.last_mut().expect( "parameter before any - name:" );
      command.params.push( ( yaml_scalar( rest ), Vec::new() ) );
    }
    else if let Some( rest ) = line.strip_prefix( "      aliases:" )
    {
      let command = commands.last_mut().expect( "parameter aliases: before any - name:" );
      let param = command.params.last_mut().expect( "parameter aliases: before any parameter" );
      param.1.extend( yaml_list( rest ) );
    }
  }
  commands
}

/// Read every command declared in `unilang.commands.yaml` as `( name, aliases )`,
/// in declaration order; see [`yaml_command_specs`].
///
/// # Panics
///
/// Panics as [`yaml_command_specs`] does.
#[ allow( dead_code ) ]
pub fn yaml_commands() -> Vec< ( String, Vec< String > ) >
{
  yaml_command_specs().into_iter().map( | command | ( command.name, command.aliases ) ).collect()
}

/// A YAML scalar's text, without its quotes.
fn yaml_scalar( raw : &str ) -> String
{
  raw.trim().trim_matches( '"' ).to_string()
}

/// The items of a one-line YAML list such as `[".status", ".st"]`, without their quotes.
fn yaml_list( raw : &str ) -> impl Iterator< Item = String > + '_
{
  raw.trim().trim_start_matches( '[' ).trim_end_matches( ']' ).split( ',' )
    .map( yaml_scalar )
    .filter( | item | !item.is_empty() )
}

/// Every doc the crate ships, in path order: `readme.md`, and each `.md` file
/// under `docs/` and `tests/docs/`, leaving out temporary `-` files.
///
/// # Panics
///
/// Panics if a doc directory can't be read.
#[ allow( dead_code ) ]
pub fn doc_files() -> Vec< std::path::PathBuf >
{
  let root = std::path::PathBuf::from( env!( "CARGO_MANIFEST_DIR" ) );
  let mut docs = vec![ root.join( "readme.md" ) ];
  files_with_extension( &root.join( "docs" ), "md", &mut docs );
  files_with_extension( &root.join( "tests" ).join( "docs" ), "md", &mut docs );
  docs.sort();
  docs
}

/// Every Rust source the crate holds, in path order: each `.rs` file under
/// `src/` and `tests/`, leaving out temporary `-` files.
///
/// # Panics
///
/// Panics if a source directory can't be read.
#[ allow( dead_code ) ]
pub fn source_files() -> Vec< std::path::PathBuf >
{
  let root = std::path::PathBuf::from( env!( "CARGO_MANIFEST_DIR" ) );
  let mut sources = Vec::new();
  files_with_extension( &root.join( "src" ), "rs", &mut sources );
  files_with_extension( &root.join( "tests" ), "rs", &mut sources );
  sources.sort();
  sources
}

/// Every file under `dir` whose extension is `extension`, recursively, leaving
/// out temporary `-` files.
#[ allow( dead_code ) ]
fn files_with_extension( dir : &std::path::Path, extension : &str, found : &mut Vec< std::path::PathBuf > )
{
  let entries = std::fs::read_dir( dir )
    .unwrap_or_else( | e | panic!( "Failed to read {}: {e}", dir.display() ) );
  for entry in entries
  {
    let path = entry.unwrap_or_else( | e | panic!( "Failed to read {}: {e}", dir.display() ) ).path();
    if path.file_name().is_some_and( | name | name.to_string_lossy().starts_with( '-' ) )
    {
      continue;
    }
    if path.is_dir()
    {
      files_with_extension( &path, extension, found );
    }
    else if path.extension().is_some_and( | ext | ext == extension )
    {
      found.push( path );
    }
  }
}

/// How many backticks run from byte `from` of `text`.
#[ allow( dead_code ) ]
pub fn backtick_run( text : &str, from : usize ) -> usize
{
  text.as_bytes()[ from.. ].iter().take_while( | &&byte | byte == b'`' ).count()
}

/// Where the run of exactly `ticks` backticks closing a code span opened before
/// byte `from` starts, if `text` has one; a run of any other length inside the
/// span is text, as `CommonMark` reads it.
#[ allow( dead_code ) ]
pub fn closing_run( text : &str, from : usize, ticks : usize ) -> Option< usize >
{
  let mut at = from;
  while let Some( next ) = text[ at.. ].find( '`' ).map( | offset | at + offset )
  {
    let run = backtick_run( text, next );
    if run == ticks
    {
      return Some( next );
    }
    at = next + run;
  }
  None
}

/// Run the binary in `--repl` mode with piped stdin, returning captured output.
///
/// Callers MUST end `input` with an explicit `"exit\n"`/`"quit\n"`/`"q\n"` line.
/// `run_repl`'s read loop busy-spins on a closed stdin: `read_line` returns
/// `Ok(0)` forever on EOF (never an `Err`), so an unterminated pipe hangs
/// `wait_with_output()` forever rather than returning.
///
/// # Panics
///
/// Panics if `input` lacks the trailing exit line, or the process cannot be
/// spawned, written to, or waited on.
#[ allow( dead_code ) ]
pub fn repl_run( cmd : &mut std::process::Command, input : &str ) -> std::process::Output
{
  use std::io::Write as _;

  assert!(
    input.ends_with( "exit\n" ) || input.ends_with( "quit\n" ) || input.ends_with( "q\n" ),
    "repl_run input must end with an explicit exit command to avoid hanging on the REPL's EOF busy-loop; got: {input:?}"
  );

  let mut child = cmd
    .arg( "--repl" )
    .stdin( std::process::Stdio::piped() )
    .stdout( std::process::Stdio::piped() )
    .stderr( std::process::Stdio::piped() )
    .spawn()
    .unwrap();

  child.stdin.take().unwrap().write_all( input.as_bytes() ).unwrap();

  child.wait_with_output().unwrap()
}
