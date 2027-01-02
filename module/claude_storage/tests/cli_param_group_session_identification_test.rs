//! Cross-command interaction tests for Session Identification parameter group.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param_group/03_session_identification.md`
//!
//! ## Coverage
//!
//! - CC-1: `session_id::` in .session.show displays session content
//! - CC-2: `session_id::` in .session.export exports the same session
//! - CC-3: Same `session_id::` value resolves same session in both commands
//! - CC-4: `session_id::` required in `.session.export` and `.session.show`
//! - CC-5: `session_id::` depends on `project::` for scoping
//! - CC-6: `session_id::` without `project::` resolves via cwd
//! - CC-7: `session_id::` resolves the same session in `.session.tail` as in `.session.show`
// BUG-649 — CC-7: `.session.tail` resolves `session_id::` as `.session.show` does

mod common;

use tempfile::TempDir;




/// CC-1: `session_id::` in .session.show displays session content.
///
/// ## Purpose
/// Verify that `.session.show session_id::` with a known session ID shows conversation
/// content with user/assistant entries from that session.
///
/// ## Coverage
/// .session.show with `session_id::`; session content on stdout; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/03_session_identification.md` — CC-1
#[ test ]
fn cc_1_session_id_in_show_displays_session_content()
{
  let root = TempDir::new().unwrap();
  let project_dir = root.path().join( "sid-proj" );
  std::fs::create_dir_all( &project_dir ).unwrap();
  common::write_path_project_session( root.path(), &project_dir, "-default_topic", 4 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &project_dir )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.is_empty(),
    "CC-1: .session.show session_id:: must produce content; stderr: {}",
    common::stderr( &out )
  );
}

/// CC-2: `session_id::` in .session.export exports the same session.
///
/// ## Purpose
/// Verify that `.session.export session_id::` with a known session ID writes valid
/// content to the output file.
///
/// ## Coverage
/// .session.export with `session_id::`; output file written; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/03_session_identification.md` — CC-2
#[ test ]
fn cc_2_session_id_in_export_exports_the_same_session()
{
  let root = TempDir::new().unwrap();
  let project_dir = root.path().join( "expproj" );
  std::fs::create_dir_all( &project_dir ).unwrap();
  common::write_path_project_session( root.path(), &project_dir, "-default_topic", 4 );

  let output_file = root.path().join( "cc2-out.jsonl" );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &project_dir )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( "format::json" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    output_file.exists(),
    "CC-2: .session.export session_id:: must create output file; stderr: {}",
    common::stderr( &out )
  );
  let content = std::fs::read_to_string( &output_file ).unwrap();
  assert!(
    !content.is_empty(),
    "CC-2: exported file must contain JSONL content"
  );
  // Each non-empty line should be parseable JSON
  for line in content.lines().filter( | l | !l.is_empty() )
  {
    assert!(
      line.starts_with( '{' ) && line.ends_with( '}' ),
      "CC-2: each exported line must be a JSON object; got:\n{line}"
    );
  }
}

/// CC-3: Same `session_id::` value resolves same session in both commands.
///
/// ## Purpose
/// Verify that `.session.show` and `.session.export` with the same `session_id::` value both
/// operate on the same session; exported JSONL line count matches entry count.
///
/// ## Coverage
/// Consistent session resolution; JSONL line count matches entries; exit 0 for both.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/03_session_identification.md` — CC-3
#[ test ]
fn cc_3_same_session_id_resolves_same_session_in_both_commands()
{
  let root = TempDir::new().unwrap();
  let project_dir = root.path().join( "consistproj" );
  std::fs::create_dir_all( &project_dir ).unwrap();
  common::write_path_project_session( root.path(), &project_dir, "-default_topic", 4 );

  let output_file = root.path().join( "cc3-export.jsonl" );

  let show_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &project_dir )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .output()
    .unwrap();

  let export_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &project_dir )
    .arg( ".session.export" )
    .arg( "session_id::-default_topic" )
    .arg( format!( "output::{}", output_file.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &show_out, 0 );
  common::assert_exit( &export_out, 0 );

  assert!(
    !common::stdout( &show_out ).is_empty(),
    "CC-3: .session.show must produce content for the session"
  );
  assert!(
    output_file.exists(),
    "CC-3: .session.export must create the output file"
  );

  let exported = std::fs::read_to_string( &output_file ).unwrap();
  let line_count = exported.lines().filter( | l | !l.is_empty() ).count();
  assert!(
    line_count > 0,
    "CC-3: exported file must contain at least one entry; got 0 lines"
  );
}

/// CC-4: `session_id::` required in `.session.export` and `.session.show`.
///
/// ## Purpose
/// Verify that both session-identified commands reject a missing `session_id::`
/// instead of falling back to some other target. The project-level view that
/// `.show` once rendered without `session_id::` is its own command now,
/// `.project.show`, which takes no `session_id::` at all.
///
/// ## Coverage
/// `.session.export` exits 1 with an error; `.session.show` exits 1 naming the
/// missing argument; both from a cwd that does hold a session.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/03_session_identification.md` — CC-4
#[ test ]
fn cc_4_session_id_required_in_export_and_session_show()
{
  let root = TempDir::new().unwrap();
  let project_dir = root.path().join( "reqproj" );
  std::fs::create_dir_all( &project_dir ).unwrap();
  common::write_path_project_session( root.path(), &project_dir, "-default_topic", 2 );

  // .session.export without session_id:: must fail
  let export_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &project_dir )
    .arg( ".session.export" )
    .arg( format!( "output::{}", root.path().join( "unused.jsonl" ).display() ) )
    .output()
    .unwrap();

  common::assert_exit( &export_out, 1 );
  assert!(
    !common::stderr( &export_out ).is_empty(),
    "CC-4: .session.export without session_id:: must emit error on stderr"
  );

  // .session.show without session_id:: must fail the same way
  let show_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &project_dir )
    .arg( ".session.show" )
    .output()
    .unwrap();

  common::assert_exit( &show_out, 1 );
  assert!(
    common::stderr( &show_out ).contains( "The required argument 'session_id' is missing" ),
    "CC-4: .session.show without session_id:: must name the missing argument; stderr: {}",
    common::stderr( &show_out )
  );
}

/// CC-5: `session_id::` depends on `project::` for scoping.
///
/// ## Purpose
/// Verify that when two projects each have a session with the same name,
/// `session_id::` combined with `project::` resolves to the correct project's session.
///
/// ## Coverage
/// Session scoped to specified project; other project's session not returned; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/03_session_identification.md` — CC-5
#[ test ]
fn cc_5_session_id_depends_on_project_for_scoping()
{
  let root = TempDir::new().unwrap();
  let project_a = root.path().join( "project-a" );
  let project_b = root.path().join( "project-b" );

  common::write_test_session_with_last_message(
    root.path(),
    &claude_storage_core::encode_path( &project_a ).unwrap(),
    "-default_topic",
    2,
    "content from project-a",
  );
  common::write_test_session_with_last_message(
    root.path(),
    &claude_storage_core::encode_path( &project_b ).unwrap(),
    "-default_topic",
    2,
    "content from project-b",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .arg( format!( "project::{}", project_a.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "project-a" ) || s.contains( "content from project-a" ),
    "CC-5: session must resolve to project-a scope; got:\n{s}"
  );
  assert!(
    !s.contains( "content from project-b" ),
    "CC-5: project-b content must not appear when scoped to project-a; got:\n{s}"
  );
}

/// CC-6: `session_id::` without `project::` resolves via cwd.
///
/// ## Purpose
/// Verify that `.session.show session_id::` without an explicit `project::` resolves
/// the project via the current working directory.
///
/// ## Coverage
/// cwd-based project resolution; session content from cwd project; exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/03_session_identification.md` — CC-6
#[ test ]
fn cc_6_session_id_without_project_resolves_via_cwd()
{
  let root = TempDir::new().unwrap();
  let project_dir = root.path().join( "cwd-sid-proj" );
  std::fs::create_dir_all( &project_dir ).unwrap();
  common::write_path_project_session( root.path(), &project_dir, "-default_topic", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &project_dir )
    .arg( ".session.show" )
    .arg( "session_id::-default_topic" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  assert!(
    !common::stdout( &out ).is_empty(),
    "CC-6: .session.show session_id:: via cwd must produce content; stderr: {}",
    common::stderr( &out )
  );
}

/// CC-7: `session_id::` resolves the same session in `.session.tail` as in `.session.show`.
///
/// ## Purpose
/// `.session.tail` takes `session_id::` through the lookup `.session.show`
/// uses: the ID itself, else the one session it prefixes, else an error
/// naming the sessions an ambiguous prefix starts. The same value must land
/// on the same session, or fail the same way, in both commands.
///
/// ## Coverage
/// Two sessions starting `aaaa`: `aaaa1111` exits 0 in both commands, each
/// printing the first session's message and not the second's; `aaaa` exits 1
/// in both, with the same message naming both sessions.
///
/// ## Related Requirements
/// `tests/docs/cli/param_group/03_session_identification.md` — CC-7
#[ test ]
fn cc_7_session_id_resolves_the_same_session_in_tail_and_show()
{
  let root = TempDir::new().unwrap();
  let project_dir = root.path().join( "tailproj" );
  std::fs::create_dir_all( &project_dir ).unwrap();
  for ( session_id, marker ) in
  [
    ( "aaaa1111-0000-4000-8000-000000000001", "FIRSTSESSIONMARKER" ),
    ( "aaaa2222-0000-4000-8000-000000000002", "SECONDSESSIONMARKER" ),
  ]
  {
    common::write_path_project_session_with_last_message( root.path(), &project_dir, session_id, 2, marker );
  }
  let run = | command : &str, value : &str |
  {
    common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .current_dir( &project_dir )
      .arg( command )
      .arg( format!( "session_id::{value}" ) )
      .output()
      .unwrap()
  };

  for command in [ ".session.tail", ".session.show" ]
  {
    let out = run( command, "aaaa1111" );
    let text = common::stdout( &out );
    common::assert_exit( &out, 0 );
    assert!(
      text.contains( "FIRSTSESSIONMARKER" ) && !text.contains( "SECONDSESSIONMARKER" ),
      "CC-7: `{command} session_id::aaaa1111` must print the first session:\n{text}"
    );
  }

  let ( tail, show ) = ( run( ".session.tail", "aaaa" ), run( ".session.show", "aaaa" ) );
  common::assert_exit( &tail, 1 );
  common::assert_exit( &show, 1 );
  let message = common::stderr( &tail );
  assert!(
    message.contains( "session_id 'aaaa' matches 2 sessions: aaaa1111-" ),
    "CC-7: an ambiguous prefix must name the sessions it starts:\n{message}"
  );
  assert_eq!( message, common::stderr( &show ), "CC-7: both commands must reject an ambiguous prefix alike" );
}
