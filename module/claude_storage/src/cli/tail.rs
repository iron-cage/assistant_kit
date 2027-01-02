//! `.session.tail` command — display the last N conversation turns of a session.
// BUG-002 — real implementation replacing the hardcoded-output stub
// BUG-649 — the fold hint names the `.session.tail` call that prints its turn whole
// BUG-651 — compact rows are measured and elided in display columns
// BUG-654 — `topic::` names exactly one session
// BUG-656 — `topic::` is checked like every other topic command's
// BUG-657 — `session_id::` is read through the shared blank check
// BUG-658 — a blank `path::` is rejected, not looked up as a project
// BUG-662 — how a miss gets its exit code 2
// BUG-665 — a storage read error exits 2, given by `storage_error` from its cause

use core::fmt::Write as FmtWrite;
use unilang::{ VerifiedCommand, ExecutionContext, OutputData, ErrorData, ErrorCode };
use claude_storage_core::{ ContentBlock, Entry, EntryType };
use super::color;
use super::storage::
{
  create_storage, resolve_path_parameter, find_session_mut, most_recent_session_mut, session_id_param,
  storage_error, storage_path_param,
};
use super::session::validate_topic;
use super::exit_code::exit_2_error;
use super::field_selector::{ FieldSelector, format_entry_fields };
use super::format::
{
  RULE_WIDTH, ToolResultSummary, ToolResults,
  display_width, ellipsize, format_clock, now_epoch_seconds, relative_time, render_block,
  render_blocks_annotated, terminal_safe,
};

/// Body lines shown per turn before the remainder is folded behind a hint.
///
/// Eight lines is roughly a short paragraph — enough to recognise a turn without
/// letting one long answer push the rest of the window off screen. `full::1`
/// lifts the limit entirely. Result lines printed by `show_results::1` count
/// toward it like any other body line.
const DEFAULT_BODY_LINES : usize = 8;

/// Widest a tool-result line prints while its turn is folded, in display
/// columns: four rows of the [`RULE_WIDTH`] layout.
///
/// Machine output — minified JSON, base64, a log record — often arrives as one
/// enormous line that would fill the screen on its own. Folded, such a line is
/// cut here and the hint says so; `full::1` prints it whole.
const RESULT_LINE_MAX : usize = 4 * RULE_WIDTH;

/// One conversation turn: the entries a single API response (or a single user
/// message) is spread across.
///
/// Claude Code writes one JSONL record per content chunk, so a single assistant
/// response routinely occupies several consecutive lines that all carry the same
/// `message.id`. Counting records instead of turns makes `last::4` return two
/// halves of one answer and call it four messages.
struct Turn< 'a >
{
  /// 1-based positions of this turn's entries within the session
  positions : Vec< usize >,
  /// The entries themselves, in file order
  entries : Vec< &'a Entry >,
}

impl< 'a > Turn< 'a >
{
  /// Who produced this turn
  fn entry_type( &self ) -> EntryType
  {
    self.entries[ 0 ].entry_type
  }

  /// The label a reader sees on the rule line
  fn speaker( &self ) -> &'static str
  {
    match self.entry_type()
    {
      EntryType::User => "You",
      EntryType::Assistant => "Claude",
    }
  }

  /// Timestamp of the turn's last entry — when it finished
  fn timestamp( &self ) -> &'a str
  {
    &self.entries[ self.entries.len() - 1 ].timestamp
  }

  /// Every content block across the turn's entries
  fn blocks( &self ) -> Vec< ContentBlock >
  {
    self.entries.iter().flat_map( | e | e.content_blocks().iter().cloned() ).collect()
  }
}

/// Display-mode and narrowing switches resolved from the command line.
// One bool per independent display toggle, plus the two narrowing params —
// mirrors `show.rs`'s `SessionDisplayOptions`, which carries the same shape
// for the same reason (`fields`/`index` combine freely with the rest).
#[ allow( clippy::struct_excessive_bools ) ]
struct RenderOptions
{
  /// Print one line per turn instead of full bodies
  compact : bool,
  /// Print every body line instead of folding after [`DEFAULT_BODY_LINES`]
  full : bool,
  /// Print each tool result's body beneath the call it answers
  show_results : bool,
  /// Attribute-projection selector; when set, overrides `compact`/`full`/
  /// `show_results` entirely and renders one field-block per entry in each
  /// in-view turn
  fields : Option< FieldSelector >,
  /// 1-based position narrowing the in-view turn set (within the
  /// `last::`-windowed slice) to exactly one turn
  index : Option< usize >,
}

/// How a fold hint selects its turn's session again.
struct Reselect
{
  /// The session's id, as short as it can be while still naming the session
  /// uniquely in its project ([`pinned_session_id`])
  session : String,
  /// The `path::` the call resolved its project from, resolved — `None` when
  /// the project came from the working directory
  path : Option< String >,
}

/// Display the last N turns of a session (most-recent context refresh).
///
/// Smart behavior based on parameters (see `docs/cli/command/12_session_tail.md`):
/// - No parameters → current directory's project, most recently modified
///   non-agent session, last 4 turns
/// - `last::N` (alias `l::N`) → last N turns (`last::0` = all turns, uncapped)
/// - `full::1` → print every body line instead of folding long turns
/// - `show_results::1` → print each tool result beneath the call it answers
/// - `compact::1` → one line per turn
/// - `topic::NAME` → session `-NAME` exactly, instead of the recency fallback
/// - `session_id::ID` → the session with id `ID`, or the one whose id starts
///   with it, instead of the recency fallback
/// - `path::DIR` → resolve the project from `DIR` instead of the current directory
///
/// # Errors
///
/// Returns error (exit 1) if `last` is negative, `session_id` is blank, `topic`
/// is empty or holds `/`, both `session_id` and `topic` are given, or the
/// session cannot be located.
///
/// # Exit Codes
///
/// Fails with exit code 2 (`exit_2_error`) when no project exists for the resolved
/// directory — matches the `.storage.show` command's "not found = usage error"
/// convention (see `status.rs`).
///
/// # Panics
///
/// Does not panic — the `last_count` conversion below is only reached after the
/// negative-value branch already returned, so the value is always non-negative.
#[ inline ]
pub fn tail_routine( cmd : VerifiedCommand, _ctx : ExecutionContext )
  -> core::result::Result< OutputData, ErrorData >
{
  // Validate `last` before any storage access — rejection happens before entries
  // (or even the project) are loaded, per docs/cli/command/12_session_tail.md INT-8.
  //
  // `get_integer( "last" )` covers the `l::` alias too: unilang binds an alias to
  // its canonical argument name during semantic analysis, so the routine only ever
  // reads the canonical name (see unilang `semantic/argument_binding.rs`).
  let last_count = cmd.get_integer( "last" ).unwrap_or( 4 );
  if last_count < 0
  {
    return Err( ErrorData::new( ErrorCode::InternalError, "last must be non-negative".to_string() ) );
  }
  let last_count = usize::try_from( last_count ).expect( "last < 0 rejected above" );

  // `fields::`/`index::` validated upfront (shape only — index range depends on
  // window size, known only once the session is loaded below), mirroring
  // `show.rs`'s own upfront check for the same two parameters.
  let fields = match cmd.get_string( "fields" )
  {
    Some( s ) => Some( FieldSelector::parse( s ).map_err( | e | ErrorData::new( ErrorCode::InternalError, e ) )? ),
    None => None,
  };
  let index : Option< usize > = match cmd.get_integer( "index" )
  {
    Some( v ) if v <= 0 => return Err( ErrorData::new( ErrorCode::InternalError, format!( "index must be a positive integer (1-based), got {v}" ) ) ),
    Some( v ) => Some( usize::try_from( v ).expect( "index <= 0 rejected above" ) ),
    None => None,
  };

  let options = RenderOptions
  {
    compact : cmd.get_boolean( "compact" ).unwrap_or( false ),
    full : cmd.get_boolean( "full" ).unwrap_or( false ),
    show_results : cmd.get_boolean( "show_results" ).unwrap_or( false ),
    fields,
    index,
  };

  let session_param = session_id_param( &cmd, "session_id" )?;
  let topic = cmd.get_string( "topic" );
  if session_param.is_some() && topic.is_some()
  {
    return Err( ErrorData::new
    (
      ErrorCode::InternalError,
      "session_id:: and topic:: both name a session; give only one".to_string(),
    ));
  }
  // Fix(BUG-656): the value is checked like every other `topic::` command's,
  //   before the project lookup, which would otherwise answer first.
  // Root cause: `validate_topic` was private to `session.rs`, so `topic::a/b`
  //   was searched for as `-a/b` and reported as a missing session.
  // Pitfall: a value that can never match looks harmless because the lookup
  //   fails anyway, but the failure then names the wrong cause.
  if let Some( topic ) = topic
  {
    validate_topic( topic )?;
  }

  let path_raw = storage_path_param( &cmd, "path" )?;
  let storage = create_storage()?;
  let resolved_path = match path_raw
  {
    Some( raw_path ) => Some
    (
      resolve_path_parameter( raw_path ).map_err( | e |
      {
        ErrorData::new( ErrorCode::InternalError, format!( "Failed to resolve path '{raw_path}': {e}" ) )
      } )?
    ),
    None => None,
  };

  let project = if let Some( resolved ) = &resolved_path
  {
    if let Ok( project ) = storage.load_project_for_path( resolved )
    {
      project
    }
    else
    {
      return Err( exit_2_error( format!( "No project found for path: {resolved}" ) ) );
    }
  }
  else if let Ok( project ) = storage.load_project_for_cwd()
  {
    project
  }
  else
  {
    return Err( exit_2_error( "No project found for current directory".to_string() ) );
  };

  let project_label = project_label( &project );

  let mut sessions = project.all_sessions()
    .map_err( | e | storage_error( format!( "Failed to list sessions: {e}" ), &e ) )?;
  // Every id in the project, so the fold hint can name its session by the
  // shortest id no other session shares — collected before the lookup below
  // borrows `sessions` mutably.
  let ids : Vec< String > = sessions.iter().map( | s | s.id().to_string() ).collect();

  let session = select_session( &mut sessions, session_param, topic )?;

  let session_id = session.id().to_string();
  let reselect = Reselect { session : pinned_session_id( &session_id, &ids ), path : resolved_path };
  let entries = session.entries()
    .map_err( | e | storage_error( format!( "Failed to load entries: {e}" ), &e ) )?;

  let results = collect_tool_results( entries );
  let turns = group_turns( entries, &results );

  // Entries are stored oldest-first (append-only JSONL); a trailing slice therefore
  // needs no reordering — the suffix is already oldest-first.
  let window = if last_count == 0 || last_count >= turns.len()
  {
    &turns[ .. ]
  }
  else
  {
    &turns[ turns.len() - last_count.. ]
  };

  let rendered = render( &project_label, &session_id, &reselect, &turns, window, &results, &options )?;
  Ok( OutputData::new( rendered, "text" ) )
}

/// The session a call names: the one `session_param` gives, matched as
/// `session_id::` is; else the session `-{topic}`; else the most recent
/// non-agent session with entries.
///
/// # Errors
///
/// Returns `ErrorData` when the named session is missing or `session_param`
/// starts several ids, or no non-agent session has entries.
fn select_session< 's >(
  sessions      : &'s mut [ claude_storage_core::Session ],
  session_param : Option< &str >,
  topic         : Option< &str >,
) -> core::result::Result< &'s mut claude_storage_core::Session, ErrorData >
{
  // Fix(BUG-488)
  // Root cause: an explicit topic:: always resolved to session `-{topic}` via
  //   exact/substring ID match, but with no topic:: given, the code guessed a
  //   fixed `-default_topic` ID even though real Claude Code sessions are
  //   UUID-named — the guess could never match, so the common case (bare
  //   `.tail` in a project with only native sessions) always failed.
  // Pitfall: a "default value" is not always the right fallback strategy —
  //   when the default collides with a naming scheme that never occurs in
  //   production data, prefer resolving by an orthogonal signal (recency)
  //   over guessing an ID that happens to match the parameter's own default.
  if let Some( session_id ) = session_param
  {
    find_session_mut( sessions, session_id )
  }
  else if let Some( topic ) = topic
  {
    // Fix(BUG-654): the topic names the session `-{topic}`, compared for equality.
    // Root cause: the lookup went through `find_session_mut`'s prefix rule, so
    //   `topic::work` could open `-workday` — whichever the directory listed first.
    // Pitfall: a name spelled out in full is not an abbreviation; the prefix rule
    //   exists for shortened UUIDs and must not reach named sessions.
    let topic_id = format!( "-{topic}" );
    // Report the error against `topic` (what the user typed), not `topic_id`
    // (the internally-prepended `-{topic}` form) — a caller-facing message must
    // not leak an internal naming convention the user never entered.
    sessions.iter_mut()
      .find( | s | s.id() == topic_id )
      .ok_or_else
      (
        || ErrorData::new( ErrorCode::InternalError, format!( "Session not found for topic: {topic}" ) )
      )
  }
  else
  {
    most_recent_session_mut( sessions )
  }
}

/// The id a fold hint names `session_id` by: its 8-character
/// [`short_session_id`] when no other of the project's session `ids` starts
/// with that, else the whole id — which the lookup's exact match always finds.
fn pinned_session_id( session_id : &str, ids : &[ String ] ) -> String
{
  let short = short_session_id( session_id );
  let shared = ids.iter().any( | id | id != session_id && id.starts_with( &short ) );
  if shared { session_id.to_string() } else { short }
}

/// Short human label for a project — the directory's own name, or its UUID.
fn project_label( project : &claude_storage_core::Project ) -> String
{
  if let Some( path ) = project.id().as_path()
  {
    if let Some( name ) = path.file_name().and_then( std::ffi::OsStr::to_str )
    {
      return name.to_string();
    }
  }

  project.id().as_uuid().unwrap_or( "unknown" ).to_string()
}

/// Index every tool result in the session by the `tool_use` id it answers.
///
/// Built across the whole session rather than the displayed window, so a tool
/// call at the very start of the window still shows what it returned even when
/// the answering record falls outside the slice.
fn collect_tool_results( entries : &[ Entry ] ) -> ToolResults< '_ >
{
  let mut results = ToolResults::new();

  for entry in entries
  {
    for block in entry.content_blocks()
    {
      if let ContentBlock::ToolResult { tool_use_id, content, is_error } = block
      {
        let lines = if content.trim().is_empty() { 0 } else { content.lines().count() };
        results.insert( tool_use_id.clone(), ToolResultSummary { lines, is_error : *is_error, content } );
      }
    }
  }

  results
}

/// Collapse consecutive records that belong to one API response into single turns,
/// dropping turns that would render nothing.
///
/// Two records join the same turn when both are assistant records carrying the
/// same `message.id`. Every user record stands alone — user records have no
/// message id, and consecutive ones are genuinely separate events.
///
/// A turn is dropped when it renders empty: a pure tool-result turn contributes
/// nothing of its own (its content is folded onto the `⚙` line that invoked it),
/// and a turn whose only blocks are empty text carries nothing to read.
/// `show_results::1` never changes which turns survive — a result prints under
/// its call, in the call's turn — so turn ordinals mean the same with or
/// without it.
fn group_turns< 'a >( entries : &'a [ Entry ], results : &ToolResults< '_ > ) -> Vec< Turn< 'a > >
{
  let mut turns : Vec< Turn< 'a > > = Vec::new();
  let mut previous_message_id : Option< &str > = None;

  for ( position, entry ) in entries.iter().enumerate()
  {
    let message_id = match &entry.message
    {
      claude_storage_core::MessageContent::Assistant( msg ) => Some( msg.message_id.as_str() ),
      claude_storage_core::MessageContent::User( _ ) => None,
    };

    let joins_previous = message_id.is_some() && message_id == previous_message_id;

    if joins_previous
    {
      let current = turns.last_mut().expect( "joins_previous implies a previous turn exists" );
      current.positions.push( position + 1 );
      current.entries.push( entry );
    }
    else
    {
      turns.push( Turn { positions : vec![ position + 1 ], entries : vec![ entry ] } );
    }

    previous_message_id = message_id;
  }

  turns.retain( | turn | !render_blocks_annotated( &turn.blocks(), results ).is_empty() );
  turns
}

/// Assemble the whole `.session.tail` output: session header, then one block per turn
/// (or, with `fields::` set, one field-block per entry in each in-view turn).
///
/// # Errors
///
/// Returns the canonical out-of-range error (`docs/cli/param/33_index.md`)
/// when `options.index` exceeds `window.len()`.
fn render
(
  project_label : &str,
  session_id : &str,
  reselect : &Reselect,
  turns : &[ Turn< '_ > ],
  window : &[ Turn< '_ > ],
  results : &ToolResults< '_ >,
  options : &RenderOptions,
) -> core::result::Result< String, ErrorData >
{
  let now = now_epoch_seconds();

  let narrowed = narrow_window_by_index( window, options.index )?;
  // Fix(BUG-621): ordinals baked into `shown` from `narrowed` (the post-`index::`
  //   result), not derived from the pre-narrowing `window` alone. Root cause: the
  //   header used to report the whole `last::`-window's span and the window's own
  //   last turn's age even when `index::` narrowed what's actually rendered below
  //   it down to one different turn — e.g. `.tail last::20 index::5` showed "turns
  //   16-20 of 20 · last <turn 20's age>" while only turn 16 was printed.
  // Pitfall: `window.len()` (not `narrowed.len()`) must stay the divisor below —
  //   ordinals are positions in the *session*, and an offset is only meaningful
  //   relative to where `window` itself starts within `turns`; narrowing `window`
  //   down to `narrowed` never changes that anchor, it only selects which offsets
  //   survive into `shown`.
  let base_ordinal = turns.len() - window.len();
  let shown : Vec< ( usize, &Turn< '_ > ) > = narrowed
    .iter()
    .map( | &( offset, turn ) | ( base_ordinal + offset + 1, turn ) )
    .collect();

  // No trailing newline anywhere in here: the caller prints this through
  // `println!`, which supplies exactly one. Ending the string with `\n` too is
  // what produced the stray blank line at the bottom of every invocation.
  let mut out = session_header( project_label, session_id, turns.len(), &shown, now );

  if shown.is_empty()
  {
    return Ok( out );
  }

  let blocks : Vec< String > = shown
    .iter()
    .map( | &( ordinal, turn ) | render_one_turn( ordinal, turn, reselect, results, now, options ) )
    .collect();

  // One join, not a push-per-turn: a trailing separator after the last turn is
  // what left the old output ending in stray blank lines.
  out.push_str( "\n\n" );
  out.push_str( &blocks.join( if options.compact { "\n" } else { "\n\n" } ) );

  Ok( out )
}

/// Helper: Pick the one rendering strategy for a single in-view turn —
/// field-block (`fields::`, wins outright), compact one-liner, or the
/// default full turn block.
fn render_one_turn
(
  ordinal : usize,
  turn : &Turn< '_ >,
  reselect : &Reselect,
  results : &ToolResults< '_ >,
  now : i64,
  options : &RenderOptions,
) -> String
{
  if let Some( selector ) = &options.fields
  {
    render_turn_fields( turn, selector )
  }
  else if options.compact
  {
    compact_line( ordinal, turn, results, now )
  }
  else
  {
    turn_block( ordinal, turn, reselect, results, now, options )
  }
}

/// Helper: Narrow a turn window to the turn at 1-based position `index`
/// within that window, or leave it unchanged when `index` is `None`. Mirrors
/// `show.rs`'s `narrow_by_index`, but counts turns within the already
/// `last::`-sliced window rather than raw entries within the full session —
/// `.session.tail`'s `index::` counts within the window (see
/// `docs/cli/command/12_session_tail.md`), matching `.project.show`'s own project-overview
/// convention. Each surviving pair keeps its ORIGINAL 0-based offset within
/// `window`, so the caller's existing ordinal math still reflects the turn's
/// true global position after narrowing away everything else.
///
/// # Errors
///
/// Returns `"index out of range: {i} · {n} turns"` when `index` exceeds
/// `window.len()` — "turns", not "entries", since that is the unit `.session.tail`
/// counts (see `docs/cli/param/33_index.md`'s `.session.tail`-specific note).
fn narrow_window_by_index< 'a, 'b >
(
  window : &'b [ Turn< 'a > ],
  index : Option< usize >,
) -> core::result::Result< Vec< ( usize, &'b Turn< 'a > ) >, ErrorData >
{
  let Some( i ) = index else { return Ok( window.iter().enumerate().collect() ); };

  window.get( i - 1 )
    .map( | turn | vec![ ( i - 1, turn ) ] )
    .ok_or_else( || ErrorData::new( ErrorCode::InternalError, format!( "index out of range: {i} · {} turns", window.len() ) ) )
}

/// Helper: Render one turn as a sequence of explicit field-by-field blocks —
/// one block per entry the turn bundles (a turn can merge several raw
/// entries sharing one assistant `message_id`), each labeled with that
/// entry's true global position in the session via `turn.positions`, not
/// the turn's own ordinal — `fields::` projects entries, not turns.
fn render_turn_fields( turn : &Turn< '_ >, selector : &FieldSelector ) -> String
{
  let blocks : Vec< String > = turn.positions.iter()
    .zip( turn.entries.iter() )
    .map( | ( &position, entry ) | format_entry_fields( position, entry, selector ) )
    .collect();
  blocks.join( "\n\n" )
}

/// `claude_storage · feed0009 · turns 249-252 of 252 · last 3h ago` for the
/// unnarrowed window; `claude_storage · feed0009 · turn 250 of 252 · last 17h
/// ago` once `index::` narrows `shown` to one turn — the span and the
/// recency both describe what is actually about to be printed, never the
/// pre-narrowing window, so the header can't claim turns that `index::`
/// silently dropped (the defect an independent acceptance review caught:
/// TSK-619's T01 requires "its correct global ordinal label", which the
/// pre-narrowing version of this function never provided; see `render`'s
/// own `Fix(BUG-621)` comment for the root-cause trail).
fn session_header
(
  project_label : &str,
  session_id : &str,
  total : usize,
  shown : &[ ( usize, &Turn< '_ > ) ],
  now : i64,
) -> String
{
  let short_id = short_session_id( session_id );

  let Some( &( last_ordinal, last_turn ) ) = shown.last() else
  {
    return color::muted( &format!( "{project_label} · {short_id} · no turns" ) );
  };

  let first_ordinal = shown[ 0 ].0;
  let span = if shown.len() == 1
  {
    format!( "turn {last_ordinal} of {total}" )
  }
  else
  {
    format!( "turns {first_ordinal}-{last_ordinal} of {total}" )
  };

  color::muted( &format!( "{project_label} · {short_id} · {span} · last {}", relative_time( last_turn.timestamp(), now ) ) )
}

/// Git-style short form of a session UUID, matching `.session.show`'s prefix lookup.
#[ inline ]
#[ must_use ]
pub fn short_session_id( session_id : &str ) -> String
{
  session_id.chars().take( 8 ).collect()
}

/// One line of a turn's body.
struct BodyLine
{
  /// The line as rendered, colour included
  text : String,
  /// Whether it belongs to a tool result, printed behind the `│` gutter
  is_result : bool,
}

impl BodyLine
{
  /// A line of the turn's own content, or the blank line between two pieces
  fn chat( text : &str ) -> Self
  {
    Self { text : text.to_string(), is_result : false }
  }

  /// A line of a tool result
  fn result( text : &str ) -> Self
  {
    Self { text : text.to_string(), is_result : true }
  }

  /// The line as printed, and whether printing cut it short.
  ///
  /// A result line follows a muted `│` gutter — a bare one when the line is
  /// blank, so nothing trails it — and is cut to `limit` display columns when
  /// wider.
  fn print( &self, limit : Option< usize > ) -> ( String, bool )
  {
    if !self.is_result
    {
      return ( self.text.clone(), false );
    }

    let gutter = color::muted( "│" );
    if self.text.is_empty()
    {
      return ( gutter, false );
    }

    match limit
    {
      Some( max ) if display_width( &self.text ) > max =>
        ( format!( "{gutter} {}", ellipsize( &self.text, max ) ), true ),
      _ => ( format!( "{gutter} {}", self.text ), false ),
    }
  }
}

/// The pieces of a turn's body — one per block that renders anything — each
/// split into its lines.
///
/// With `show_results`, a tool call's piece continues with its result's lines,
/// neutralised by `terminal_safe` and trimmed at the end. An empty result
/// adds none: its `↳ empty` label already says everything.
fn turn_pieces(
  turn         : &Turn< '_ >,
  results      : &ToolResults< '_ >,
  show_results : bool,
) -> Vec< Vec< BodyLine > >
{
  turn.blocks()
    .iter()
    .filter_map( | block |
    {
      let mut piece : Vec< BodyLine > = render_block( block, Some( results ) )?
        .split( '\n' )
        .map( BodyLine::chat )
        .collect();

      let answered = match block
      {
        ContentBlock::ToolUse { id, .. } if show_results =>
          results.get( id ).filter( | result | result.lines > 0 ),
        _ => None,
      };
      if let Some( result ) = answered
      {
        let text = terminal_safe( result.content );
        piece.extend( text.lines().map( | line | BodyLine::result( line.trim_end() ) ) );
      }

      Some( piece )
    })
    .collect()
}

/// Join a turn's pieces into its body.
///
/// A blank line separates two pieces only when at least one of them spans
/// multiple lines. Consecutive one-liners — a run of tool calls, typically —
/// stay packed, so a turn that made four calls reads as a list of four rather
/// than four paragraphs. A call printed with its result spans several lines,
/// so it is set apart like any other paragraph.
fn join_pieces( pieces : Vec< Vec< BodyLine > > ) -> Vec< BodyLine >
{
  let mut body = Vec::new();
  let mut previous_spans = false;

  for ( position, piece ) in pieces.into_iter().enumerate()
  {
    let spans = piece.len() > 1;
    if position > 0 && ( previous_spans || spans )
    {
      body.push( BodyLine::chat( "" ) );
    }
    previous_spans = spans;
    body.extend( piece );
  }

  body
}

/// A full turn: rule-line header, then the body, folded unless `full::1` is set.
///
/// Folded, the body stops after [`DEFAULT_BODY_LINES`] lines and a result line
/// is cut at [`RESULT_LINE_MAX`] columns; either raises a hint line naming the
/// call that prints the turn whole.
fn turn_block
(
  ordinal : usize,
  turn : &Turn< '_ >,
  reselect : &Reselect,
  results : &ToolResults< '_ >,
  now : i64,
  options : &RenderOptions,
) -> String
{
  let mut out = rule_line( turn, now );
  out.push( '\n' );

  let body = join_pieces( turn_pieces( turn, results, options.show_results ) );

  // Fold only when the hint actually buys space — it occupies a line itself, so
  // hiding a single line behind it saves nothing and reads as censorship.
  let shown = if options.full || body.len() <= DEFAULT_BODY_LINES + 1
  {
    body.len()
  }
  else
  {
    DEFAULT_BODY_LINES
  };
  let limit = if options.full { None } else { Some( RESULT_LINE_MAX ) };

  let mut cut = 0;
  let printed : Vec< String > = body[ ..shown ]
    .iter()
    .map( | line |
    {
      let ( text, was_cut ) = line.print( limit );
      cut += usize::from( was_cut );
      text
    })
    .collect();
  out.push_str( &printed.join( "\n" ) );

  let hidden = body.len() - shown;
  if hidden > 0 || cut > 0
  {
    let hint = fold_hint( hidden, cut, ordinal, reselect, options.show_results );
    write!( out, "\n{}", color::muted( &hint ) ).unwrap();
  }

  out
}

/// `⋯ 12 more lines · clg .session.tail session_id::aaaaaaaa last::0 index::3 full::1`
///
/// Says what the fold left out — lines hidden, result lines cut short — and
/// names the `.session.tail` call that prints this turn whole: the session by
/// id, so a newer session can't take its place; the `path::` the call resolved
/// its project from; every turn (`last::0`), so `index::` is the turn's ordinal
/// in the session; and `show_results::1` when the call had it, so the lines
/// the hint promises are the lines it prints.
fn fold_hint(
  hidden       : usize,
  cut          : usize,
  ordinal      : usize,
  reselect     : &Reselect,
  show_results : bool,
) -> String
{
  let noun = | count : usize | if count == 1 { "line" } else { "lines" };

  let mut left_out = Vec::new();
  if hidden > 0
  {
    left_out.push( format!( "{hidden} more {}", noun( hidden ) ) );
  }
  if cut > 0
  {
    left_out.push( format!( "{cut} {} cut short", noun( cut ) ) );
  }

  // Fix(BUG-649): the hint reprints the folded turn with `.session.tail` itself.
  // Root cause: it named `.session.show index::<last record>`, but `.session.show`'s
  //   `index::` selects one record and a turn spans several — the folded lines sat
  //   in earlier records, so the hint printed a fragment. It also named no project
  //   and no `show_results::`, and the session only by its 8-character prefix.
  // Pitfall: a "run this to see more" hint is a command; test it by running it.
  let mut call = format!( "clg .session.tail session_id::{}", shell_quote( &reselect.session ) );
  if let Some( path ) = &reselect.path
  {
    write!( call, " path::{}", shell_quote( path ) ).unwrap();
  }
  write!( call, " last::0 index::{ordinal} full::1" ).unwrap();
  if show_results
  {
    call.push_str( " show_results::1" );
  }

  format!( "⋯ {} · {call}", left_out.join( ", " ) )
}

/// `value` as one shell word: as it is when it holds only characters no POSIX
/// shell treats specially, else in double quotes, with the four characters
/// still special inside them (`"`, `\`, `$`, `` ` ``) escaped.
fn shell_quote( value : &str ) -> String
{
  let plain = !value.is_empty()
    && value.chars().all( | c | c.is_ascii_alphanumeric() || "/._-+,:@%=~".contains( c ) );
  if plain
  {
    return value.to_string();
  }

  let mut quoted = String::with_capacity( value.len() + 2 );
  quoted.push( '"' );
  for c in value.chars()
  {
    if matches!( c, '"' | '\\' | '$' | '`' )
    {
      quoted.push( '\\' );
    }
    quoted.push( c );
  }
  quoted.push( '"' );
  quoted
}

/// `-- Claude ----------------------------------- 17h ago · 16:40 --`
///
/// A rule line, not a blank line, marks the turn boundary: message bodies contain
/// blank lines of their own, so whitespace alone can never be an unambiguous
/// separator. Bodies stay flush-left below it, so any line can be copied out
/// without stripping a gutter.
fn rule_line( turn : &Turn< '_ >, now : i64 ) -> String
{
  let left = format!( "── {} ", turn.speaker() );
  let right = format!( " {} · {} ──", relative_time( turn.timestamp(), now ), format_clock( turn.timestamp() ) );
  let fill = RULE_WIDTH
    .saturating_sub( display_width( &left ) + display_width( &right ) )
    .max( 3 );

  format!
  (
    "{}{}{}",
    color::muted( "──" ),
    color::speaker( turn.entry_type(), &format!( " {} ", turn.speaker() ) ),
    color::muted( &format!( "{}{right}", "─".repeat( fill ) ) ),
  )
}

/// `  249  17h  Claude  first line of the turn, elided to fit…`
fn compact_line( ordinal : usize, turn : &Turn< '_ >, results : &ToolResults< '_ >, now : i64 ) -> String
{
  let age = relative_time( turn.timestamp(), now );
  let age = age.strip_suffix( " ago" ).unwrap_or( &age );

  let body = render_blocks_annotated( &turn.blocks(), results ).join( " / " );
  let one_line = body.split_whitespace().collect::< Vec< _ > >().join( " " );

  let prefix = format!( "{ordinal:>4}  {age:>4}  {:<6}  ", turn.speaker() );
  // Fix(BUG-651): the row is measured in display columns, and `ellipsize` walks
  //   the body's own colour codes as zero-width, never cutting one.
  // Root cause: the room and the elision both counted `char`s, so every wide
  //   character overran the row by a column, and with colour on, the codes of
  //   the `⚙` lines were counted as text and could be cut in half.
  // Pitfall: a string that already holds escape codes has no meaningful
  //   character count; elide it with a colour-aware walk, or before colouring.
  let room = RULE_WIDTH.saturating_sub( display_width( &prefix ) ).max( 16 );

  format!( "{}{}", color::muted( &prefix ), ellipsize( &one_line, room ) )
}
