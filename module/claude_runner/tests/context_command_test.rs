//! `clr context` CLI-Integration Tests (task 565, reworked to match
//! `claude_context_report_core/docs/feature/002_cli_contract.md` exactly)
//!
//! ## Purpose
//!
//! Verify `clr context` end-to-end against a real transcript file, through the
//! real `clr` binary — not a unit-level call into `claude_context_report_core`
//! directly, which `claude_context_report_core`'s own test suite already covers.
//!
//! ## Strategy
//!
//! Mirrors `tests/topic_command_test.rs`'s own `CLAUDE_HOME` override + production
//! `claude_storage_core::encode_path()` fixture technique (BUG-391 precedent: never
//! hand-roll the path encoding). Unlike that file, no stubbed `claude` executable is
//! needed — `clr context` never spawns a subprocess, it only reads the transcript
//! already on disk.
//!
//! Every test passes `--format` explicitly where the format matters: the CLI
//! contract's own default is terminal-sensitive (`text` on a tty, `md` otherwise),
//! and `Command::output()` always captures a pipe, never a tty, so an un-pinned
//! format would silently resolve to `md` regardless of a test's name.
//!
//! ## Corner Cases Covered
//!
//! - IT1: `--format text` (explicit) renders all three unconditional tables plus the
//!   session header, in the ANSI/fixed-width style.
//! - IT2: `--format json --redact off` matches the fixture's own known values
//!   field-for-field (task 565 AC/C1/M1).
//! - IT3: `--format md` renders `##` headings plus GitHub-flavoured pipe tables.
//! - IT4: a second fixture with different content produces different JSON output —
//!   forecloses a canned/constant response (task 565 AF1).
//! - IT5: no session anywhere under `--dir`, `--session` omitted, exits 1 naming
//!   "no session" — the auto-resolve path's own not-yet-written case.
//! - IT6: an explicit `--session` naming no real transcript exits 1 with a clear
//!   "no transcript" error.
//! - IT7: `--session` omitted but a session exists under `--dir` auto-resolves to it
//!   (the Worked Invocations' bare `clr context` case).
//! - IT8: `--table blocks` restricts the JSON object to the `blocks` key alone.
//! - IT9: repeated `--table blocks --table paths` unions the selection.
//! - IT10: `--bands` is echoed into the JSON legend, distinct from the default.
//! - IT11-IT14: an unknown `--format`/`--redact`/`--table`/`--bands` value exits 3.
//! - IT15: the CLI contract's own mandated cross-check — `--format json`'s `.blocks`
//!   length equals `--table blocks --format md`'s rendered row count once the
//!   header and separator rows are discounted (§ Worked Invocations : Verification).
//! - IT16: `--table all` (explicit) selects every table, same as the default.
//! - IT17: `--dir /` is unresolvable (`encode_path` rejects it) — exits 3.
//! - IT18: a transcript path occupied by a directory, not a file, exits 2 — "exists
//!   but unreadable" is a fault, distinct from IT5/IT6's "not written yet" (exit 1).

use std::path::Path;

/// Encode a path using the production `Df()` encoder (BUG-391 precedent: never hand-roll).
fn df( path : &Path ) -> String
{
  claude_storage_core::encode_path( path ).expect( "df(): path must encode successfully in test fixtures" )
}

/// Create `<claude_home>/projects/<df(project_dir)>/<uuid>.jsonl` with the given content.
///
/// Returns nothing; the caller already knows the uuid it chose. Mirrors
/// `tests/topic_command_test.rs`'s own `make_session()` helper.
fn make_session( claude_home : &Path, project_dir : &Path, uuid : &str, content : &str )
{
  let storage = claude_home.join( "projects" ).join( df( project_dir ) );
  std::fs::create_dir_all( &storage ).expect( "create session storage dir" );
  let file = storage.join( format!( "{uuid}.jsonl" ) );
  std::fs::write( &file, content ).expect( "write session jsonl" );
}

/// One `line()`-shaped JSONL envelope.
fn line( session : &str, payload : &str ) -> String
{
  format!( r#"{{"sessionId":"{session}","version":"2.1.220",{payload}}}"# )
}

/// An `attachment` line carrying `payload`.
fn attach( session : &str, payload : &str ) -> String
{
  line( session, &format!( r#""type":"attachment","attachment":{{{payload}}}"# ) )
}

/// Build a small, deterministic fixture transcript: a mode line, a user turn, a
/// `file` attachment naming `path_literal`, and an assistant turn.
fn fixture_lines( session : &str, path_literal : &str ) -> String
{
  [
    line( session, r#""type":"mode","mode":"normal""# ),
    line( session, r#""type":"user""# ),
    attach( session, &format!( r#""type":"file","filename":"{path_literal}""# ) ),
    line( session, r#""type":"assistant""# ),
  ]
  .join( "\n" )
}

fn run_clr_context( claude_home : &Path, args : &[ &str ] ) -> std::process::Output
{
  std::process::Command::new( env!( "CARGO_BIN_EXE_clr" ) )
    .arg( "context" )
    .args( args )
    .env( "CLAUDE_HOME", claude_home )
    .output()
    .expect( "spawn clr context" )
}

fn stdout_str( out : &std::process::Output ) -> String
{
  String::from_utf8_lossy( &out.stdout ).into_owned()
}

fn stderr_str( out : &std::process::Output ) -> String
{
  String::from_utf8_lossy( &out.stderr ).into_owned()
}

/// IT1 — `--format text` (explicit) renders all three unconditional tables with
/// real per-session data.
#[ test ]
fn it1_format_text_renders_blocks_paths_and_layers()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000001-0000-4000-8000-000000000001";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/module/example/src/lib.rs" ) );

  let out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", proj_canon.to_str().expect( "utf-8" ), "--format", "text" ],
  );
  assert!( out.status.success(), "clr context exited non-zero: {}", stderr_str( &out ) );
  let text = stdout_str( &out );

  assert!( text.contains( "Blocks" ), "missing Blocks table: {text}" );
  assert!( text.contains( "Paths" ), "missing Paths table: {text}" );
  assert!( text.contains( "Layers" ), "missing Layers table: {text}" );
  assert!( text.contains( uuid ), "missing session id in header: {text}" );
  assert!( text.contains( "mode:normal" ) || text.contains( "mode" ), "missing mode block label: {text}" );
}

/// IT2 — `--format json --redact off` matches the fixture's own known values
/// field-for-field (task 565 C1/M1).
#[ test ]
fn it2_format_json_matches_fixture_field_for_field()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000002-0000-4000-8000-000000000002";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/module/example/src/lib.rs" ) );

  let out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", proj_canon.to_str().expect( "utf-8" ), "--format", "json", "--redact", "off" ],
  );
  assert!( out.status.success(), "clr context exited non-zero: {}", stderr_str( &out ) );
  let text = stdout_str( &out );

  let value : serde_json::Value = serde_json::from_str( &text ).unwrap_or_else( | e | panic!( "not valid JSON: {e}\n{text}" ) );

  assert_eq!( value[ "session_id" ], uuid );
  let blocks = value[ "blocks" ].as_array().expect( "blocks array" );
  assert_eq!( blocks.len(), 4, "4 fixture lines must produce 4 block rows" );
  assert_eq!( blocks[ 0 ][ "position" ], 1 );
  assert_eq!( blocks[ 1 ][ "src" ], "usr" );
  assert_eq!( blocks[ 3 ][ "src" ], "ast" );

  let paths = value[ "paths" ].as_array().expect( "paths array" );
  assert_eq!( paths.len(), 1 );
  assert_eq!( paths[ 0 ][ "row" ], 3 );
  assert_eq!( paths[ 0 ][ "path" ], "/repo/module/example/src/lib.rs" );
}

/// IT3 — `--format md` renders `##` headings plus GitHub-flavoured pipe tables.
#[ test ]
fn it3_format_md_renders_headings_and_pipe_tables()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000003-0000-4000-8000-000000000003";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/module/example/src/lib.rs" ) );

  let out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", proj_canon.to_str().expect( "utf-8" ), "--format", "md" ],
  );
  assert!( out.status.success(), "clr context exited non-zero: {}", stderr_str( &out ) );
  let text = stdout_str( &out );

  assert!( text.contains( "# Context Report" ), "missing report heading: {text}" );
  assert!( text.contains( "## Blocks" ), "missing Blocks heading: {text}" );
  assert!( text.contains( "## Paths" ), "missing Paths heading: {text}" );
  assert!( text.contains( "## Layers" ), "missing Layers heading: {text}" );
  assert!( text.lines().any( | l | l.starts_with( '|' ) ), "missing a Markdown pipe-table row: {text}" );
}

/// IT4 — two fixtures with different content produce different JSON output,
/// forecloses a canned/constant response regardless of the session queried
/// (task 565 AF1).
#[ test ]
fn it4_different_sessions_produce_different_json()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid_a = "65000004-0000-4000-8000-00000000000a";
  let uuid_b = "65000004-0000-4000-8000-00000000000b";

  make_session( ch.path(), &proj_canon, uuid_a, &fixture_lines( uuid_a, "/repo/a.rs" ) );
  make_session(
    ch.path(),
    &proj_canon,
    uuid_b,
    &[
      line( uuid_b, r#""type":"mode","mode":"normal""# ),
      line( uuid_b, r#""type":"user""# ),
    ]
    .join( "\n" ),
  );

  let dir_arg = proj_canon.to_str().expect( "utf-8" );
  let out_a = run_clr_context( ch.path(), &[ "--session", uuid_a, "--dir", dir_arg, "--format", "json" ] );
  let out_b = run_clr_context( ch.path(), &[ "--session", uuid_b, "--dir", dir_arg, "--format", "json" ] );
  assert!( out_a.status.success() && out_b.status.success() );

  let json_a : serde_json::Value = serde_json::from_str( &stdout_str( &out_a ) ).expect( "a: valid json" );
  let json_b : serde_json::Value = serde_json::from_str( &stdout_str( &out_b ) ).expect( "b: valid json" );

  assert_ne!( json_a, json_b, "different sessions must not render identical reports" );
  assert_eq!( json_a[ "blocks" ].as_array().expect( "a blocks" ).len(), 4 );
  assert_eq!( json_b[ "blocks" ].as_array().expect( "b blocks" ).len(), 2 );
}

/// IT5 — no session anywhere under `--dir`, `--session` omitted: exits 1 naming
/// "no session" (the auto-resolve path's own not-yet-written case, distinct from
/// IT6's "named a session that does not exist" case).
#[ test ]
fn it5_no_session_under_dir_exits_1_with_clear_error()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );

  let out = run_clr_context( ch.path(), &[ "--dir", proj_canon.to_str().expect( "utf-8" ) ] );
  assert_eq!( out.status.code(), Some( 1 ) );
  assert!( stderr_str( &out ).contains( "no session" ), "error must say no session found: {}", stderr_str( &out ) );
}

/// IT6 — an explicit `--session` naming no real transcript exits 1 with a clear error.
#[ test ]
fn it6_unknown_session_exits_1_with_clear_error()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );

  let out = run_clr_context(
    ch.path(),
    &[ "--session", "00000000-0000-4000-8000-000000000000", "--dir", proj_canon.to_str().expect( "utf-8" ) ],
  );
  assert_eq!( out.status.code(), Some( 1 ) );
  assert!( stderr_str( &out ).contains( "no transcript" ), "error must say no transcript found: {}", stderr_str( &out ) );
}

/// IT7 — `--session` omitted but a session exists under `--dir`: auto-resolves to
/// the most recently active one (the Worked Invocations' bare `clr context` case).
#[ test ]
fn it7_omitted_session_auto_resolves_most_recent_under_dir()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000007-0000-4000-8000-000000000007";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/x.rs" ) );

  let out = run_clr_context(
    ch.path(),
    &[ "--dir", proj_canon.to_str().expect( "utf-8" ), "--format", "json" ],
  );
  assert!( out.status.success(), "clr context exited non-zero: {}", stderr_str( &out ) );
  let value : serde_json::Value = serde_json::from_str( &stdout_str( &out ) ).expect( "valid json" );
  assert_eq!( value[ "session_id" ], uuid, "must auto-resolve to the only session under --dir" );
}

/// IT8 — `--table blocks` restricts the JSON object to the `blocks` key alone;
/// `paths`/`layers`/`corrections` are omitted entirely, not emitted empty.
#[ test ]
fn it8_table_flag_restricts_json_to_selected_key()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000008-0000-4000-8000-000000000008";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/x.rs" ) );

  let out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", proj_canon.to_str().expect( "utf-8" ), "--format", "json", "--table", "blocks" ],
  );
  assert!( out.status.success(), "clr context exited non-zero: {}", stderr_str( &out ) );
  let value : serde_json::Value = serde_json::from_str( &stdout_str( &out ) ).expect( "valid json" );

  assert!( value.get( "blocks" ).is_some(), "blocks key must be present: {value}" );
  assert!( value.get( "paths" ).is_none(), "paths key must be absent when --table blocks only: {value}" );
  assert!( value.get( "layers" ).is_none(), "layers key must be absent when --table blocks only: {value}" );
  assert!( value.get( "corrections" ).is_none(), "corrections key must be absent when --table blocks only: {value}" );
}

/// IT9 — repeated `--table blocks --table paths` unions the selection.
#[ test ]
fn it9_table_flag_repeatable_unions_selection()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000009-0000-4000-8000-000000000009";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/x.rs" ) );

  let out = run_clr_context(
    ch.path(),
    &[
      "--session", uuid, "--dir", proj_canon.to_str().expect( "utf-8" ), "--format", "json",
      "--table", "blocks", "--table", "paths",
    ],
  );
  assert!( out.status.success(), "clr context exited non-zero: {}", stderr_str( &out ) );
  let value : serde_json::Value = serde_json::from_str( &stdout_str( &out ) ).expect( "valid json" );

  assert!( value.get( "blocks" ).is_some(), "blocks key must be present: {value}" );
  assert!( value.get( "paths" ).is_some(), "paths key must be present: {value}" );
  assert!( value.get( "layers" ).is_none(), "layers key must stay absent: {value}" );
  assert!( value.get( "corrections" ).is_none(), "corrections key must stay absent: {value}" );
}

/// IT10 — `--bands` is echoed into the JSON legend, distinct from the default.
#[ test ]
fn it10_bands_flag_is_echoed_into_legend()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "6500000a-0000-4000-8000-00000000000a";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/x.rs" ) );
  let dir_arg = proj_canon.to_str().expect( "utf-8" );

  let default_out = run_clr_context( ch.path(), &[ "--session", uuid, "--dir", dir_arg, "--format", "json" ] );
  let custom_out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", dir_arg, "--format", "json", "--bands", "1,2,3,4" ],
  );
  assert!( default_out.status.success() && custom_out.status.success() );

  let default_value : serde_json::Value = serde_json::from_str( &stdout_str( &default_out ) ).expect( "valid json" );
  let custom_value : serde_json::Value = serde_json::from_str( &stdout_str( &custom_out ) ).expect( "valid json" );

  assert_eq!( custom_value[ "legend" ][ "bands" ], serde_json::json!( [ 1, 2, 3, 4 ] ) );
  assert_ne!(
    default_value[ "legend" ][ "bands" ], custom_value[ "legend" ][ "bands" ],
    "custom --bands must differ from the renderer's own default",
  );
}

/// IT11 — an unknown `--format` value exits 3 (arguments invalid).
#[ test ]
fn it11_unknown_format_exits_3()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let out = run_clr_context( ch.path(), &[ "--format", "yaml" ] );
  assert_eq!( out.status.code(), Some( 3 ), "stderr: {}", stderr_str( &out ) );
}

/// IT12 — an unknown `--redact` level exits 3 (arguments invalid).
#[ test ]
fn it12_unknown_redact_level_exits_3()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let out = run_clr_context( ch.path(), &[ "--redact", "medium" ] );
  assert_eq!( out.status.code(), Some( 3 ), "stderr: {}", stderr_str( &out ) );
}

/// IT13 — an unknown `--table` name exits 3 (arguments invalid).
#[ test ]
fn it13_unknown_table_name_exits_3()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let out = run_clr_context( ch.path(), &[ "--table", "bogus" ] );
  assert_eq!( out.status.code(), Some( 3 ), "stderr: {}", stderr_str( &out ) );
}

/// IT14 — a malformed `--bands` spec exits 3 (arguments invalid).
#[ test ]
fn it14_malformed_bands_spec_exits_3()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let out = run_clr_context( ch.path(), &[ "--bands", "not-a-spec" ] );
  assert_eq!( out.status.code(), Some( 3 ), "stderr: {}", stderr_str( &out ) );
}

/// IT15 — the CLI contract's own mandated cross-check (§ Worked Invocations :
/// Verification): `--format json`'s `.blocks` length must equal `--table blocks
/// --format md`'s rendered row count once the header and separator rows are
/// discounted. Encodes the spec's own bash recipe
/// (`clr context --format json | <json-tool> '.blocks | length'` vs.
/// `clr context --table blocks | grep -c '^|'`) as a portable, self-contained test.
#[ test ]
fn it15_json_block_count_matches_table_md_row_count()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "6500000f-0000-4000-8000-00000000000f";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/module/example/src/lib.rs" ) );
  let dir_arg = proj_canon.to_str().expect( "utf-8" );

  let json_out = run_clr_context( ch.path(), &[ "--session", uuid, "--dir", dir_arg, "--format", "json" ] );
  assert!( json_out.status.success(), "stderr: {}", stderr_str( &json_out ) );
  let json : serde_json::Value = serde_json::from_str( &stdout_str( &json_out ) ).expect( "valid json" );
  let json_count = json[ "blocks" ].as_array().expect( "blocks array" ).len();

  let md_out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", dir_arg, "--table", "blocks", "--format", "md" ],
  );
  assert!( md_out.status.success(), "stderr: {}", stderr_str( &md_out ) );
  let md_text = stdout_str( &md_out );
  let pipe_lines = md_text.lines().filter( | l | l.starts_with( '|' ) ).count();
  assert!( pipe_lines >= 2, "md table must have at least a header and separator row: {md_text}" );
  let table_row_count = pipe_lines - 2;

  assert_eq!(
    json_count, table_row_count,
    "json .blocks length ({json_count}) must equal --table blocks row count ({table_row_count}) \
     per docs/feature/002_cli_contract.md § Worked Invocations : Verification",
  );
}

/// IT16 — `--table all` (explicit) selects every table, same as the zero-flags default.
#[ test ]
fn it16_table_all_explicit_selects_every_table()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000010-0000-4000-8000-000000000010";

  make_session( ch.path(), &proj_canon, uuid, &fixture_lines( uuid, "/repo/x.rs" ) );

  let out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", proj_canon.to_str().expect( "utf-8" ), "--format", "json", "--table", "all" ],
  );
  assert!( out.status.success(), "clr context exited non-zero: {}", stderr_str( &out ) );
  let value : serde_json::Value = serde_json::from_str( &stdout_str( &out ) ).expect( "valid json" );

  assert!( value.get( "blocks" ).is_some(), "blocks key must be present under --table all: {value}" );
  assert!( value.get( "paths" ).is_some(), "paths key must be present under --table all: {value}" );
  assert!( value.get( "layers" ).is_some(), "layers key must be present under --table all: {value}" );
  assert!( value.get( "corrections" ).is_some(), "corrections key must be present under --table all: {value}" );
}

/// IT17 — `--dir /` normalises to zero path components, which `encode_path` rejects
/// (`claude_storage_core::path::encode_path`'s own "path is empty after
/// normalization" case): exits 3 (arguments invalid), never touching the filesystem.
#[ test ]
fn it17_unresolvable_dir_exits_3()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let out = run_clr_context( ch.path(), &[ "--dir", "/" ] );
  assert_eq!( out.status.code(), Some( 3 ), "stderr: {}", stderr_str( &out ) );
  assert!(
    stderr_str( &out ).contains( "will not encode" ),
    "error must say the dir will not encode: {}", stderr_str( &out ),
  );
}

/// IT18 — a transcript path that exists but is not a readable file (here: a
/// directory sits where the `.jsonl` would be) exits 2, not 1 — "exists but
/// unreadable" is a fault, distinct from "not written yet".
#[ test ]
fn it18_unreadable_transcript_exits_2()
{
  let ch = tempfile::TempDir::new().expect( "claude home" );
  let proj = tempfile::TempDir::new().expect( "project dir" );
  let proj_canon = std::fs::canonicalize( proj.path() ).expect( "canonicalize project dir" );
  let uuid = "65000011-0000-4000-8000-000000000011";

  let storage = ch.path().join( "projects" ).join( df( &proj_canon ) );
  std::fs::create_dir_all( storage.join( format!( "{uuid}.jsonl" ) ) ).expect( "create dir at transcript path" );

  let out = run_clr_context(
    ch.path(),
    &[ "--session", uuid, "--dir", proj_canon.to_str().expect( "utf-8" ) ],
  );
  assert_eq!( out.status.code(), Some( 2 ), "stderr: {}", stderr_str( &out ) );
}
