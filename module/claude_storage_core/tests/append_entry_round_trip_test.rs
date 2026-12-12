//! `Entry::to_json_line()` / `Session::append_entry()` round-trip tests (Task 563)
//!
//! ## Purpose
//! Verify the write path task 563 implemented — `Entry::to_json_line()`'s real
//! JSON serialization and `Session::append_entry()`'s real file-append — actually
//! produces the documented round-trip: write an entry, read it back through the
//! crate's real reader (`Session::entries()` → `Entry::from_json_line()`), get an
//! equal `Entry`. Before task 563, `to_json_line()` was a hardcoded stub that
//! always returned `Err`, so `append_entry()` always failed too.
//!
//! ## Coverage
//! - A user entry with a `Text` content block round-trips every field
//! - An assistant entry with `Thinking`, `ToolUse`, `ToolResult` and `Text`
//!   blocks round-trips every field, including `requestId`, which lives at the
//!   top level of the JSON object, not nested under `message`
//! - `ContentBlock::Other` (an unmodelled block `type`) round-trips its `kind`
//! - Multibyte Unicode (accented Latin, CJK, an emoji outside the BMP) and
//!   embedded `\n`/`\t`/`"`/`\` all round-trip through the new JSON escaper
//!   without corrupting the one-line-per-entry JSONL invariant
//! - 3 sequential `append_entry()` calls leave the file with all 3 entries, in
//!   order — append-only, not overwrite-on-write
//!
//! ## Validation Strategy
//! Construct a real `Entry` in memory, `append_entry()` it to a real temp-file
//! `Session`, then read back via `Session::entries()` — the crate's real,
//! existing reader, never a parallel test-only parser. Assert field-for-field
//! equality (`Entry`/`ContentBlock` have no `PartialEq`, so comparison is by
//! explicit field assertions, matching this crate's existing test style in
//! `src/entry.rs`'s own inline test module).
//!
//! ## Related Requirements
//! `task/claude_storage_core/verified/563_append_only_write_path.md` — Acceptance
//! Criteria M1 (round-trip equality), M2 (`ContentBlock::Other`), M3 (3 sequential
//! writes, in order); Anti-faking checks AF2 (real reader) and AF3 (append, not
//! overwrite).

use claude_storage_core::{ Entry, EntryType, MessageContent, UserMessage, AssistantMessage, ContentBlock, Session, parse_json };
use std::path::PathBuf;

fn user_entry( uuid : &str, content : Vec< ContentBlock > ) -> Entry
{
  Entry
  {
    uuid : uuid.to_string(),
    parent_uuid : None,
    timestamp : "2026-12-12T00:00:00.000Z".to_string(),
    entry_type : EntryType::User,
    cwd : PathBuf::from( "/tmp/project" ),
    session_id : "session-1".to_string(),
    version : "2.0.31".to_string(),
    git_branch : Some( "main".to_string() ),
    user_type : "external".to_string(),
    is_sidechain : false,
    message : MessageContent::User( UserMessage { content, thinking_metadata : None } ),
  }
}

fn assistant_entry( uuid : &str, content : Vec< ContentBlock > ) -> Entry
{
  Entry
  {
    uuid : uuid.to_string(),
    parent_uuid : Some( "parent-uuid".to_string() ),
    timestamp : "2026-12-12T00:00:01.000Z".to_string(),
    entry_type : EntryType::Assistant,
    cwd : PathBuf::from( "/tmp/project" ),
    session_id : "session-1".to_string(),
    version : "2.0.31".to_string(),
    git_branch : None,
    user_type : "external".to_string(),
    is_sidechain : false,
    message : MessageContent::Assistant( AssistantMessage
    {
      model : "claude-sonnet-5".to_string(),
      message_id : "msg_01".to_string(),
      content,
      stop_reason : Some( "end_turn".to_string() ),
      stop_sequence : None,
      request_id : "req_01".to_string(),
    } ),
  }
}

fn assert_content_blocks_equal( original : &[ ContentBlock ], round_tripped : &[ ContentBlock ] )
{
  assert_eq!( original.len(), round_tripped.len(), "content block count must round-trip" );
  for ( o, r ) in original.iter().zip( round_tripped.iter() )
  {
    match ( o, r )
    {
      ( ContentBlock::Text { text : ot }, ContentBlock::Text { text : rt } ) => assert_eq!( ot, rt ),
      (
        ContentBlock::Thinking { thinking : ot, signature : os },
        ContentBlock::Thinking { thinking : rt, signature : rs },
      ) =>
      {
        assert_eq!( ot, rt );
        assert_eq!( os, rs );
      }
      (
        ContentBlock::ToolUse { id : oid, name : on, input : oi },
        ContentBlock::ToolUse { id : rid, name : rn, input : ri },
      ) =>
      {
        assert_eq!( oid, rid );
        assert_eq!( on, rn );
        assert_eq!( oi, ri );
      }
      (
        ContentBlock::ToolResult { tool_use_id : oid, content : oc, is_error : oe },
        ContentBlock::ToolResult { tool_use_id : rid, content : rc, is_error : re },
      ) =>
      {
        assert_eq!( oid, rid );
        assert_eq!( oc, rc );
        assert_eq!( oe, re );
      }
      ( ContentBlock::Other { kind : ok }, ContentBlock::Other { kind : rk } ) => assert_eq!( ok, rk ),
      ( o, r ) => panic!( "content block variant mismatch: {o:?} vs {r:?}" ),
    }
  }
}

fn assert_entries_equal( original : &Entry, round_tripped : &Entry )
{
  assert_eq!( original.uuid, round_tripped.uuid );
  assert_eq!( original.parent_uuid, round_tripped.parent_uuid );
  assert_eq!( original.timestamp, round_tripped.timestamp );
  assert_eq!( original.entry_type, round_tripped.entry_type );
  assert_eq!( original.cwd, round_tripped.cwd );
  assert_eq!( original.session_id, round_tripped.session_id );
  assert_eq!( original.version, round_tripped.version );
  assert_eq!( original.git_branch, round_tripped.git_branch );
  assert_eq!( original.user_type, round_tripped.user_type );
  assert_eq!( original.is_sidechain, round_tripped.is_sidechain );

  match ( &original.message, &round_tripped.message )
  {
    ( MessageContent::User( o ), MessageContent::User( r ) ) =>
    {
      assert_content_blocks_equal( &o.content, &r.content );
      assert_eq!( o.thinking_metadata.is_some(), r.thinking_metadata.is_some() );
      if let ( Some( ot ), Some( rt ) ) = ( &o.thinking_metadata, &r.thinking_metadata )
      {
        assert_eq!( ot.level, rt.level );
        assert_eq!( ot.disabled, rt.disabled );
      }
    }
    ( MessageContent::Assistant( o ), MessageContent::Assistant( r ) ) =>
    {
      assert_eq!( o.model, r.model );
      assert_eq!( o.message_id, r.message_id );
      assert_content_blocks_equal( &o.content, &r.content );
      assert_eq!( o.stop_reason, r.stop_reason );
      assert_eq!( o.stop_sequence, r.stop_sequence );
      assert_eq!( o.request_id, r.request_id );
    }
    ( o, r ) => panic!( "message variant mismatch: {o:?} vs {r:?}" ),
  }
}

#[ test ]
fn append_entry_round_trips_user_text_entry()
{
  let dir = tempfile::TempDir::new().expect( "temp dir" );
  let path = dir.path().join( "session.jsonl" );
  let mut session = Session::new( "session-1", path );

  let original = user_entry( "u1", vec![ ContentBlock::Text { text : "Hello, Claude".to_string() } ] );
  session.append_entry( &original ).expect( "append_entry must succeed" );

  let entries = session.entries().expect( "entries() must succeed" );
  assert_eq!( entries.len(), 1 );
  assert_entries_equal( &original, &entries[ 0 ] );
}

#[ test ]
fn append_entry_round_trips_assistant_entry_with_all_block_kinds()
{
  let dir = tempfile::TempDir::new().expect( "temp dir" );
  let path = dir.path().join( "session.jsonl" );
  let mut session = Session::new( "session-1", path );

  let original = assistant_entry( "a1", vec!
  [
    ContentBlock::Thinking { thinking : "Let me think".to_string(), signature : "sig-abc".to_string() },
    ContentBlock::ToolUse
    {
      id : "toolu_01".to_string(),
      name : "Read".to_string(),
      input : parse_json( r#"{"file_path":"/tmp/x.txt"}"# ).expect( "input json must parse" ),
    },
    ContentBlock::ToolResult { tool_use_id : "toolu_01".to_string(), content : "file contents".to_string(), is_error : false },
    ContentBlock::Text { text : "Done".to_string() },
  ] );
  session.append_entry( &original ).expect( "append_entry must succeed" );

  let entries = session.entries().expect( "entries() must succeed" );
  assert_eq!( entries.len(), 1 );
  assert_entries_equal( &original, &entries[ 0 ] );
}

#[ test ]
fn append_entry_round_trips_content_block_other()
{
  let dir = tempfile::TempDir::new().expect( "temp dir" );
  let path = dir.path().join( "session.jsonl" );
  let mut session = Session::new( "session-1", path );

  let original = user_entry( "u2", vec!
  [
    ContentBlock::Other { kind : "image".to_string() },
    ContentBlock::Text { text : "caption".to_string() },
  ] );
  session.append_entry( &original ).expect( "append_entry must succeed" );

  let entries = session.entries().expect( "entries() must succeed" );
  assert_eq!( entries.len(), 1 );
  assert_entries_equal( &original, &entries[ 0 ] );
}

#[ test ]
fn append_entry_round_trips_multibyte_and_control_chars_in_text()
{
  let dir = tempfile::TempDir::new().expect( "temp dir" );
  let path = dir.path().join( "session.jsonl" );
  let mut session = Session::new( "session-1", path );

  let text = "caf\u{00e9} \u{65e5}\u{672c}\u{8a9e} \u{1f600}\nline two\twith-tab \"quoted\" back\\slash";
  let original = user_entry( "u3", vec![ ContentBlock::Text { text : text.to_string() } ] );
  session.append_entry( &original ).expect( "append_entry must succeed" );

  let entries = session.entries().expect( "entries() must succeed" );
  assert_eq!( entries.len(), 1 );
  assert_entries_equal( &original, &entries[ 0 ] );
}

#[ test ]
fn append_entry_is_append_only_not_overwrite()
{
  let dir = tempfile::TempDir::new().expect( "temp dir" );
  let path = dir.path().join( "session.jsonl" );
  let mut session = Session::new( "session-1", path );

  let e1 = user_entry( "u1", vec![ ContentBlock::Text { text : "first".to_string() } ] );
  let e2 = user_entry( "u2", vec![ ContentBlock::Text { text : "second".to_string() } ] );
  let e3 = user_entry( "u3", vec![ ContentBlock::Text { text : "third".to_string() } ] );

  session.append_entry( &e1 ).expect( "append 1 must succeed" );
  session.append_entry( &e2 ).expect( "append 2 must succeed" );
  session.append_entry( &e3 ).expect( "append 3 must succeed" );

  let entries = session.entries().expect( "entries() must succeed" );
  assert_eq!( entries.len(), 3, "all 3 writes must be present — append, not overwrite" );
  assert_eq!( entries[ 0 ].uuid, "u1" );
  assert_eq!( entries[ 1 ].uuid, "u2" );
  assert_eq!( entries[ 2 ].uuid, "u3" );
  assert_entries_equal( &e1, &entries[ 0 ] );
  assert_entries_equal( &e2, &entries[ 1 ] );
  assert_entries_equal( &e3, &entries[ 2 ] );
}
