//! Acceptance tests for the "Export Session for Review" user story.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/user_story/003_export_session_for_review.md`
//!
//! ## Coverage
//!
//! - RWS-1: Export as markdown writes output file
//! - RWS-2: Export as JSON produces JSONL output
//! - RWS-3: Export as text produces plain text transcript
//! - RWS-4: Missing `session_id` exits with error
//! - RWS-5: Missing output exits with error
//! - RWS-6: Session not found exits 1
//! - RWS-7: Output path not writable exits 2
// BUG-660 — RWS-6 and RWS-7 pin the story's Error Handling exit codes

mod common;

use tempfile::TempDir;




/// RWS-1: Export as markdown writes output file.
///
/// ## Purpose
/// End-to-end acceptance test: developer exports a session to a markdown file
/// for offline review; output file is created with markdown content.
///
/// ## Coverage
/// Markdown output file created; user/assistant entries distinguishable; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/user_story/003_export_session_for_review.md` — RWS-1
#[ test ]
fn rws_1_export_as_markdown_writes_output_file()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "export-md-proj" );
  std::fs::create_dir_all( &proj ).unwrap();
  common::write_path_project_session( root.path(), &proj, "-default_topic", 4 );

  let output_file = root.path().join( "session-export.md" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &proj )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    output_file.exists(),
    "RWS-1: .session.export must create the output file; stderr: {}",
    common::stderr( &out )
  );
  let content = std::fs::read_to_string( &output_file ).unwrap();
  assert!(
    !content.is_empty(),
    "RWS-1: exported markdown file must not be empty"
  );
  // Markdown format should have some structure (headings or role labels)
  assert!(
    content.contains( '#' ) || content.contains( "user" ) || content.contains( "User" )
      || content.contains( "assistant" ) || content.contains( "Assistant" ),
    "RWS-1: exported markdown must distinguish user/assistant entries; got:\n{content}"
  );
}

/// RWS-2: Export as JSON produces JSONL output.
///
/// ## Purpose
/// End-to-end acceptance test: developer exports a session as JSON for
/// programmatic processing; output file contains valid JSONL.
///
/// ## Coverage
/// JSONL output file created; each line is parseable JSON; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/user_story/003_export_session_for_review.md` — RWS-2
#[ test ]
fn rws_2_export_as_json_produces_jsonl_output()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "export-json-proj" );
  std::fs::create_dir_all( &proj ).unwrap();
  common::write_path_project_session( root.path(), &proj, "-default_topic", 2 );

  let output_file = root.path().join( "session-export.json" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &proj )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "format::json" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    output_file.exists(),
    "RWS-2: .session.export format::json must create the output file; stderr: {}",
    common::stderr( &out )
  );
  let content = std::fs::read_to_string( &output_file ).unwrap();
  assert!(
    !content.is_empty(),
    "RWS-2: exported JSON file must not be empty"
  );
  // Each non-empty line must be a JSON object
  for line in content.lines().filter( | l | !l.is_empty() )
  {
    assert!(
      line.starts_with( '{' ) && line.ends_with( '}' ),
      "RWS-2: each JSONL line must be a JSON object; got line:\n{line}"
    );
  }
}

/// RWS-3: Export as text produces plain text transcript.
///
/// ## Purpose
/// End-to-end acceptance test: developer exports a session as plain text
/// for piping to other tools; output is human-readable without markdown syntax.
///
/// ## Coverage
/// Plain text output file created; no markdown syntax; human-readable; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/user_story/003_export_session_for_review.md` — RWS-3
#[ test ]
fn rws_3_export_as_text_produces_plain_text_transcript()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "export-txt-proj" );
  std::fs::create_dir_all( &proj ).unwrap();
  common::write_path_project_session( root.path(), &proj, "-default_topic", 2 );

  let output_file = root.path().join( "session-export.txt" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &proj )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "format::text" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    output_file.exists(),
    "RWS-3: .session.export format::text must create the output file; stderr: {}",
    common::stderr( &out )
  );
  let content = std::fs::read_to_string( &output_file ).unwrap();
  assert!(
    !content.is_empty(),
    "RWS-3: exported text file must not be empty"
  );
  // Plain text must not contain JSON objects (no JSONL braces)
  assert!(
    !content.trim_start().starts_with( '{' ),
    "RWS-3: plain text output must not be JSON; got:\n{content}"
  );
}

/// RWS-4: Missing `session_id` exits with error.
///
/// ## Purpose
/// End-to-end acceptance test: developer accidentally omits `session_id::`;
/// the command exits 1 with an error message and does not create the output file.
///
/// ## Coverage
/// Exit 1 on missing `session_id::`; error on stderr; no output file created.
///
/// ## Related Requirements
/// `tests/docs/cli/user_story/003_export_session_for_review.md` — RWS-4
#[ test ]
fn rws_4_missing_session_id_exits_with_error()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "export-err-proj" );
  std::fs::create_dir_all( &proj ).unwrap();
  common::write_path_project_session( root.path(), &proj, "-default_topic", 2 );

  let output_file = root.path().join( "should-not-exist.md" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &proj )
    .arg( ".session.export" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    !err.is_empty(),
    "RWS-4: .session.export without session_id:: must emit error on stderr"
  );
  assert!(
    !output_file.exists(),
    "RWS-4: no output file must be created when session_id:: is missing"
  );
}

/// RWS-5: Missing output exits with error.
///
/// ## Purpose
/// End-to-end acceptance test: developer accidentally omits `output::`;
/// the command exits 1 with an error message and no file is written.
///
/// ## Coverage
/// Exit 1 on missing `output::`; error on stderr; no file written.
///
/// ## Related Requirements
/// `tests/docs/cli/user_story/003_export_session_for_review.md` — RWS-5
#[ test ]
fn rws_5_missing_output_exits_with_error()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "export-noout-proj" );
  std::fs::create_dir_all( &proj ).unwrap();
  common::write_path_project_session( root.path(), &proj, "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &proj )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    !err.is_empty(),
    "RWS-5: .session.export without output:: must emit error on stderr; stdout: {}",
    common::stdout( &out )
  );
}

/// RWS-6: Session not found exits 1.
///
/// ## Purpose
/// End-to-end acceptance test: developer gives a session ID no session in
/// scope has; the command exits 1, as the story's Error Handling says, naming
/// the session, and writes nothing.
///
/// ## Coverage
/// Exit 1 on an unknown `session_id::`; stderr names it; no output file created.
///
/// ## Related Requirements
/// `tests/docs/cli/user_story/003_export_session_for_review.md` — RWS-6
#[ test ]
fn rws_6_session_not_found_exits_1()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "export-nosession-proj" );
  std::fs::create_dir_all( &proj ).unwrap();
  common::write_path_project_session( root.path(), &proj, "-default_topic", 2 );

  let output_file = root.path().join( "should-not-exist.md" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &proj )
    .arg( ".session.export" )
    .arg( "session_id::no-such-session" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "no-such-session" ),
    "RWS-6: the error must name the session that wasn't found; stderr: {err}"
  );
  assert!( !output_file.exists(), "RWS-6: no output file must be created for a session not found" );
}

/// RWS-7: Output path not writable exits 2.
///
/// ## Purpose
/// End-to-end acceptance test: developer exports into a directory that doesn't
/// exist; the write fails and the command exits 2, as the story's Error
/// Handling says, with `Export failed:` on stderr.
///
/// ## Coverage
/// Exit 2 on a failed write; stderr says `Export failed:`; no file written.
///
/// ## Related Requirements
/// `tests/docs/cli/user_story/003_export_session_for_review.md` — RWS-7
#[ test ]
fn rws_7_output_path_not_writable_exits_2()
{
  let root = TempDir::new().unwrap();
  let proj = root.path().join( "export-nowrite-proj" );
  std::fs::create_dir_all( &proj ).unwrap();
  common::write_path_project_session( root.path(), &proj, "-default_topic", 2 );

  let output_file = root.path().join( "no-such-dir" ).join( "out.md" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &proj )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 2 );
  let err = common::stderr( &out );
  assert!(
    err.contains( "Export failed:" ),
    "RWS-7: a failed write must say `Export failed:`; stderr: {err}"
  );
  assert!( !output_file.exists(), "RWS-7: no file must be written when the write fails" );
}
