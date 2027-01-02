//! `FieldSelector` — attribute-projection selector for the `fields::` parameter of
//! `.project.show`, `.session.show`, and `.session.tail`, plus the shared per-entry
//! rendering it drives.
//!
//! See `docs/cli/type/15_field_selector.md` for the canonical spec this
//! implementation follows byte-exact (constants, constraints, error strings).
//! Rendering lives here (rather than in `show.rs`, the first consumer) so
//! `tail.rs` can share it without reaching into a sibling command module's
//! internals — both depend on this shared module, never on each other.
// BUG-650 — projected values print control characters as visible escapes

use core::fmt::Write as FmtWrite;
use super::color;
use super::format::{ push_escaped_control, visible_controls };

/// Canonical field vocabulary, in canonical order (18 names).
pub const CANONICAL_FIELDS : [ &str; 18 ] =
[
  "uuid", "parent_uuid", "timestamp", "entry_type", "cwd", "session_id",
  "version", "git_branch", "user_type", "is_sidechain", "content",
  "thinking_level", "thinking_disabled",
  "model", "message_id", "stop_reason", "stop_sequence", "request_id",
];

/// Attribute-projection selector — a validated list of field names, or the
/// special `all` token expanding to the full canonical vocabulary.
#[ derive( Debug, Clone ) ]
pub struct FieldSelector
{
  names : Vec< String >,
}

impl FieldSelector
{
  /// Parse a comma-separated `fields::` value into a validated selector.
  ///
  /// # Errors
  ///
  /// Returns an error string for: empty input, an unknown field token, or
  /// `all` combined with any other token.
  #[ inline ]
  pub fn parse( value : &str ) -> core::result::Result< Self, String >
  {
    if value.trim().is_empty()
    {
      return Err( "fields must be non-empty".to_string() );
    }

    let tokens : Vec< String > = value.split( ',' ).map( | t | t.trim().to_lowercase() ).collect();

    if tokens.iter().any( | t | t == "all" )
    {
      if tokens.len() > 1
      {
        return Err( "'all' cannot be combined with other fields".to_string() );
      }
      return Ok( Self
      {
        names : CANONICAL_FIELDS.iter().map( | s | ( *s ).to_string() ).collect(),
      });
    }

    let mut names : Vec< String > = Vec::new();
    for token in tokens
    {
      if !CANONICAL_FIELDS.contains( &token.as_str() )
      {
        return Err( format!( "unknown field '{token}' — valid fields: {}, or all", CANONICAL_FIELDS.join( ", " ) ) );
      }
      if !names.contains( &token )
      {
        names.push( token );
      }
    }

    Ok( Self { names } )
  }

  /// Canonical field names, in request order (or full-vocabulary order when `all` was given).
  #[ inline ]
  #[ must_use ]
  pub fn fields( &self ) -> Vec< &str >
  {
    self.names.iter().map( std::string::String::as_str ).collect()
  }
}

/// Render one entry as an explicit field-by-field block — one
/// `field · value` line per requested attribute, in request order — instead
/// of chat-log formatting. `pos` is the entry's 1-based display position
/// within the caller's in-scope set (e.g. survives `.session.show`'s `index::`
/// narrowing, or is the entry's true global session position when called
/// from `.session.tail`'s per-turn rendering). See `docs/cli/type/15_field_selector.md`.
#[ inline ]
#[ must_use ]
pub fn format_entry_fields( pos : usize, entry : &claude_storage_core::Entry, selector : &FieldSelector ) -> String
{
  let role_label = color::role( &format!( "{:?}", entry.entry_type ) );
  let mut out = format!( "{pos}. {role_label}" );
  for field in selector.fields()
  {
    if field == "content"
    {
      push_content_field( &mut out, entry );
    }
    else
    {
      let value = visible_controls( &field_value( entry, field ) );
      write!( out, "\n{} · {value}", color::field_name( field ) ).unwrap();
    }
  }
  out
}

/// Helper: Resolve one canonical field name (other than `content`, handled
/// separately by `push_content_field`) to its value for `entry`, as stored —
/// the caller spells control characters out (`visible_controls`).
/// Cross-role gaps (an assistant-only field on a `user` entry, or vice
/// versa) render as `—` rather than erroring — see EC-11/EC-13.
fn field_value( entry : &claude_storage_core::Entry, field : &str ) -> String
{
  match field
  {
    "uuid" => entry.uuid.clone(),
    "parent_uuid" => entry.parent_uuid.clone().unwrap_or_else( || "—".to_string() ),
    "timestamp" => entry.timestamp.clone(),
    "entry_type" => format!( "{:?}", entry.entry_type ),
    "cwd" => entry.cwd.display().to_string(),
    "session_id" => entry.session_id.clone(),
    "version" => entry.version.clone(),
    "git_branch" => entry.git_branch.clone().unwrap_or_else( || "—".to_string() ),
    "user_type" => entry.user_type.clone(),
    "is_sidechain" => entry.is_sidechain.to_string(),
    "thinking_level" | "thinking_disabled" => user_only_field_value( entry, field ),
    "model" | "message_id" | "stop_reason" | "stop_sequence" | "request_id" => assistant_only_field_value( entry, field ),
    _ => unreachable!( "content is handled by push_content_field; FieldSelector only yields canonical names otherwise" ),
  }
}

/// Helper: Resolve `thinking_level`/`thinking_disabled` — present only on a
/// `user` entry with `thinking_metadata` set; `—` otherwise (an `assistant`
/// entry, or a `user` entry with no `thinking_metadata`). See EC-13.
fn user_only_field_value( entry : &claude_storage_core::Entry, field : &str ) -> String
{
  let claude_storage_core::MessageContent::User( user_msg ) = &entry.message else { return "—".to_string(); };
  let Some( tm ) = &user_msg.thinking_metadata else { return "—".to_string(); };
  match field
  {
    "thinking_level" => tm.level.clone(),
    _ => tm.disabled.to_string(),
  }
}

/// Helper: Resolve `model`/`message_id`/`stop_reason`/`stop_sequence`/
/// `request_id` — present only on an `assistant` entry; `—` on a `user`
/// entry. See EC-11.
fn assistant_only_field_value( entry : &claude_storage_core::Entry, field : &str ) -> String
{
  let claude_storage_core::MessageContent::Assistant( msg ) = &entry.message else { return "—".to_string(); };
  match field
  {
    "model" => msg.model.clone(),
    "message_id" => msg.message_id.clone(),
    "stop_reason" => msg.stop_reason.clone().unwrap_or_else( || "—".to_string() ),
    "stop_sequence" => msg.stop_sequence.clone().unwrap_or_else( || "—".to_string() ),
    _ => msg.request_id.clone(),
  }
}

/// Helper: Expand the `content` field into one line per content-block
/// sub-field on an `assistant` entry (text/thinking/tool-use/tool-result —
/// see `docs/cli/type/15_field_selector.md`'s `content` entry), or a single
/// `content · {text}` line on a `user` entry (plain message text).
///
/// A `user` entry also carries content blocks since tool-result turns are
/// array-form, but its documented rendering stays one flattened line — the
/// per-block sub-field expansion is an `assistant`-entry contract.
///
/// Every value prints through `visible_controls`: a control character is
/// spelled out as a visible escape, never dropped and never printed raw.
fn push_content_field( out : &mut String, entry : &claude_storage_core::Entry )
{
  use claude_storage_core::{ MessageContent, ContentBlock };

  // Fix(BUG-650): each content value is written through `visible_controls`.
  // Root cause: text, thinking, tool names and result bodies were `write!`-ed
  //   as stored, so their escape sequences and carriage returns reached the
  //   terminal; only the tool input, re-serialised as JSON, was escaped.
  // Pitfall: this view shows what an attribute holds, so the chat views' fix of
  //   settling and dropping controls would misreport the value here.
  let mut field = | name : &str, value : &str |
  {
    write!( out, "\n{} · {}", color::field_name( name ), visible_controls( value ) ).unwrap();
  };

  match &entry.message
  {
    MessageContent::User( msg ) => field( "content", &msg.text() ),
    MessageContent::Assistant( msg ) =>
    {
      for block in &msg.content
      {
        match block
        {
          ContentBlock::Text { text } => field( "content.text", text ),
          ContentBlock::Thinking { thinking, signature } =>
          {
            field( "content.thinking", thinking );
            field( "content.thinking.signature", signature );
          }
          ContentBlock::ToolUse { id, name, input } =>
          {
            field( "content.tool_use.id", id );
            field( "content.tool_use.name", name );
            field( "content.tool_use.input", &format_json_value( input ) );
          }
          ContentBlock::ToolResult { tool_use_id, content, is_error } =>
          {
            field( "content.tool_result.tool_use_id", tool_use_id );
            field( "content.tool_result.content", content );
            field( "content.tool_result.is_error", &is_error.to_string() );
          }
          ContentBlock::Other { kind } => field( "content.other.type", kind ),
        }
      }
    }
  }
}

/// Helper: Render a parsed `JsonValue` back to compact JSON text — object
/// keys sorted for deterministic output, since `JsonValue::Object` is a
/// `HashMap` with no stable iteration order of its own. Used in place of
/// `{:?}` so `content.tool_use.input` prints valid JSON instead of Rust's
/// internal `Object({"path": String("...")})` debug representation. Written
/// locally rather than depending on `serde_json` — this crate deliberately
/// has no `serde_json` dependency (see `src/cli/projects.rs`).
fn format_json_value( value : &claude_storage_core::JsonValue ) -> String
{
  use claude_storage_core::JsonValue;

  match value
  {
    JsonValue::Null => "null".to_string(),
    JsonValue::Bool( b ) => b.to_string(),
    JsonValue::Number( n ) => n.to_string(),
    JsonValue::String( s ) => format_json_string( s ),
    JsonValue::Array( items ) =>
    {
      let rendered : Vec< String > = items.iter().map( format_json_value ).collect();
      format!( "[{}]", rendered.join( "," ) )
    }
    JsonValue::Object( obj ) =>
    {
      let mut keys : Vec< &String > = obj.keys().collect();
      keys.sort();
      let rendered : Vec< String > = keys.iter()
        .map( | k | format!( "{}:{}", format_json_string( k ), format_json_value( &obj[ *k ] ) ) )
        .collect();
      format!( "{{{}}}", rendered.join( "," ) )
    }
  }
}

/// Helper: JSON-escape and quote a string literal for `format_json_value`.
///
/// Control characters take the escapes `visible_controls` uses
/// (`push_escaped_control`), `DEL` and C1 included — valid JSON either way, and
/// none of them reaches the terminal raw.
fn format_json_string( s : &str ) -> String
{
  let mut out = String::with_capacity( s.len() + 2 );
  out.push( '"' );
  for c in s.chars()
  {
    match c
    {
      '"' => out.push_str( "\\\"" ),
      '\\' => out.push_str( "\\\\" ),
      c => push_escaped_control( &mut out, c ),
    }
  }
  out.push( '"' );
  out
}
