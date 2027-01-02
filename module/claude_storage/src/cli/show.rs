//! `.project.show` and `.session.show` — a project overview, or one session's entries.
// BUG-652 — the header counts messages while `index::` counts records (unit undecided)
// BUG-653 — without `project::`, errors after the lookup are reported as themselves

use core::fmt::Write as FmtWrite;
use unilang::{ VerifiedCommand, ExecutionContext, OutputData, ErrorData, ErrorCode };
use super::storage::{ create_storage, parse_project_parameter, find_session_mut };
use super::scope::{ validate_scope, resolve_scoped_projects, decode_project_display };
use super::format::format_entry_content;
use super::field_selector::{ FieldSelector, format_entry_fields };
use super::color;

/// Display control flags for session output.
// One bool per independent `.session.show` display toggle — they combine freely, so an enum would
// have to enumerate the product.
#[ allow( clippy::struct_excessive_bools ) ]
struct SessionDisplayOptions
{
  show_entries  : bool,
  metadata_only : bool,
  show_tokens   : bool,
  fields        : Option< FieldSelector >,
  index         : Option< usize >,
}

/// Show a project overview (`.project.show`): the project's summary block plus
/// its most recently active session's trailing messages.
///
/// Shows the current directory's project, or the one `project::` names.
/// `detail::sessions` appends every session's ID, entry count, and last timestamp.
///
/// # Errors
///
/// Returns error if a parameter is invalid, storage creation fails, or the
/// project cannot be loaded.
#[ inline ]
pub fn project_show_routine( cmd : VerifiedCommand, _ctx : ExecutionContext )
  -> core::result::Result< OutputData, ErrorData >
{
  let ( fields, index ) = parse_projection( &cmd )?;
  let tail_count = parse_tail_count( &cmd )?;
  let show_sessions_detail = parse_detail( &cmd )?;

  // Note: the show_entries-requires-session_id constraint (former Fix issue-001)
  // is superseded by task 526's project-overview redesign — show_entries here
  // controls raw-list rendering of the tail window (see
  // docs/cli/command/03_project_show.md).
  let show_entries = cmd.get_boolean( "show_entries" ).unwrap_or( false );

  match cmd.get_string( "project" )
  {
    None => show_project_for_cwd_impl( tail_count, show_sessions_detail, show_entries, fields.as_ref(), index ),
    Some( proj ) => show_project_impl( proj, tail_count, show_sessions_detail, show_entries, fields.as_ref(), index ),
  }
}

/// Show one session's entries (`.session.show`).
///
/// Looks the session up in the project `project::` names; otherwise in the
/// projects `scope::` (default `local`, the current directory's project)
/// resolves from `path::`.
///
/// # Errors
///
/// Returns error if `session_id` is blank, a parameter is invalid, storage
/// creation fails, or the session cannot be found.
#[ inline ]
pub fn session_show_routine( cmd : VerifiedCommand, _ctx : ExecutionContext )
  -> core::result::Result< OutputData, ErrorData >
{
  // Fix(issue-030): Reject whitespace-only session_id values.
  //
  // Root cause: cli_main.rs quotes argv values containing spaces before joining into the
  // REPL command line, so `session_id::   ` (spaces only) becomes `session_id::"   "`.
  // The REPL parser preserves the whitespace-only string as a non-empty value, bypassing
  // the prior implicit empty-check that relied on the REPL splitting spaces away.
  //
  // Pitfall: Always trim-validate string parameters with a "must be non-empty" constraint.
  let session_id = match cmd.get_string( "session_id" ).map( str::trim )
  {
    Some( s ) if !s.is_empty() => s,
    _ => return Err( ErrorData::new( ErrorCode::InternalError, "session_id must be non-empty".to_string() ) ),
  };

  let ( fields, index ) = parse_projection( &cmd )?;

  // Fix(issue-022): Accept entries::1 in content mode as a no-op
  //
  // Root cause: A prior "fix" (issue-008) added an error when entries::1 was used
  // in content mode (!metadata_only), intending to prevent a
  // "garbage parameter" scenario. However, the YAML spec explicitly lists
  // `.show session_id::abc123 entries::1` as a valid example (example 6), and
  // content mode already shows all entries by default — entries::1 is a valid
  // no-op in this context.
  //
  // Pitfall: Don't add errors for parameters whose spec examples show them working
  // standalone. A no-op is preferable to an error when the parameter has no
  // additional effect in the current mode. Errors should be reserved for truly
  // incompatible combinations, not for parameters that are simply redundant.
  let opts = SessionDisplayOptions
  {
    show_entries  : cmd.get_boolean( "show_entries" ).unwrap_or( false ),
    metadata_only : cmd.get_boolean( "show_metadata" ).unwrap_or( false ),
    show_tokens   : cmd.get_boolean( "show_tokens" ).unwrap_or( false ),
    fields,
    index,
  };

  // scope::/path:: only steer the search — once project:: names the project, no scope is used.
  match cmd.get_string( "project" )
  {
    None => show_session_in_cwd_impl( session_id, opts, cmd.get_string( "scope" ), cmd.get_string( "path" ) ),
    Some( proj ) => show_session_in_project_impl( session_id, proj, opts ),
  }
}

/// Helper: Parse `fields::`/`index::`, shared by both show commands.
///
/// Validated upfront, shape only: whether `index::` is in range depends on the
/// entry count, known only once storage is loaded (see `narrow_by_index`) —
/// mirroring `tail`'s own upfront negative-value check.
///
/// The `index` conversion cannot panic: it is only reached after the
/// non-positive branch already returned.
fn parse_projection( cmd : &VerifiedCommand )
  -> core::result::Result< ( Option< FieldSelector >, Option< usize > ), ErrorData >
{
  let fields = match cmd.get_string( "fields" )
  {
    Some( s ) => Some( FieldSelector::parse( s ).map_err( | e | ErrorData::new( ErrorCode::InternalError, e ) )? ),
    None => None,
  };
  let index = match cmd.get_integer( "index" )
  {
    Some( v ) if v <= 0 => return Err( ErrorData::new( ErrorCode::InternalError, format!( "index must be a positive integer (1-based), got {v}" ) ) ),
    Some( v ) => Some( usize::try_from( v ).expect( "index <= 0 rejected above" ) ),
    None => None,
  };
  Ok( ( fields, index ) )
}

/// Helper: Parse `last::` into the tail-window size (`0` = uncapped), before
/// any storage access — mirroring `.session.tail`'s own validation shape (see
/// tail.rs) independently, per Design Decision D3.
///
/// `get_integer( "last" )` covers the `l::` alias too: unilang binds an alias to
/// its canonical argument name during semantic analysis, so the routine only ever
/// reads the canonical name (see unilang `semantic/argument_binding.rs`).
///
/// The CLI-facing name is `last::`; the internal name stays `tail_count` because
/// it is the size of the *tail window* this module renders (`write_tail_window`) —
/// an algorithmic term that outlives whatever the parameter happens to be called.
/// The conversion cannot panic: it is only reached after the negative branch returned.
fn parse_tail_count( cmd : &VerifiedCommand ) -> core::result::Result< usize, ErrorData >
{
  let last_raw = cmd.get_integer( "last" ).unwrap_or( 10 );
  if last_raw < 0
  {
    return Err( ErrorData::new( ErrorCode::InternalError, "last must be non-negative".to_string() ) );
  }
  Ok( usize::try_from( last_raw ).expect( "last < 0 rejected above" ) )
}

/// Helper: Parse `detail::` — `true` when the per-session list is appended.
///
/// Parsed locally rather than via a shared `DetailLevel` type: task 525 never
/// introduced one (its own `detail::` validation in `projects.rs` is a private
/// per-command function, not a shared type) — see task 526 checklist item C8.
fn parse_detail( cmd : &VerifiedCommand ) -> core::result::Result< bool, ErrorData >
{
  match cmd.get_string( "detail" ).unwrap_or( "projects" ).to_lowercase().as_str()
  {
    "projects" => Ok( false ),
    "sessions" => Ok( true ),
    other => Err( ErrorData::new( ErrorCode::InternalError, format!( "detail must be projects|sessions, got {other}" ) ) ),
  }
}

/// Helper: Show session in scope-resolved projects (default scope: `local`,
/// i.e. the current directory project — identical to the pre-scope behavior).
fn show_session_in_cwd_impl(
  session_id : &str,
  opts : SessionDisplayOptions,
  scope_raw : Option< &str >,
  path_raw : Option< &str >,
) -> core::result::Result< OutputData, ErrorData >
{
  let storage = create_storage()?;

  let scope = validate_scope( scope_raw, "local" )?;
  let scoped_projects = resolve_scoped_projects( &storage, &scope, path_raw )?;

  for project in &scoped_projects
  {
    if let Ok( output ) = format_session_output( project, session_id, &opts )
    {
      return Ok( output );
    }
  }

  Err( ErrorData::new( ErrorCode::InternalError, format!( "Session '{session_id}' not found in current directory projects" ) ) )
}

/// Helper: Show session in specific project
fn show_session_in_project_impl(
  session_id : &str,
  project_param : &str,
  opts : SessionDisplayOptions,
) -> core::result::Result< OutputData, ErrorData >
{
  let storage = create_storage()?;

  // Parse project parameter
  let proj_id = parse_project_parameter( project_param )
    .map_err( | e | ErrorData::new
    (
      ErrorCode::InternalError,
      format!( "Invalid project parameter: {e}" )
    ))?;

  let project = storage.load_project( &proj_id )
    .map_err( | e | ErrorData::new
    (
      ErrorCode::InternalError,
      format!( "Failed to load project {}: {e}", format_project_id( &proj_id ) )
    ))?;

  format_session_output( &project, session_id, &opts )
}

/// Helper: Show project for current directory
fn show_project_for_cwd_impl(
  tail_count : usize,
  show_sessions_detail : bool,
  show_entries : bool,
  fields : Option< &FieldSelector >,
  index : Option< usize >,
) -> core::result::Result< OutputData, ErrorData >
{
  let storage = create_storage()?;

  let project = storage.load_project_for_cwd()
    .map_err( | e | ErrorData::new
    (
      ErrorCode::InternalError,
      format!( "Failed to load project from current directory: {e}" )
    ))?;

  format_project_output( &project, tail_count, show_sessions_detail, show_entries, fields, index )
}

/// Helper: Show specific project
fn show_project_impl(
  project_param : &str,
  tail_count : usize,
  show_sessions_detail : bool,
  show_entries : bool,
  fields : Option< &FieldSelector >,
  index : Option< usize >,
) -> core::result::Result< OutputData, ErrorData >
{
  let storage = create_storage()?;

  // Parse project parameter
  let proj_id = parse_project_parameter( project_param )
    .map_err( | e | ErrorData::new
    (
      ErrorCode::InternalError,
      format!( "Invalid project parameter: {e}" )
    ))?;

  let project = storage.load_project( &proj_id )
    .map_err( | e | ErrorData::new
    (
      ErrorCode::InternalError,
      format!( "Failed to load project {}: {e}", format_project_id( &proj_id ) )
    ))?;

  format_project_output( &project, tail_count, show_sessions_detail, show_entries, fields, index )
}

/// Helper: Render a `ProjectId` as the plain identifier text a user typed or
/// would recognize — never `{:?}`, which leaks the enum variant name (e.g.
/// `Uuid("does-not-exist-project")` instead of `does-not-exist-project`).
fn format_project_id( id : &claude_storage_core::ProjectId ) -> String
{
  match id
  {
    claude_storage_core::ProjectId::Uuid( s ) => s.clone(),
    claude_storage_core::ProjectId::Path( p ) => p.display().to_string(),
  }
}

/// Helper: Format session output (extracted logic)
///
/// REQ-011: Content-First Display
///
/// Default shows conversation content in readable chat-log format, preceded
/// by the same key:val attribute block used by `show_metadata::1`.
/// Use `show_metadata::1` for metadata-only behavior (suppresses content).
/// `show_stat::1` is accepted but has no effect (see `show_stat` param docs).
/// Use `show_tokens::1` to add token usage counts.
fn format_session_output(
  project : &claude_storage_core::Project,
  session_id : &str,
  opts : &SessionDisplayOptions,
) -> core::result::Result< OutputData, ErrorData >
{
  // Find session
  let mut sessions = project.all_sessions()
    .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to list sessions: {e}" ) ) )?;

  // Fix(issue-011): Support partial UUID matching (first 8 chars)
  //
  // Root cause: Session lookup only did exact string matching without checking
  // if provided ID is a prefix of existing session IDs. Users expect Git-style
  // prefix matching for UUIDs (e.g., "feed0002" matches "feed0002-0000-4000-8000-000000000002").
  //
  // Pitfall: ID lookups should always support prefix matching for UUIDs. Test with
  // both exact and partial IDs to ensure both work. Use production-format test data
  // (actual UUIDs) not test-friendly strings like "test-session-123".
  let session = find_session_mut( &mut sessions, session_id )?;

  // Get session stats
  let stats = session.stats()
    .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to get session stats: {e}" ) ) )?;

  // Format output
  let mut output = String::new();

  // REQ-011: Content-first paradigm
  // - show_metadata::1 → Metadata only (suppresses conversation content)
  // - default → key:val attribute block, then conversation content in chat-log format
  // - show_stat::1 → no-op (block above already shows the equivalent fields)
  // - show_tokens::1 → Adds token usage counts section

  // Always show basic session header
  // Fix(issue-028): derive "entry"/"entries" from count; same pattern as issue-025/027.
  // Root cause: hardcoded plural "entries" produced "Session: abc (1 entries)".
  // Pitfall: "entry" is irregular — singular differs from plural root.
  let entry_noun = if stats.total_entries == 1 { "entry" } else { "entries" };
  writeln!( output, "Session: {} · {} {entry_noun}", session_id, stats.total_entries ).unwrap();

  // Metadata-only mode (show_metadata::1)
  if opts.metadata_only
  {
    write_session_metadata_block( &mut output, session, &stats );

    if opts.show_tokens
    {
      output.push_str( "\nToken Usage:\n" );
      writeln!( output, "- Input: {}", stats.total_input_tokens ).unwrap();
      writeln!( output, "- Output: {}", stats.total_output_tokens ).unwrap();
      writeln!( output, "- Cache Read: {}", stats.total_cache_read_tokens ).unwrap();
      writeln!( output, "- Cache Creation: {}", stats.total_cache_creation_tokens ).unwrap();
    }

    // Old entries::1 behavior (UUID list) for backward compat. `index::`
    // narrows this list to one line (T18/EC-8); `fields::` swaps each line
    // for the same field-projection block used elsewhere — per
    // docs/cli/command/17_session_show.md, it projects "any per-entry rendering"
    // show_metadata::1 includes, which covers this show_entries::1 list.
    if opts.show_entries
    {
      let entries = session.entries()
        .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to load entries: {e}" ) ) )?;

      output.push_str( "\nEntries:\n" );

      let narrowed = narrow_by_index( entries, opts.index )?;
      for ( idx, entry ) in narrowed
      {
        if let Some( selector ) = &opts.fields
        {
          output.push_str( &format_entry_fields( idx + 1, entry, selector ) );
          output.push( '\n' );
        }
        else
        {
          let role_label = color::role( &format!( "{:?}", entry.entry_type ) );
          writeln!
          (
            output,
            "{}. {role_label} · {} · {}",
            idx + 1,
            entry.uuid,
            entry.timestamp
          ).unwrap();
        }
      }
    }
  }
  // Content-first mode (default)
  else
  {
    // Key:val attribute block (same fields/helper as show_metadata::1)
    write_session_metadata_block( &mut output, session, &stats );
    output.push( '\n' );

    let entries = session.entries()
      .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to load entries: {e}" ) ) )?;

    // `index::` narrows the entry set to one message (original position
    // preserved for display numbering); `fields::` swaps chat-log content
    // for an explicit field-by-field block.
    let narrowed = narrow_by_index( entries, opts.index )?;
    for ( pos, entry ) in narrowed
    {
      let formatted = match &opts.fields
      {
        Some( selector ) => format_entry_fields( pos + 1, entry, selector ),
        None => format_entry_content( entry, None ),
      };
      output.push_str( &formatted );
      output.push_str( "\n\n" );
    }

    // Token usage section (show_tokens::1)
    if opts.show_tokens
    {
      output.push_str( "\nToken Usage:\n" );
      writeln!( output, "- Input: {}", stats.total_input_tokens ).unwrap();
      writeln!( output, "- Output: {}", stats.total_output_tokens ).unwrap();
      writeln!( output, "- Cache Read: {}", stats.total_cache_read_tokens ).unwrap();
      writeln!( output, "- Cache Creation: {}", stats.total_cache_creation_tokens ).unwrap();
    }
  }

  Ok( OutputData::new( output, "text" ) )
}

/// Helper: Write the shared key:val attribute block (Path, Agent Session,
/// Total/User/Assistant Entries, First/Last Entry) — used by both
/// `show_metadata::1` mode and the default content-first mode.
fn write_session_metadata_block(
  output  : &mut String,
  session : &claude_storage_core::Session,
  stats   : &claude_storage_core::SessionStats,
)
{
  writeln!( output, "Path: {}", session.storage_path().display() ).unwrap();
  writeln!( output, "Agent Session: {}", stats.is_agent_session ).unwrap();
  writeln!( output, "Total Entries: {}", stats.total_entries ).unwrap();
  writeln!( output, "User Entries: {}", stats.user_entries ).unwrap();
  writeln!( output, "Assistant Entries: {}", stats.assistant_entries ).unwrap();

  if let Some( first ) = &stats.first_timestamp
  {
    writeln!( output, "First Entry: {first}" ).unwrap();
  }

  if let Some( last ) = &stats.last_timestamp
  {
    writeln!( output, "Last Entry: {last}" ).unwrap();
  }
}

/// Helper: Format one raw entry list line (index, type, uuid, timestamp).
///
/// Used by `format_project_output`'s `show_entries::1` tail-window rendering.
/// Deliberately not shared with `format_session_output`'s own equivalent
/// inline block — that function is Out of Scope for task 526 and must stay
/// byte-for-byte untouched (see task 526's Verification Checklist item C9).
fn format_entry_raw( idx : usize, entry : &claude_storage_core::Entry ) -> String
{
  let role_label = color::role( &format!( "{:?}", entry.entry_type ) );
  format!( "{}. {role_label} · {} · {}\n", idx + 1, entry.uuid, entry.timestamp )
}

/// Helper: Narrow an entry slice to the message at 1-based position `index`,
/// or leave it unchanged when `index` is `None`. Each surviving pair keeps
/// the entry's ORIGINAL 0-based position within `entries` — so display
/// numbering (`pos + 1`) still reflects where the message sits in the
/// caller's in-scope set, not "1" after narrowing away everything else.
///
/// # Errors
///
/// Returns the canonical out-of-range error (`docs/cli/param/33_index.md`)
/// when `index` exceeds `entries.len()`.
fn narrow_by_index(
  entries : &[ claude_storage_core::Entry ],
  index   : Option< usize >,
) -> core::result::Result< Vec< ( usize, &claude_storage_core::Entry ) >, ErrorData >
{
  let Some( i ) = index else { return Ok( entries.iter().enumerate().collect() ); };

  entries.get( i - 1 )
    .map( | entry | vec![ ( i - 1, entry ) ] )
    .ok_or_else( || ErrorData::new( ErrorCode::InternalError, format!( "index out of range: {i} · {} entries", entries.len() ) ) )
}

/// Result of `scan_sessions`: earliest `first_timestamp`, latest
/// `last_timestamp`, and the index of the most-recently-active session.
type SessionScanResult = core::result::Result< ( Option< String >, Option< String >, Option< usize > ), ErrorData >;

/// Helper: Single pass computing the project's aggregate first/last entry
/// timestamps and the index of the most-recently-active session — keyed on
/// each session's `SessionStats.last_timestamp`, never filesystem mtime.
fn scan_sessions( sessions : &mut [ claude_storage_core::Session ] ) -> SessionScanResult
{
  let mut first : Option< String > = None;
  let mut last : Option< String > = None;
  let mut best_idx : Option< usize > = None;
  for ( idx, session ) in sessions.iter_mut().enumerate()
  {
    let s = session.stats()
      .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to get session stats: {e}" ) ) )?;
    if let Some( ft ) = &s.first_timestamp
    {
      if first.as_deref().map_or( true, | f | ft.as_str() < f ) { first = Some( ft.clone() ); }
    }
    if let Some( lt ) = &s.last_timestamp
    {
      if last.as_deref().map_or( true, | l | lt.as_str() > l ) { last = Some( lt.clone() ); best_idx = Some( idx ); }
    }
  }
  Ok( ( first, last, best_idx ) )
}

/// Helper: Write the project summary block (Path, Storage, session/entry
/// counts, First/Last Entry) — shared by both `detail::` modes.
fn write_project_summary_block(
  output  : &mut String,
  project : &claude_storage_core::Project,
  stats   : &claude_storage_core::ProjectStats,
  first   : Option< &str >,
  last    : Option< &str >,
)
{
  let dir_name = project.storage_dir()
    .file_name()
    .and_then( | n | n.to_str() )
    .unwrap_or( "" )
    .to_string();
  writeln!( output, "Path: {}", decode_project_display( &dir_name ) ).unwrap();
  writeln!( output, "Storage: {}", project.storage_dir().display() ).unwrap();
  output.push( '\n' );

  writeln!( output, "Sessions: {} · Main: {} · Agent: {}",
    stats.session_count,
    stats.main_session_count,
    stats.agent_session_count
  ).unwrap();
  writeln!( output, "Total Entries: {}", stats.total_entries ).unwrap();

  let first = first.unwrap_or( "unknown" );
  let last = last.unwrap_or( "unknown" );
  writeln!( output, "First Entry: {first}" ).unwrap();
  writeln!( output, "Last Entry: {last}" ).unwrap();
}

/// Helper: Render the most-recently-active session's tail window (last
/// `tail_count` entries; `0` = uncapped) — formatted chat-log content by
/// default, a field-projection block when `fields` is set, or a raw
/// uuid/type/timestamp list when `show_entries` is set. `index` further
/// narrows to exactly one message, counted within this tail-windowed slice
/// (not the full session) — see `docs/cli/param/33_index.md`.
/// Mirrors `tail.rs`'s own slicing idiom independently (no shared helper).
fn write_tail_window(
  output       : &mut String,
  session      : &mut claude_storage_core::Session,
  tail_count   : usize,
  show_entries : bool,
  fields       : Option< &FieldSelector >,
  index        : Option< usize >,
) -> core::result::Result< (), ErrorData >
{
  let entries = session.entries()
    .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to load entries: {e}" ) ) )?;

  let sliced = if tail_count == 0 || tail_count >= entries.len()
  {
    &entries[ .. ]
  }
  else
  {
    &entries[ entries.len() - tail_count.. ]
  };

  let narrowed = narrow_by_index( sliced, index )?;

  for ( idx, entry ) in narrowed
  {
    if let Some( selector ) = fields
    {
      output.push_str( &format_entry_fields( idx + 1, entry, selector ) );
      output.push_str( "\n\n" );
    }
    else if show_entries
    {
      output.push_str( &format_entry_raw( idx, entry ) );
    }
    else
    {
      output.push_str( &format_entry_content( entry, None ) );
      output.push_str( "\n\n" );
    }
  }
  Ok( () )
}

/// Helper: Append the full per-session list (`detail::sessions`) — ID, entry
/// count, last timestamp. Rendering logic unchanged from the pre-task
/// implementation; only its call site is now conditionally gated.
fn write_per_session_list(
  output   : &mut String,
  sessions : &mut [ claude_storage_core::Session ],
) -> core::result::Result< (), ErrorData >
{
  output.push_str( "Sessions:\n" );

  for session in sessions.iter_mut()
  {
    let session_stats = session.stats()
      .map_err( | e | ErrorData::new
      (
        ErrorCode::InternalError,
        format!( "Failed to get session stats: {e}" )
      ))?;

    // Standard: ID + entry count + last timestamp
    let last = session_stats.last_timestamp
      .unwrap_or_else( || "unknown".to_string() );

    // Fix(issue-028): derive "entry"/"entries" from count — sibling of session_count fix.
    // Root cause: hardcoded "entries" produced "(1 entries, last: ...)".
    // Pitfall: "entry" is irregular — singular differs from plural root.
    let e_noun = if session_stats.total_entries == 1 { "entry" } else { "entries" };
    writeln!( output, "  - {} · {} {e_noun} · last: {}",
      session.id(),
      session_stats.total_entries,
      last
    ).unwrap();
  }
  Ok( () )
}

/// Helper: Format project output (extracted logic)
fn format_project_output(
  project : &claude_storage_core::Project,
  tail_count : usize,
  show_sessions_detail : bool,
  show_entries : bool,
  fields : Option< &FieldSelector >,
  index : Option< usize >,
) -> core::result::Result< OutputData, ErrorData >
{
  let stats = project.project_stats()
    .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to get project stats: {e}" ) ) )?;

  let mut sessions = project.sessions()
    .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to list sessions: {e}" ) ) )?;

  let mut output = String::new();

  // Zero-sessions edge case: summary only, skip scan/tail/list entirely.
  // index:: against an empty project still must reject — narrow_by_index
  // on an empty slice yields the canonical out-of-range error (T21).
  if sessions.is_empty()
  {
    if let Some( i ) = index
    {
      narrow_by_index( &[], Some( i ) )?;
    }
    write_project_summary_block( &mut output, project, &stats, None, None );
    return Ok( OutputData::new( output.trim_end().to_string(), "text" ) );
  }

  let ( first, last, best_idx ) = scan_sessions( &mut sessions )?;
  write_project_summary_block( &mut output, project, &stats, first.as_deref(), last.as_deref() );
  output.push( '\n' );

  if let Some( idx ) = best_idx
  {
    write_tail_window( &mut output, &mut sessions[ idx ], tail_count, show_entries, fields, index )?;
  }

  // cli_main.rs's println! contract requires content with no trailing '\n' —
  // trim here so the two `detail::` modes share an identical checkpoint,
  // regardless of how many blank lines the tail window itself ends with.
  let mut output = output.trim_end().to_string();

  if show_sessions_detail
  {
    output.push( '\n' );
    write_per_session_list( &mut output, &mut sessions )?;
    output = output.trim_end().to_string();
  }

  Ok( OutputData::new( output, "text" ) )
}
