//! Task 563: `Entry::to_json_line()` / `Session::append_entry()` round-trip coverage
//!
//! Proves the append-only write path (open-append-write-flush, real JSON
//! serialization) reproduces every field the real reader (`Entry::from_json_line`
//! via `Session::entries()`) parses, including the `ContentBlock::Other` variant and
//! multi-write append-only ordering.

use std::collections::HashMap;
use std::path::PathBuf;
use tempfile::TempDir;
use claude_storage_core::
{
  Session, Entry, EntryType, MessageContent, UserMessage, AssistantMessage,
  ContentBlock, ThinkingMetadata, JsonValue,
};

/// Build a representative user entry exercising text, a tool result, and thinking metadata
fn sample_user_entry() -> Entry
{
  Entry
  {
    uuid : "u-1".to_string(),
    parent_uuid : Some( "u-0".to_string() ),
    timestamp : "2026-01-01T00:00:00.000Z".to_string(),
    entry_type : EntryType::User,
    cwd : PathBuf::from( "/home/tester/project" ),
    session_id : "sess-1".to_string(),
    version : "2.1.0".to_string(),
    git_branch : Some( "main".to_string() ),
    user_type : "external".to_string(),
    is_sidechain : false,
    message : MessageContent::User( UserMessage
    {
      content : vec!
      [
        ContentBlock::Text { text : "please check this".to_string() },
        ContentBlock::ToolResult
        {
          tool_use_id : "toolu_01".to_string(),
          content : "ok, done".to_string(),
          is_error : false,
        },
      ],
      thinking_metadata : Some( ThinkingMetadata::new( "high".to_string(), false ) ),
    }),
  }
}

/// Build a representative assistant entry exercising thinking, `tool_use` (with nested
/// `JsonValue` input: string, number, array, bool, null), and text
fn sample_assistant_entry() -> Entry
{
  let mut input = HashMap::new();
  input.insert( "path".to_string(), JsonValue::String( "/tmp/x".to_string() ) );
  input.insert( "count".to_string(), JsonValue::Number( 3.0 ) );
  input.insert( "nested".to_string(), JsonValue::Array( vec![ JsonValue::Bool( true ), JsonValue::Null ] ) );

  Entry
  {
    uuid : "a-1".to_string(),
    parent_uuid : Some( "u-1".to_string() ),
    timestamp : "2026-01-01T00:00:01.000Z".to_string(),
    entry_type : EntryType::Assistant,
    cwd : PathBuf::from( "/home/tester/project" ),
    session_id : "sess-1".to_string(),
    version : "2.1.0".to_string(),
    git_branch : Some( "main".to_string() ),
    user_type : "external".to_string(),
    is_sidechain : false,
    message : MessageContent::Assistant( AssistantMessage
    {
      model : "claude-test-model".to_string(),
      message_id : "msg-1".to_string(),
      content : vec!
      [
        ContentBlock::Thinking { thinking : "pondering...".to_string(), signature : "sig-xyz".to_string() },
        ContentBlock::ToolUse { id : "toolu_01".to_string(), name : "Read".to_string(), input : JsonValue::Object( input ) },
        ContentBlock::Text { text : "here is the answer".to_string() },
      ],
      stop_reason : Some( "end_turn".to_string() ),
      stop_sequence : None,
      request_id : "req-1".to_string(),
    }),
  }
}

/// Assert two content-block slices are field-for-field identical, in order
fn assert_content_blocks_equal( actual : &[ ContentBlock ], expected : &[ ContentBlock ] )
{
  assert_eq!( actual.len(), expected.len(), "content block count mismatch" );

  for ( a, e ) in actual.iter().zip( expected.iter() )
  {
    match ( a, e )
    {
      ( ContentBlock::Text { text : at }, ContentBlock::Text { text : et } ) => assert_eq!( at, et ),
      (
        ContentBlock::Thinking { thinking : ath, signature : asig },
        ContentBlock::Thinking { thinking : eth, signature : esig }
      ) =>
      {
        assert_eq!( ath, eth );
        assert_eq!( asig, esig );
      }
      (
        ContentBlock::ToolUse { id : aid, name : aname, input : ain },
        ContentBlock::ToolUse { id : eid, name : ename, input : ein }
      ) =>
      {
        assert_eq!( aid, eid );
        assert_eq!( aname, ename );
        assert_eq!( ain, ein, "tool_use input must round-trip exactly" );
      }
      (
        ContentBlock::ToolResult { tool_use_id : aid, content : ac, is_error : ae },
        ContentBlock::ToolResult { tool_use_id : eid, content : ec, is_error : ee }
      ) =>
      {
        assert_eq!( aid, eid );
        assert_eq!( ac, ec );
        assert_eq!( ae, ee );
      }
      ( ContentBlock::Other { kind : ak }, ContentBlock::Other { kind : ek } ) => assert_eq!( ak, ek ),
      _ => panic!( "content block variant mismatch: {a:?} vs {e:?}" ),
    }
  }
}

/// Assert two entries are field-for-field identical (`Entry` has no `PartialEq`)
fn assert_entries_equal( actual : &Entry, expected : &Entry )
{
  assert_eq!( actual.uuid, expected.uuid );
  assert_eq!( actual.parent_uuid, expected.parent_uuid );
  assert_eq!( actual.timestamp, expected.timestamp );
  assert_eq!( actual.entry_type(), expected.entry_type() );
  assert_eq!( actual.cwd, expected.cwd );
  assert_eq!( actual.session_id, expected.session_id );
  assert_eq!( actual.version, expected.version );
  assert_eq!( actual.git_branch, expected.git_branch );
  assert_eq!( actual.user_type, expected.user_type );
  assert_eq!( actual.is_sidechain, expected.is_sidechain );

  match ( &actual.message, &expected.message )
  {
    ( MessageContent::User( a ), MessageContent::User( e ) ) =>
    {
      assert_content_blocks_equal( &a.content, &e.content );

      match ( &a.thinking_metadata, &e.thinking_metadata )
      {
        ( Some( am ), Some( em ) ) =>
        {
          assert_eq!( am.level, em.level );
          assert_eq!( am.disabled, em.disabled );
        }
        ( None, None ) => {}
        _ => panic!( "thinking_metadata presence mismatch" ),
      }
    }
    ( MessageContent::Assistant( a ), MessageContent::Assistant( e ) ) =>
    {
      assert_eq!( a.model, e.model );
      assert_eq!( a.message_id, e.message_id );
      assert_content_blocks_equal( &a.content, &e.content );
      assert_eq!( a.stop_reason, e.stop_reason );
      assert_eq!( a.stop_sequence, e.stop_sequence );
      assert_eq!( a.request_id, e.request_id );
    }
    _ => panic!( "message role mismatch between actual and expected" ),
  }
}

/// Test `Entry::to_json_line()` / `Session::append_entry()` full field round-trip
///
/// ## Purpose
/// Task 563's core claim is that the append-only write path reproduces every field the
/// real reader parses. This proves it for both message roles in one session file.
///
/// ## Coverage
/// User entry (text + `tool_result` + `thinkingMetadata`) and assistant entry (thinking +
/// `tool_use` with nested `JsonValue` input of every scalar/collection kind + text),
/// written via `append_entry` and read back via the crate's real `Session::entries()`.
///
/// ## Validation Strategy
/// Field-for-field equality (`Entry` has no `PartialEq`) via `assert_entries_equal`,
/// including `JsonValue` structural equality for `tool_use.input`.
///
/// ## Related Requirements
/// Task 563 Acceptance Criteria — round-trip via the real reader; Measurement M1.
#[test]
fn append_entry_round_trip_preserves_user_and_assistant_fields()
{
  let temp = TempDir::new().expect( "temp dir" );
  let path = temp.path().join( "s1.jsonl" );
  let mut session = Session::new( "sess-1", path );

  let user_entry = sample_user_entry();
  let assistant_entry = sample_assistant_entry();

  session.append_entry( &user_entry ).expect( "append user entry" );
  session.append_entry( &assistant_entry ).expect( "append assistant entry" );

  session.reload().expect( "reload session" );
  let entries = session.entries().expect( "read back entries" );

  assert_eq!( entries.len(), 2, "both entries must round-trip" );
  assert_entries_equal( &entries[ 0 ], &user_entry );
  assert_entries_equal( &entries[ 1 ], &assistant_entry );
}

/// Test `ContentBlock::Other` round-trips through `append_entry`/`entries()`
///
/// ## Purpose
/// `Other` is the one variant that deliberately discards everything but `type` — a
/// dedicated test proves that lossy-by-design shape still round-trips its `kind`
/// exactly, rather than being silently dropped or corrupted by the new serializer.
///
/// ## Coverage
/// A user entry whose sole content block is `ContentBlock::Other { kind: "image" }`.
///
/// ## Validation Strategy
/// Write via `append_entry`, reload, assert the single parsed-back block is
/// `Other { kind: "image" }`.
///
/// ## Related Requirements
/// Task 563 Acceptance Criteria — "`ContentBlock::Other` round-trips correctly
/// (dedicated test, not an incidental case)"; Measurement M2.
#[test]
fn append_entry_round_trip_preserves_other_content_block()
{
  let temp = TempDir::new().expect( "temp dir" );
  let path = temp.path().join( "s2.jsonl" );
  let mut session = Session::new( "sess-2", path );

  let mut entry = sample_user_entry();
  entry.message = MessageContent::User( UserMessage
  {
    content : vec![ ContentBlock::Other { kind : "image".to_string() } ],
    thinking_metadata : None,
  });

  session.append_entry( &entry ).expect( "append entry with Other block" );
  session.reload().expect( "reload" );

  let entries = session.entries().expect( "read back" );
  assert_eq!( entries.len(), 1 );
  assert!
  (
    matches!( &entries[ 0 ].content_blocks()[ 0 ], ContentBlock::Other { kind } if kind == "image" ),
    "ContentBlock::Other must round-trip its kind exactly"
  );
}

/// Test 3 sequential `append_entry` calls preserve order and never overwrite
///
/// ## Purpose
/// Proves the write path is genuinely append-only — an overwrite-instead-of-append
/// implementation would leave only the last entry; a buggy ordering would scramble it.
///
/// ## Coverage
/// 3 distinct entries appended one at a time to the same session file.
///
/// ## Validation Strategy
/// Read back exactly 3 entries, in the same order they were written, by `uuid` and by
/// content text.
///
/// ## Related Requirements
/// Task 563 Acceptance Criteria — "Append-only behavior verified with 3+ sequential
/// writes"; Measurement M3; Anti-faking check AF3.
#[test]
fn append_entry_three_sequential_writes_preserve_order_not_overwrite()
{
  let temp = TempDir::new().expect( "temp dir" );
  let path = temp.path().join( "s3.jsonl" );
  let mut session = Session::new( "sess-3", path );

  for i in 0..3
  {
    let mut entry = sample_user_entry();
    entry.uuid = format!( "u-{i}" );
    entry.message = MessageContent::User( UserMessage
    {
      content : vec![ ContentBlock::Text { text : format!( "message number {i}" ) } ],
      thinking_metadata : None,
    });
    session.append_entry( &entry ).expect( "append sequential entry" );
  }

  session.reload().expect( "reload" );
  let entries = session.entries().expect( "read back" );

  assert_eq!( entries.len(), 3, "all 3 writes must be present — not overwritten" );
  assert_eq!( entries[ 0 ].uuid, "u-0" );
  assert_eq!( entries[ 1 ].uuid, "u-1" );
  assert_eq!( entries[ 2 ].uuid, "u-2" );
  assert_eq!( entries[ 0 ].content_text(), "message number 0" );
  assert_eq!( entries[ 1 ].content_text(), "message number 1" );
  assert_eq!( entries[ 2 ].content_text(), "message number 2" );
}
