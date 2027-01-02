//! Shared text formatting utilities for CLI output.
// BUG-650 — transcript text is neutralised before it reaches the terminal
// BUG-651 — layout is measured in display columns, not characters

use core::fmt::Write as FmtWrite;
use super::color;
use chrono::{ DateTime, Local, Utc };
use claude_storage_core::{ ContentBlock, JsonValue };

/// Tool-input keys surfaced beside a tool name, most-specific first.
///
/// Chosen from the actual key distribution of the local store: `command` covers
/// `Bash`, `file_path` covers `Read`/`Edit`/`Write`, `pattern` covers
/// `Grep`/`Glob`, and the tail covers the task/agent/web tools. The first key
/// present on a block wins, so `pattern` precedes `path` to keep `Grep` showing
/// what it searched for rather than where.
///
/// The trailing four are the task-tool tail, appended after a survey of the
/// local store found 5.1% of tool calls rendering as a bare `⚙ Name`, 87% of
/// them `TaskUpdate`. `status` precedes `taskId` because `⚙ TaskUpdate ·
/// completed` says what happened and `⚙ TaskUpdate · 42` does not. What stays
/// bare is what has no string worth showing: `TaskList` takes no input at all,
/// and `TodoWrite`/`AskUserQuestion` carry only structured arrays.
const TOOL_SUMMARY_KEYS : [ &str; 15 ] =
[
  "command", "file_path", "notebook_path", "pattern", "path",
  "query", "url", "skill", "subject", "description", "prompt",
  "status", "recipient", "taskId", "task_id",
];

/// Longest tool-input summary rendered beside a tool name, in display columns.
const TOOL_SUMMARY_MAX : usize = 64;

/// Nominal rendering width for `.session.tail`'s rule lines and right-aligned
/// annotations, in display columns (see [`display_width`]).
///
/// Fixed rather than probed from the terminal: this crate has no terminal-size
/// dependency, and a fixed width keeps piped output byte-identical to what a
/// terminal shows, which is what the integration tests assert against.
pub( super ) const RULE_WIDTH : usize = 76;

/// What a tool call returned, folded onto the `⚙` line that invoked it.
pub( super ) struct ToolResultSummary< 'a >
{
  /// Number of lines in the result body
  pub lines : usize,
  /// Whether the tool reported failure
  pub is_error : bool,
  /// The result body as stored, for `show_results::1` to print beneath its call
  pub content : &'a str,
}

impl ToolResultSummary< '_ >
{
  /// The `↳ …` annotation shown at the right edge of a tool-use line.
  pub( super ) fn label( &self ) -> String
  {
    if self.is_error
    {
      return "↳ error".to_string();
    }

    match self.lines
    {
      0 => "↳ empty".to_string(),
      1 => "↳ 1 line".to_string(),
      n => format!( "↳ {n} lines" ),
    }
  }
}

/// Tool results keyed by the `tool_use` id they answer.
pub( super ) type ToolResults< 'a > = std::collections::HashMap< String, ToolResultSummary< 'a > >;

/// Format entry content for display
///
/// ## Behavior
///
/// - Extracts actual message content from Entry
/// - Formats as readable chat log entry
/// - Supports text, thinking, tool use blocks
/// - Optional truncation for long messages
///
/// ## Format
///
/// ```text
/// 2025-12-02 09:57 · User:
/// message content here
///
/// 2025-12-02 09:58 · Assistant:
/// response content here
/// ```
///
/// ## Examples
///
/// ```text
/// let entry = session.entries()[0];
/// let formatted = format_entry_content( &entry, None );
/// // Output: "2025-12-02 09:57 · User:\nHello, Claude!"
/// ```
pub( super ) fn format_entry_content( entry : &claude_storage_core::Entry, max_length : Option< usize > ) -> String
{
  // Format timestamp
  let timestamp = format_timestamp( &entry.timestamp );

  let role = match entry.entry_type
  {
    claude_storage_core::EntryType::User => "User",
    claude_storage_core::EntryType::Assistant => "Assistant",
  };

  let content = render_blocks( entry.content_blocks() ).join( "\n\n" );

  // Apply truncation if needed
  let content = truncate_if_needed( &content, max_length );

  // A header over a blank line is the worst outcome: it costs two lines and
  // says nothing, and the reader cannot tell an empty entry from a broken one.
  let content = if content.is_empty() { empty_body_note( entry.content_blocks() ) } else { content };

  // Format as chat log entry
  let role_label = color::role( &format!( "{role}:" ) );
  format!( "{timestamp} · {role_label}\n{content}" )
}

/// What to print in place of a body that rendered nothing.
///
/// Naming which kind of block was suppressed is what makes the gap legible.
/// The common case by far is a user entry holding only tool results, which the
/// conversation view deliberately does not print — `.session.tail` folds those onto the
/// `⚙` line of the call they answer, but `.project.show`/`.session.show` have no
/// call to fold them onto.
fn empty_body_note( blocks : &[ ContentBlock ] ) -> String
{
  let note = if blocks.is_empty()
  {
    "no content"
  }
  else if blocks.iter().all( | block | matches!( block, ContentBlock::ToolResult { .. } ) )
  {
    "tool result"
  }
  else
  {
    "nothing to display"
  };
  color::muted( &format!( "↳ {note}" ) )
}

/// Render content blocks into displayable pieces, one per meaningful block.
///
/// Blocks that carry nothing to read are dropped rather than rendered as a bare
/// label: an empty `text` or `thinking` block contributes no piece at all, and a
/// successful `tool_result` is suppressed because the conversation view shows
/// what was asked, not what came back. A `tool_use` renders its most telling
/// input value beside the tool name, so `Bash` reads as the command it ran.
pub( super ) fn render_blocks( blocks : &[ ContentBlock ] ) -> Vec< String >
{
  render_blocks_impl( blocks, None )
}

/// Render content blocks with each tool call annotated by what it returned.
///
/// Same as [`render_blocks`] except `tool_result` blocks are never rendered on
/// their own — they are folded onto the `⚙` line of the `tool_use` they answer,
/// as a right-aligned `↳ 3 lines` / `↳ error`. This is what collapses a
/// call-and-response pair into the single line a reader actually wants.
pub( super ) fn render_blocks_annotated
(
  blocks : &[ ContentBlock ],
  results : &ToolResults< '_ >,
) -> Vec< String >
{
  render_blocks_impl( blocks, Some( results ) )
}

fn render_blocks_impl( blocks : &[ ContentBlock ], results : Option< &ToolResults< '_ > > ) -> Vec< String >
{
  blocks.iter().filter_map( | block | render_block( block, results ) ).collect()
}

/// Render one content block, or `None` when it has nothing to show.
///
/// With `results`, a `tool_use` carries what its result returned as a
/// right-aligned `↳ …` label and a `tool_result` renders nothing of its own;
/// without, a failed `tool_result` prints its error. Every piece of session
/// text passes through [`terminal_safe`] first.
pub( super ) fn render_block
(
  block : &ContentBlock,
  results : Option< &ToolResults< '_ > >,
) -> Option< String >
{
  // Fix(BUG-650): every piece of session text goes through `terminal_safe` here,
  //   the one place all chat views render it — text, thinking, tool name and
  //   input, error results, unmodelled block kinds.
  // Root cause: stored text was treated as display-ready and written out as is,
  //   so escape sequences, bare `\r` and `BEL` from tool output and pasted prompts
  //   were executed by the reader's terminal.
  // Pitfall: `NO_COLOR` only governs the colour this crate adds; content brings
  //   its own escapes and needs neutralising whatever the colour setting.
  match block
  {
    ContentBlock::Text { text } => non_blank( &terminal_safe( text ) ),
    ContentBlock::Thinking { thinking, .. } =>
      non_blank( &terminal_safe( thinking ) ).map( | body | format!( "Thinking ·\n{body}" ) ),
    ContentBlock::ToolUse { id, name, input } =>
    {
      let Some( summary ) = results.and_then( | r | r.get( id ) )
      else
      {
        return Some( color::tool( &tool_use_line( name, input, RULE_WIDTH ) ) );
      };

      // Budget the headline around the annotation rather than let the two run
      // together — a tool name plus a long path exceeds the width on its own.
      let label = summary.label();
      let headline = tool_use_line( name, input, RULE_WIDTH.saturating_sub( display_width( &label ) + 2 ) );
      let gap = " ".repeat( right_gap( &headline, &label ) );
      Some( format!( "{}{gap}{}", color::tool( &headline ), color::muted( &label ) ) )
    }
    ContentBlock::ToolResult { is_error, content, .. } =>
    {
      if results.is_some()
      {
        // Folded onto the ⚙ line that invoked it
        return None;
      }
      if *is_error
      {
        Some( color::error_marker( &format!( "Tool error · {}", terminal_safe( content ) ) ) )
      }
      else
      {
        // Don't show successful tool results in conversation view
        None
      }
    }
    ContentBlock::Other { kind } => Some( format!( "⧉ {}", terminal_safe( kind ) ) ),
  }
}

/// Spaces needed to push `right` against the [`RULE_WIDTH`] edge after `left`.
///
/// Never returns less than 2, so an overlong left side degrades to a visible
/// separator instead of running the two fields together.
pub( super ) fn right_gap( left : &str, right : &str ) -> usize
{
  // Fix(BUG-651): the gap, and every budget and elision it depends on, is
  //   measured in display columns (`display_width`), not characters.
  // Root cause: `chars().count()` counts a wide character (CJK, most emoji) as
  //   one where the terminal gives it two, so each one pushed the `↳` label a
  //   column past the render width.
  // Pitfall: `chars().count()` is right for "don't split a multibyte sequence"
  //   and wrong for "fits in N columns"; the two agree only for narrow scripts.
  let used = display_width( left ) + display_width( right );
  RULE_WIDTH.saturating_sub( used ).max( 2 )
}

/// Render a `tool_use` block's one-line headline: `⚙ Bash · git status --short`.
///
/// The whole line is held to `budget` display columns, with the summary —
/// never the tool name — absorbing the loss.
pub( super ) fn tool_use_line( name : &str, input : &JsonValue, budget : usize ) -> String
{
  let name = terminal_safe( name );
  let prefix = format!( "⚙ {name} · " );
  let room = budget.saturating_sub( display_width( &prefix ) ).min( TOOL_SUMMARY_MAX );

  match tool_summary( input, room )
  {
    Some( summary ) => format!( "{prefix}{summary}" ),
    None => format!( "⚙ {name}" ),
  }
}

/// Pick the most telling string value out of a tool's input object.
///
/// Returns `None` when the input carries no string under any known key —
/// parameterless tools (`TaskList`, `AskUserQuestion`) legitimately have none.
///
/// Filesystem paths elide from the front (`…/src/cli/tail.rs`) because the
/// filename is the identifying part; everything else elides from the back,
/// where a command's or query's opening words carry the meaning.
fn tool_summary( input : &JsonValue, room : usize ) -> Option< String >
{
  const PATH_KEYS : [ &str; 3 ] = [ "file_path", "notebook_path", "path" ];

  let obj = input.as_object()?;

  let ( key, raw ) = TOOL_SUMMARY_KEYS
    .iter()
    .find_map( | key | obj.get( *key ).and_then( | v | v.as_str() ).map( | value | ( *key, value ) ) )?;

  let flattened = terminal_safe( raw ).split_whitespace().collect::< Vec< _ > >().join( " " );
  if flattened.is_empty()
  {
    return None;
  }

  // Below this there is no room for anything recognisable — drop the summary
  // rather than emit a lone ellipsis.
  if room < 8
  {
    return None;
  }

  Some
  (
    if PATH_KEYS.contains( &key )
    {
      ellipsize_start( &flattened, room )
    }
    else
    {
      ellipsize( &flattened, room )
    }
  )
}

/// Trim trailing whitespace, discarding the piece entirely when nothing is left.
fn non_blank( text : &str ) -> Option< String >
{
  let trimmed = text.trim_end();
  if trimmed.trim().is_empty() { None } else { Some( trimmed.to_string() ) }
}

/// Shorten to `max_columns` display columns, appending `…` when anything was cut.
///
/// Measured with [`display_width`], so a wide character is never split and
/// never miscounted. This crate's own colour codes in `text` are zero-width
/// and are never cut; when the cut leaves a colour open, a reset follows the
/// `…`, so no colour outlives the line.
#[ inline ]
#[ must_use ]
pub fn ellipsize( text : &str, max_columns : usize ) -> String
{
  if display_width( text ) <= max_columns
  {
    return text.to_string();
  }

  let budget = max_columns.saturating_sub( 1 );
  let mut out = String::new();
  let mut column = 0;
  let mut colour_open = false;
  let mut rest = text;

  while let Some( c ) = rest.chars().next()
  {
    if c == '\u{1b}'
    {
      let code = &rest[ ..escape_len( rest ) ];
      colour_open = !matches!( code, "\u{1b}[0m" | "\u{1b}[m" );
      out.push_str( code );
      rest = &rest[ code.len().. ];
      continue;
    }

    let width = advance( column, c );
    if column + width > budget
    {
      break;
    }
    out.push( c );
    column += width;
    rest = &rest[ c.len_utf8().. ];
  }

  out.push( '…' );
  if colour_open
  {
    out.push_str( "\u{1b}[0m" );
  }
  out
}

/// Shorten to `max_columns` display columns by dropping the *front*, prefixing `…`.
///
/// For a path, the last segments identify the file; the leading directories are
/// the part a reader can afford to lose. For plain one-line text: it carries no
/// colour codes and no tabs.
#[ inline ]
#[ must_use ]
pub fn ellipsize_start( text : &str, max_columns : usize ) -> String
{
  if display_width( text ) <= max_columns
  {
    return text.to_string();
  }

  let budget = max_columns.saturating_sub( 1 );
  let mut kept = 0;
  let mut start = text.len();

  for ( position, c ) in text.char_indices().rev()
  {
    let width = char_width( c );
    if kept + width > budget
    {
      break;
    }
    kept += width;
    start = position;
  }

  format!( "…{}", &text[ start.. ] )
}

/// Display columns `text` occupies on a terminal grid.
///
/// East Asian wide and fullwidth characters, most emoji among them, count 2;
/// combining marks, joiners and other zero-width characters 0; a tab advances
/// to the next multiple of 8, as a terminal's default tab stops do. Control
/// sequences (`ESC [ … final byte`), this crate's colour codes among them,
/// count 0.
///
/// Widths follow Unicode 15.0's East Asian Width property and general
/// categories ([`WIDE`], [`ZERO_WIDTH`]), the model `wcwidth` and `wc -L` use.
#[ inline ]
#[ must_use ]
pub fn display_width( text : &str ) -> usize
{
  let mut column = 0;
  let mut rest = text;

  while let Some( c ) = rest.chars().next()
  {
    if c == '\u{1b}'
    {
      rest = &rest[ escape_len( rest ).. ];
      continue;
    }
    column += advance( column, c );
    rest = &rest[ c.len_utf8().. ];
  }

  column
}

/// Columns `c` moves the cursor by when printed at `column`: a tab reaches the
/// next tab stop, everything else takes its [`char_width`].
fn advance( column : usize, c : char ) -> usize
{
  if c == '\t' { 8 - column % 8 } else { char_width( c ) }
}

/// Columns one character occupies: 2 wide, 0 zero-width or control, 1 otherwise.
fn char_width( c : char ) -> usize
{
  let code = u32::from( c );
  if code < 0x7F
  {
    return usize::from( code >= 0x20 );
  }
  if in_ranges( &ZERO_WIDTH, code )
  {
    0
  }
  else if in_ranges( &WIDE, code )
  {
    2
  }
  else
  {
    1
  }
}

/// Whether `code` falls inside one of the sorted, disjoint inclusive `ranges`.
fn in_ranges( ranges : &[ ( u32, u32 ) ], code : u32 ) -> bool
{
  ranges
    .binary_search_by( | &( low, high ) |
    {
      if high < code { core::cmp::Ordering::Less }
      else if low > code { core::cmp::Ordering::Greater }
      else { core::cmp::Ordering::Equal }
    })
    .is_ok()
}

/// Byte length of the control sequence `text` starts with (`text` begins with
/// `ESC`): `ESC [`, its parameter and intermediate bytes and its final byte,
/// or the lone `ESC` when no `[` follows.
fn escape_len( text : &str ) -> usize
{
  let bytes = text.as_bytes();
  if bytes.get( 1 ) != Some( &b'[' )
  {
    return 1;
  }
  bytes[ 2.. ].iter()
    .position( | byte | ( 0x40..=0x7E ).contains( byte ) )
    .map_or( bytes.len(), | offset | offset + 3 )
}

/// Neutralise session text before it reaches a terminal: keep what the terminal
/// would have shown, drop every instruction to it.
///
/// Transcript text is untrusted input. Tool output, fetched pages and pasted
/// prompts carry escape sequences, bare carriage returns and bells, and printed
/// verbatim they retitle, recolour, clear or overwrite the reader's terminal.
/// Each line is settled the way a terminal draws it:
///
/// - escape sequences are dropped whole: CSI, OSC/DCS/SOS/PM/APC strings up to
///   `BEL`, `ST` or the end of the line, nF and two-byte escapes;
/// - `\r` returns to column 0, so what follows overwrites; `ESC[K`, `ESC[1K` and
///   `ESC[2K` erase as a terminal does; backspace moves one column left;
/// - a tab is kept, and every other control character (C0, `DEL`, C1) is dropped.
///
/// Newlines are kept, so the result has exactly as many lines as `text`.
#[ inline ]
#[ must_use ]
pub fn terminal_safe( text : &str ) -> String
{
  if !text.chars().any( | c | c.is_control() && c != '\n' && c != '\t' )
  {
    return text.to_string();
  }
  text.split( '\n' ).map( settle_line ).collect::< Vec< _ > >().join( "\n" )
}

/// One line of [`terminal_safe`]: the cells a terminal would show once it had
/// executed every control in `line`.
fn settle_line( line : &str ) -> String
{
  let mut cells : Vec< char > = Vec::new();
  let mut cursor : usize = 0;
  let mut chars = line.chars().peekable();

  while let Some( c ) = chars.next()
  {
    match c
    {
      '\r' => cursor = 0,
      '\u{8}' => cursor = cursor.saturating_sub( 1 ),
      '\u{1b}' => apply_escape( &mut chars, &mut cells, cursor ),
      '\t' => put_cell( &mut cells, &mut cursor, c ),
      c if c.is_control() => {}
      c => put_cell( &mut cells, &mut cursor, c ),
    }
  }

  cells.into_iter().collect()
}

/// Write `c` at the cursor, overwriting what is there or padding up to it.
fn put_cell( cells : &mut Vec< char >, cursor : &mut usize, c : char )
{
  if *cursor < cells.len()
  {
    cells[ *cursor ] = c;
  }
  else
  {
    cells.resize( *cursor, ' ' );
    cells.push( c );
  }
  *cursor += 1;
}

/// Consume the escape sequence whose `ESC` was just read, applying the one kind
/// that changes what the line shows — erase in line (`ESC [ n K`).
///
/// A byte that can't continue the sequence ends it unconsumed, so the caller
/// handles it as ordinary input.
fn apply_escape
(
  chars : &mut core::iter::Peekable< core::str::Chars< '_ > >,
  cells : &mut Vec< char >,
  cursor : usize,
)
{
  let Some( &first ) = chars.peek() else { return };
  if !( ' '..='~' ).contains( &first )
  {
    return;
  }
  chars.next();

  match first
  {
    '[' =>
    {
      let mut parameters = String::new();
      while let Some( &c ) = chars.peek()
      {
        if !( ' '..='~' ).contains( &c )
        {
          return;
        }
        chars.next();
        if ( '@'..='~' ).contains( &c )
        {
          if c == 'K'
          {
            erase_in_line( cells, cursor, &parameters );
          }
          return;
        }
        parameters.push( c );
      }
    }
    ']' | 'P' | 'X' | '^' | '_' =>
    {
      // A control string runs to BEL or ST (`ESC \`); an ESC of any other kind
      // aborts it and starts a sequence of its own.
      while let Some( c ) = chars.next()
      {
        if c == '\u{7}'
        {
          return;
        }
        if c == '\u{1b}'
        {
          if chars.peek() == Some( &'\\' )
          {
            chars.next();
          }
          else
          {
            apply_escape( chars, cells, cursor );
          }
          return;
        }
      }
    }
    ' '..='/' =>
    {
      // nF: further intermediate bytes, then one final byte
      while let Some( &c ) = chars.peek()
      {
        if !( ' '..='~' ).contains( &c )
        {
          return;
        }
        chars.next();
        if !( ' '..='/' ).contains( &c )
        {
          return;
        }
      }
    }
    _ => {}
  }
}

/// `ESC [ n K`: erase from the cursor to the end of the line (`n` absent or 0),
/// from the start of the line through the cursor (1), or the whole line (2).
fn erase_in_line( cells : &mut Vec< char >, cursor : usize, parameters : &str )
{
  match parameters
  {
    "" | "0" => cells.truncate( cursor ),
    "1" => cells.iter_mut().take( cursor + 1 ).for_each( | cell | *cell = ' ' ),
    "2" => cells.clear(),
    _ => {}
  }
}

/// Spell every control character in `text` out as a visible escape (`\u001b`,
/// `\r`), keeping newlines and tabs as the layout they are.
///
/// For the `fields::` view, which shows what each attribute holds: dropping a
/// control character there would misreport the value, and printing it raw
/// would hand it to the terminal.
#[ inline ]
#[ must_use ]
pub fn visible_controls( text : &str ) -> String
{
  let mut out = String::with_capacity( text.len() );
  for c in text.chars()
  {
    if c == '\n' || c == '\t'
    {
      out.push( c );
    }
    else
    {
      push_escaped_control( &mut out, c );
    }
  }
  out
}

/// Push `c`, spelled as its JSON-style escape (`\n`, `\r`, `\t`, `\u001b`) when
/// it is a control character (C0, `DEL`, C1).
pub( super ) fn push_escaped_control( out : &mut String, c : char )
{
  match c
  {
    '\n' => out.push_str( "\\n" ),
    '\r' => out.push_str( "\\r" ),
    '\t' => out.push_str( "\\t" ),
    c if c.is_control() => write!( out, "\\u{:04x}", u32::from( c ) ).unwrap(),
    c => out.push( c ),
  }
}

/// Format timestamp for display, converted to the machine's local timezone.
///
/// Converts an ISO 8601 UTC timestamp to a readable local date and clock:
/// "2025-12-02T09:57:02.237Z" → "2025-12-02 04:57" (e.g. in UTC-5).
///
/// Falls back to the raw timestamp, neutralised by [`terminal_safe`], when it
/// does not parse as RFC 3339, so a malformed value stays visible rather than
/// silently rendering blank.
#[ inline ]
#[ must_use ]
pub fn format_timestamp( timestamp : &str ) -> String
{
  parse_utc( timestamp ).map_or_else
  (
    || terminal_safe( timestamp ),
    | dt | dt.with_timezone( &Local ).format( "%Y-%m-%d %H:%M" ).to_string(),
  )
}

/// Extract the wall clock from an ISO 8601 UTC timestamp, converted to the
/// machine's local timezone: `…T09:57:02.237Z` → `04:57` (e.g. in UTC-5).
///
/// Falls back to the whole timestamp, neutralised by [`terminal_safe`], when it
/// does not parse, so a malformed value stays visible rather than silently
/// rendering blank.
///
/// Fix(issue-time-not-local): previously sliced `HH:MM` straight out of the
/// raw UTC string, so the displayed clock was silently mislabeled as local
/// time while actually being UTC — correct only for readers in UTC+0.
/// Root cause: no timezone conversion was ever applied; the value looked
/// like a wall clock but was never converted off the wire format it arrived
/// in. `relative_time` below was unaffected — epoch-second subtraction is
/// timezone-agnostic by construction.
/// Pitfall: a bare `HH:MM` with no UTC/zone marker reads as local time to
/// any user — never display one without converting first.
#[ inline ]
#[ must_use ]
pub fn format_clock( timestamp : &str ) -> String
{
  parse_utc( timestamp ).map_or_else
  (
    || terminal_safe( timestamp ),
    | dt | dt.with_timezone( &Local ).format( "%H:%M" ).to_string(),
  )
}

/// Parse an ISO 8601 UTC timestamp for local-time display conversion.
///
/// Returns `None` on anything that isn't valid RFC 3339 — callers fall back
/// to the raw string rather than guess. Distinct from `epoch_seconds` below:
/// that hand-rolled parser stays UTC-only because it only ever feeds
/// timezone-agnostic epoch-second subtraction (`relative_time`), whereas
/// display formatting genuinely needs a real zone-aware conversion, which is
/// what pulls `chrono` into this file.
fn parse_utc( timestamp : &str ) -> Option< DateTime< Utc > >
{
  timestamp.parse::< DateTime< Utc > >().ok()
}

/// Current wall clock as whole seconds since the Unix epoch.
pub( super ) fn now_epoch_seconds() -> i64
{
  std::time::SystemTime::now()
    .duration_since( std::time::UNIX_EPOCH )
    .map_or( 0, | d | i64::try_from( d.as_secs() ).unwrap_or( i64::MAX ) )
}

/// Describe how long ago `timestamp` was, relative to `now_epoch`.
///
/// Rendered at one significant unit (`4m ago`, `17h ago`, `3d ago`) because the
/// point is recency at a glance; the absolute clock is printed alongside it for
/// anyone who needs precision. Unparseable or future timestamps render `now`.
pub( super ) fn relative_time( timestamp : &str, now_epoch : i64 ) -> String
{
  let Some( then ) = epoch_seconds( timestamp ) else { return "now".to_string() };

  match now_epoch - then
  {
    d if d < 60 => "now".to_string(),
    d if d < 3_600 => format!( "{}m ago", d / 60 ),
    d if d < 86_400 => format!( "{}h ago", d / 3_600 ),
    d if d < 86_400 * 60 => format!( "{}d ago", d / 86_400 ),
    d => format!( "{}mo ago", d / ( 86_400 * 30 ) ),
  }
}

/// Convert an ISO 8601 UTC timestamp to seconds since the Unix epoch.
///
/// Hand-rolled rather than routing through `chrono` (used elsewhere in this
/// file for local-time *display* formatting, see `parse_utc` above) — this
/// function only ever feeds timezone-agnostic epoch-second subtraction
/// (`relative_time` below), so a zone-aware parse would be pure overhead.
/// Claude Code always writes UTC with a `Z` suffix, so no zone-offset
/// handling is needed here specifically.
fn epoch_seconds( timestamp : &str ) -> Option< i64 >
{
  let ( date, rest ) = timestamp.split_once( 'T' )?;

  let mut date_parts = date.split( '-' );
  let year : i64 = date_parts.next()?.parse().ok()?;
  let month : i64 = date_parts.next()?.parse().ok()?;
  let day : i64 = date_parts.next()?.parse().ok()?;

  let time = rest.split( [ '.', 'Z', '+' ] ).next()?;
  let mut time_parts = time.split( ':' );
  let hour : i64 = time_parts.next()?.parse().ok()?;
  let minute : i64 = time_parts.next()?.parse().ok()?;
  let second : i64 = time_parts.next().unwrap_or( "0" ).parse().ok()?;

  Some( days_from_civil( year, month, day ) * 86_400 + hour * 3_600 + minute * 60 + second )
}

/// Days between 1970-01-01 and the given proleptic-Gregorian date.
///
/// Howard Hinnant's `days_from_civil` — exact for the whole `i64` range, with
/// no lookup tables and no leap-year special cases beyond the era arithmetic.
fn days_from_civil( year : i64, month : i64, day : i64 ) -> i64
{
  let shifted_year = if month <= 2 { year - 1 } else { year };
  let era = if shifted_year >= 0 { shifted_year } else { shifted_year - 399 } / 400;
  let year_of_era = shifted_year - era * 400;
  let shifted_month = ( month + 9 ) % 12;
  let day_of_year = ( 153 * shifted_month + 2 ) / 5 + day - 1;
  let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

  era * 146_097 + day_of_era - 719_468
}

/// Truncate text with indicator
///
/// Truncates long text and adds "... truncated" indicator.
///
/// ## Examples
///
/// ```text
/// let text = "a".repeat( 1000 );
/// let truncated = truncate_if_needed( &text, Some( 100 ) );
/// assert!( truncated.contains( "truncated ·" ) );
/// ```
///
/// Fix(issue-018): Use char-boundary-safe truncation.
/// Root cause: `&text[..len]` panics when `len` falls inside a multibyte
/// UTF-8 sequence (emoji, CJK, accented chars).
/// Pitfall: `str::len()` returns bytes, not characters — never use it
/// directly as a slice bound on user-supplied text.
#[ must_use ]
#[ inline ]
pub fn truncate_if_needed( text : &str, max_length : Option< usize > ) -> String
{
  match max_length
  {
    None => text.to_string(),
    Some( len ) if text.len() <= len => text.to_string(),
    Some( len ) =>
    {
      // Find the nearest valid char boundary at or before `len`
      let mut end = len;
      while end > 0 && !text.is_char_boundary( end )
      {
        end -= 1;
      }
      let truncated = &text[ ..end ];
      format!( "{truncated}... truncated · {} more bytes", text.len() - end )
    }
  }
}

// ─── display-width tables ──────────────────────────────────────────────────

/// Code points a terminal draws two columns wide: East Asian Width `W` and `F`
/// (Unicode 15.0), sorted, inclusive. Unassigned code points between two wide
/// ones are folded into the range; nothing assigned there is narrow.
const WIDE : [ ( u32, u32 ); 84 ] =
[
  ( 0x1100, 0x115F ), ( 0x231A, 0x231B ), ( 0x2329, 0x232A ), ( 0x23E9, 0x23EC ),
  ( 0x23F0, 0x23F0 ), ( 0x23F3, 0x23F3 ), ( 0x25FD, 0x25FE ), ( 0x2614, 0x2615 ),
  ( 0x2648, 0x2653 ), ( 0x267F, 0x267F ), ( 0x2693, 0x2693 ), ( 0x26A1, 0x26A1 ),
  ( 0x26AA, 0x26AB ), ( 0x26BD, 0x26BE ), ( 0x26C4, 0x26C5 ), ( 0x26CE, 0x26CE ),
  ( 0x26D4, 0x26D4 ), ( 0x26EA, 0x26EA ), ( 0x26F2, 0x26F3 ), ( 0x26F5, 0x26F5 ),
  ( 0x26FA, 0x26FA ), ( 0x26FD, 0x26FD ), ( 0x2705, 0x2705 ), ( 0x270A, 0x270B ),
  ( 0x2728, 0x2728 ), ( 0x274C, 0x274C ), ( 0x274E, 0x274E ), ( 0x2753, 0x2755 ),
  ( 0x2757, 0x2757 ), ( 0x2795, 0x2797 ), ( 0x27B0, 0x27B0 ), ( 0x27BF, 0x27BF ),
  ( 0x2B1B, 0x2B1C ), ( 0x2B50, 0x2B50 ), ( 0x2B55, 0x2B55 ), ( 0x2E80, 0x3029 ),
  ( 0x302E, 0x303E ), ( 0x3041, 0x3096 ), ( 0x309B, 0x3247 ), ( 0x3250, 0x4DBF ),
  ( 0x4E00, 0xA4C6 ), ( 0xA960, 0xA97C ), ( 0xAC00, 0xD7A3 ), ( 0xF900, 0xFAD9 ),
  ( 0xFE10, 0xFE19 ), ( 0xFE30, 0xFE6B ), ( 0xFF01, 0xFF60 ), ( 0xFFE0, 0xFFE6 ),
  ( 0x16FE0, 0x16FE3 ), ( 0x16FF0, 0x1B2FB ), ( 0x1F004, 0x1F004 ), ( 0x1F0CF, 0x1F0CF ),
  ( 0x1F18E, 0x1F18E ), ( 0x1F191, 0x1F19A ), ( 0x1F200, 0x1F320 ), ( 0x1F32D, 0x1F335 ),
  ( 0x1F337, 0x1F37C ), ( 0x1F37E, 0x1F393 ), ( 0x1F3A0, 0x1F3CA ), ( 0x1F3CF, 0x1F3D3 ),
  ( 0x1F3E0, 0x1F3F0 ), ( 0x1F3F4, 0x1F3F4 ), ( 0x1F3F8, 0x1F43E ), ( 0x1F440, 0x1F440 ),
  ( 0x1F442, 0x1F4FC ), ( 0x1F4FF, 0x1F53D ), ( 0x1F54B, 0x1F54E ), ( 0x1F550, 0x1F567 ),
  ( 0x1F57A, 0x1F57A ), ( 0x1F595, 0x1F596 ), ( 0x1F5A4, 0x1F5A4 ), ( 0x1F5FB, 0x1F64F ),
  ( 0x1F680, 0x1F6C5 ), ( 0x1F6CC, 0x1F6CC ), ( 0x1F6D0, 0x1F6D2 ), ( 0x1F6D5, 0x1F6DF ),
  ( 0x1F6EB, 0x1F6EC ), ( 0x1F6F4, 0x1F6FC ), ( 0x1F7E0, 0x1F7F0 ), ( 0x1F90C, 0x1F93A ),
  ( 0x1F93C, 0x1F945 ), ( 0x1F947, 0x1F9FF ), ( 0x1FA70, 0x1FAF8 ), ( 0x20000, 0x323AF ),
];

/// Code points that take no column: general categories `Mn`, `Me`, `Cf` and `Cc`,
/// and the Hangul medial vowels and final consonants (U+1160–U+11FF) that join
/// the syllable before them (Unicode 15.0), sorted, inclusive. U+00AD, the soft
/// hyphen, is left out: terminals draw it as a hyphen. Unassigned code points
/// between two zero-width ones are folded into the range.
const ZERO_WIDTH : [ ( u32, u32 ); 324 ] =
[
  ( 0x0000, 0x001F ), ( 0x007F, 0x009F ), ( 0x0300, 0x036F ), ( 0x0483, 0x0489 ),
  ( 0x0591, 0x05BD ), ( 0x05BF, 0x05BF ), ( 0x05C1, 0x05C2 ), ( 0x05C4, 0x05C5 ),
  ( 0x05C7, 0x05C7 ), ( 0x0600, 0x0605 ), ( 0x0610, 0x061A ), ( 0x061C, 0x061C ),
  ( 0x064B, 0x065F ), ( 0x0670, 0x0670 ), ( 0x06D6, 0x06DD ), ( 0x06DF, 0x06E4 ),
  ( 0x06E7, 0x06E8 ), ( 0x06EA, 0x06ED ), ( 0x070F, 0x070F ), ( 0x0711, 0x0711 ),
  ( 0x0730, 0x074A ), ( 0x07A6, 0x07B0 ), ( 0x07EB, 0x07F3 ), ( 0x07FD, 0x07FD ),
  ( 0x0816, 0x0819 ), ( 0x081B, 0x0823 ), ( 0x0825, 0x0827 ), ( 0x0829, 0x082D ),
  ( 0x0859, 0x085B ), ( 0x0890, 0x089F ), ( 0x08CA, 0x0902 ), ( 0x093A, 0x093A ),
  ( 0x093C, 0x093C ), ( 0x0941, 0x0948 ), ( 0x094D, 0x094D ), ( 0x0951, 0x0957 ),
  ( 0x0962, 0x0963 ), ( 0x0981, 0x0981 ), ( 0x09BC, 0x09BC ), ( 0x09C1, 0x09C4 ),
  ( 0x09CD, 0x09CD ), ( 0x09E2, 0x09E3 ), ( 0x09FE, 0x0A02 ), ( 0x0A3C, 0x0A3C ),
  ( 0x0A41, 0x0A51 ), ( 0x0A70, 0x0A71 ), ( 0x0A75, 0x0A75 ), ( 0x0A81, 0x0A82 ),
  ( 0x0ABC, 0x0ABC ), ( 0x0AC1, 0x0AC8 ), ( 0x0ACD, 0x0ACD ), ( 0x0AE2, 0x0AE3 ),
  ( 0x0AFA, 0x0B01 ), ( 0x0B3C, 0x0B3C ), ( 0x0B3F, 0x0B3F ), ( 0x0B41, 0x0B44 ),
  ( 0x0B4D, 0x0B56 ), ( 0x0B62, 0x0B63 ), ( 0x0B82, 0x0B82 ), ( 0x0BC0, 0x0BC0 ),
  ( 0x0BCD, 0x0BCD ), ( 0x0C00, 0x0C00 ), ( 0x0C04, 0x0C04 ), ( 0x0C3C, 0x0C3C ),
  ( 0x0C3E, 0x0C40 ), ( 0x0C46, 0x0C56 ), ( 0x0C62, 0x0C63 ), ( 0x0C81, 0x0C81 ),
  ( 0x0CBC, 0x0CBC ), ( 0x0CBF, 0x0CBF ), ( 0x0CC6, 0x0CC6 ), ( 0x0CCC, 0x0CCD ),
  ( 0x0CE2, 0x0CE3 ), ( 0x0D00, 0x0D01 ), ( 0x0D3B, 0x0D3C ), ( 0x0D41, 0x0D44 ),
  ( 0x0D4D, 0x0D4D ), ( 0x0D62, 0x0D63 ), ( 0x0D81, 0x0D81 ), ( 0x0DCA, 0x0DCA ),
  ( 0x0DD2, 0x0DD6 ), ( 0x0E31, 0x0E31 ), ( 0x0E34, 0x0E3A ), ( 0x0E47, 0x0E4E ),
  ( 0x0EB1, 0x0EB1 ), ( 0x0EB4, 0x0EBC ), ( 0x0EC8, 0x0ECE ), ( 0x0F18, 0x0F19 ),
  ( 0x0F35, 0x0F35 ), ( 0x0F37, 0x0F37 ), ( 0x0F39, 0x0F39 ), ( 0x0F71, 0x0F7E ),
  ( 0x0F80, 0x0F84 ), ( 0x0F86, 0x0F87 ), ( 0x0F8D, 0x0FBC ), ( 0x0FC6, 0x0FC6 ),
  ( 0x102D, 0x1030 ), ( 0x1032, 0x1037 ), ( 0x1039, 0x103A ), ( 0x103D, 0x103E ),
  ( 0x1058, 0x1059 ), ( 0x105E, 0x1060 ), ( 0x1071, 0x1074 ), ( 0x1082, 0x1082 ),
  ( 0x1085, 0x1086 ), ( 0x108D, 0x108D ), ( 0x109D, 0x109D ), ( 0x1160, 0x11FF ),
  ( 0x135D, 0x135F ), ( 0x1712, 0x1714 ), ( 0x1732, 0x1733 ), ( 0x1752, 0x1753 ),
  ( 0x1772, 0x1773 ), ( 0x17B4, 0x17B5 ), ( 0x17B7, 0x17BD ), ( 0x17C6, 0x17C6 ),
  ( 0x17C9, 0x17D3 ), ( 0x17DD, 0x17DD ), ( 0x180B, 0x180F ), ( 0x1885, 0x1886 ),
  ( 0x18A9, 0x18A9 ), ( 0x1920, 0x1922 ), ( 0x1927, 0x1928 ), ( 0x1932, 0x1932 ),
  ( 0x1939, 0x193B ), ( 0x1A17, 0x1A18 ), ( 0x1A1B, 0x1A1B ), ( 0x1A56, 0x1A56 ),
  ( 0x1A58, 0x1A60 ), ( 0x1A62, 0x1A62 ), ( 0x1A65, 0x1A6C ), ( 0x1A73, 0x1A7F ),
  ( 0x1AB0, 0x1B03 ), ( 0x1B34, 0x1B34 ), ( 0x1B36, 0x1B3A ), ( 0x1B3C, 0x1B3C ),
  ( 0x1B42, 0x1B42 ), ( 0x1B6B, 0x1B73 ), ( 0x1B80, 0x1B81 ), ( 0x1BA2, 0x1BA5 ),
  ( 0x1BA8, 0x1BA9 ), ( 0x1BAB, 0x1BAD ), ( 0x1BE6, 0x1BE6 ), ( 0x1BE8, 0x1BE9 ),
  ( 0x1BED, 0x1BED ), ( 0x1BEF, 0x1BF1 ), ( 0x1C2C, 0x1C33 ), ( 0x1C36, 0x1C37 ),
  ( 0x1CD0, 0x1CD2 ), ( 0x1CD4, 0x1CE0 ), ( 0x1CE2, 0x1CE8 ), ( 0x1CED, 0x1CED ),
  ( 0x1CF4, 0x1CF4 ), ( 0x1CF8, 0x1CF9 ), ( 0x1DC0, 0x1DFF ), ( 0x200B, 0x200F ),
  ( 0x202A, 0x202E ), ( 0x2060, 0x206F ), ( 0x20D0, 0x20F0 ), ( 0x2CEF, 0x2CF1 ),
  ( 0x2D7F, 0x2D7F ), ( 0x2DE0, 0x2DFF ), ( 0x302A, 0x302D ), ( 0x3099, 0x309A ),
  ( 0xA66F, 0xA672 ), ( 0xA674, 0xA67D ), ( 0xA69E, 0xA69F ), ( 0xA6F0, 0xA6F1 ),
  ( 0xA802, 0xA802 ), ( 0xA806, 0xA806 ), ( 0xA80B, 0xA80B ), ( 0xA825, 0xA826 ),
  ( 0xA82C, 0xA82C ), ( 0xA8C4, 0xA8C5 ), ( 0xA8E0, 0xA8F1 ), ( 0xA8FF, 0xA8FF ),
  ( 0xA926, 0xA92D ), ( 0xA947, 0xA951 ), ( 0xA980, 0xA982 ), ( 0xA9B3, 0xA9B3 ),
  ( 0xA9B6, 0xA9B9 ), ( 0xA9BC, 0xA9BD ), ( 0xA9E5, 0xA9E5 ), ( 0xAA29, 0xAA2E ),
  ( 0xAA31, 0xAA32 ), ( 0xAA35, 0xAA36 ), ( 0xAA43, 0xAA43 ), ( 0xAA4C, 0xAA4C ),
  ( 0xAA7C, 0xAA7C ), ( 0xAAB0, 0xAAB0 ), ( 0xAAB2, 0xAAB4 ), ( 0xAAB7, 0xAAB8 ),
  ( 0xAABE, 0xAABF ), ( 0xAAC1, 0xAAC1 ), ( 0xAAEC, 0xAAED ), ( 0xAAF6, 0xAAF6 ),
  ( 0xABE5, 0xABE5 ), ( 0xABE8, 0xABE8 ), ( 0xABED, 0xABED ), ( 0xFB1E, 0xFB1E ),
  ( 0xFE00, 0xFE0F ), ( 0xFE20, 0xFE2F ), ( 0xFEFF, 0xFEFF ), ( 0xFFF9, 0xFFFB ),
  ( 0x101FD, 0x101FD ), ( 0x102E0, 0x102E0 ), ( 0x10376, 0x1037A ), ( 0x10A01, 0x10A0F ),
  ( 0x10A38, 0x10A3F ), ( 0x10AE5, 0x10AE6 ), ( 0x10D24, 0x10D27 ), ( 0x10EAB, 0x10EAC ),
  ( 0x10EFD, 0x10EFF ), ( 0x10F46, 0x10F50 ), ( 0x10F82, 0x10F85 ), ( 0x11001, 0x11001 ),
  ( 0x11038, 0x11046 ), ( 0x11070, 0x11070 ), ( 0x11073, 0x11074 ), ( 0x1107F, 0x11081 ),
  ( 0x110B3, 0x110B6 ), ( 0x110B9, 0x110BA ), ( 0x110BD, 0x110BD ), ( 0x110C2, 0x110CD ),
  ( 0x11100, 0x11102 ), ( 0x11127, 0x1112B ), ( 0x1112D, 0x11134 ), ( 0x11173, 0x11173 ),
  ( 0x11180, 0x11181 ), ( 0x111B6, 0x111BE ), ( 0x111C9, 0x111CC ), ( 0x111CF, 0x111CF ),
  ( 0x1122F, 0x11231 ), ( 0x11234, 0x11234 ), ( 0x11236, 0x11237 ), ( 0x1123E, 0x1123E ),
  ( 0x11241, 0x11241 ), ( 0x112DF, 0x112DF ), ( 0x112E3, 0x112EA ), ( 0x11300, 0x11301 ),
  ( 0x1133B, 0x1133C ), ( 0x11340, 0x11340 ), ( 0x11366, 0x11374 ), ( 0x11438, 0x1143F ),
  ( 0x11442, 0x11444 ), ( 0x11446, 0x11446 ), ( 0x1145E, 0x1145E ), ( 0x114B3, 0x114B8 ),
  ( 0x114BA, 0x114BA ), ( 0x114BF, 0x114C0 ), ( 0x114C2, 0x114C3 ), ( 0x115B2, 0x115B5 ),
  ( 0x115BC, 0x115BD ), ( 0x115BF, 0x115C0 ), ( 0x115DC, 0x115DD ), ( 0x11633, 0x1163A ),
  ( 0x1163D, 0x1163D ), ( 0x1163F, 0x11640 ), ( 0x116AB, 0x116AB ), ( 0x116AD, 0x116AD ),
  ( 0x116B0, 0x116B5 ), ( 0x116B7, 0x116B7 ), ( 0x1171D, 0x1171F ), ( 0x11722, 0x11725 ),
  ( 0x11727, 0x1172B ), ( 0x1182F, 0x11837 ), ( 0x11839, 0x1183A ), ( 0x1193B, 0x1193C ),
  ( 0x1193E, 0x1193E ), ( 0x11943, 0x11943 ), ( 0x119D4, 0x119DB ), ( 0x119E0, 0x119E0 ),
  ( 0x11A01, 0x11A0A ), ( 0x11A33, 0x11A38 ), ( 0x11A3B, 0x11A3E ), ( 0x11A47, 0x11A47 ),
  ( 0x11A51, 0x11A56 ), ( 0x11A59, 0x11A5B ), ( 0x11A8A, 0x11A96 ), ( 0x11A98, 0x11A99 ),
  ( 0x11C30, 0x11C3D ), ( 0x11C3F, 0x11C3F ), ( 0x11C92, 0x11CA7 ), ( 0x11CAA, 0x11CB0 ),
  ( 0x11CB2, 0x11CB3 ), ( 0x11CB5, 0x11CB6 ), ( 0x11D31, 0x11D45 ), ( 0x11D47, 0x11D47 ),
  ( 0x11D90, 0x11D91 ), ( 0x11D95, 0x11D95 ), ( 0x11D97, 0x11D97 ), ( 0x11EF3, 0x11EF4 ),
  ( 0x11F00, 0x11F01 ), ( 0x11F36, 0x11F3A ), ( 0x11F40, 0x11F40 ), ( 0x11F42, 0x11F42 ),
  ( 0x13430, 0x13440 ), ( 0x13447, 0x13455 ), ( 0x16AF0, 0x16AF4 ), ( 0x16B30, 0x16B36 ),
  ( 0x16F4F, 0x16F4F ), ( 0x16F8F, 0x16F92 ), ( 0x16FE4, 0x16FE4 ), ( 0x1BC9D, 0x1BC9E ),
  ( 0x1BCA0, 0x1CF46 ), ( 0x1D167, 0x1D169 ), ( 0x1D173, 0x1D182 ), ( 0x1D185, 0x1D18B ),
  ( 0x1D1AA, 0x1D1AD ), ( 0x1D242, 0x1D244 ), ( 0x1DA00, 0x1DA36 ), ( 0x1DA3B, 0x1DA6C ),
  ( 0x1DA75, 0x1DA75 ), ( 0x1DA84, 0x1DA84 ), ( 0x1DA9B, 0x1DAAF ), ( 0x1E000, 0x1E02A ),
  ( 0x1E08F, 0x1E08F ), ( 0x1E130, 0x1E136 ), ( 0x1E2AE, 0x1E2AE ), ( 0x1E2EC, 0x1E2EF ),
  ( 0x1E4EC, 0x1E4EF ), ( 0x1E8D0, 0x1E8D6 ), ( 0x1E944, 0x1E94A ), ( 0xE0001, 0xE01EF ),
];
