//! Folds a session transcript into a [`ContextReport`] (R1–R8).
//!
//! The crate's only entry point. The transcript is read directly here, one line at a
//! time, in file order — not through `claude_storage_core::ContextFold`, which
//! accumulates a cumulative snapshot and does not expose either a line's raw byte
//! length or its wire position, both of which a report row needs.

use std::collections::{ BTreeMap, BTreeSet };
use std::path::{ Path, PathBuf };

use claude_storage_core::{ Attachment, EventKind, SessionEvent };
use json_redact::RedactionPolicy;

use crate::error::{ Error, Result };
use crate::model::
{
  Bands, BlockRow, ContextReport, Force, Layer, LayerRow, Legend, PathKind, PathRow, PathState,
  RedactionLevel, Src,
};
use crate::redact::redact_path;

/// Options controlling how a transcript is folded into a report.
///
/// `repo_root` exists only to give [`RedactionLevel::Paths`] something real to be
/// relative to. `None` is a legitimate choice — the CLI surface that would resolve a
/// root from the working directory is out of this crate's scope (task 565) — and
/// degrades `Paths` to full tokenisation rather than failing.
#[ derive( Debug, Clone ) ]
pub struct FoldOptions
{
  /// Weight bands the legend states and every row's `Wt` is computed under.
  pub bands : Bands,
  /// Redaction level applied to every string field, not only path fields.
  pub redaction : RedactionLevel,
  /// Repository root `RedactionLevel::Paths` paths are shown relative to.
  pub repo_root : Option< PathBuf >,
}

impl Default for FoldOptions
{
  #[ inline ]
  fn default() -> Self
  {
    Self { bands : Bands::default(), redaction : RedactionLevel::default(), repo_root : None }
  }
}

/// Whether a path-bearing attachment claims its content is actually present, or only
/// names the path without carrying it.
#[ derive( Debug, Clone, Copy, PartialEq, Eq ) ]
enum PathClaim
{
  /// The attachment's own content is in context right now.
  ContentLoaded,
  /// The attachment names the path without carrying its content.
  ReferenceOnly,
}

/// Running state threaded through the per-line fold — see [`Accumulator::apply_line`].
#[ derive( Debug, Default ) ]
struct Accumulator
{
  blocks : Vec< BlockRow >,
  paths : Vec< PathRow >,
  unmodelled : BTreeMap< String, u64 >,
  loaded_paths : BTreeSet< String >,
  session_id : String,
  version : Option< String >,
  tokens_remaining : Option< u64 >,
  total_bytes : u64,
  cwd_emitted : bool,
  last_conversation_row : Option< usize >,
  turn_number : usize,
}

impl Accumulator
{
  /// Fold one already-trimmed, non-empty transcript line in.
  ///
  /// A line that is not valid JSON, is not a session line, or belongs to a sidechain
  /// (subagent) conversation is skipped rather than failing the whole fold — mirrors
  /// `claude_storage_core::ContextFold::apply`'s identical policy.
  fn apply_line( &mut self, trimmed : &str, bands : Bands, redact_p : &dyn Fn( &str ) -> String, scrub : &dyn Fn( String ) -> String )
  {
    let Ok( event ) = SessionEvent::from_json_line( trimmed ) else { return };
    if event.is_sidechain
    {
      return;
    }

    if self.session_id.is_empty() && !event.session_id.is_empty()
    {
      self.session_id.clone_from( &event.session_id );
    }
    if event.version.is_some()
    {
      self.version.clone_from( &event.version );
    }

    let position = self.blocks.len() + 1;

    if !self.cwd_emitted
    {
      if let Some( cwd ) = &event.cwd
      {
        self.cwd_emitted = true;
        let raw = cwd.display().to_string();
        let state = if cwd.exists() { PathState::Loaded } else { PathState::Absent };
        self.paths.push( PathRow { row : position, kind : PathKind::Dir, path : scrub( redact_p( &raw ) ), state } );
      }
    }

    if let EventKind::Attachment( Attachment::TotalTokensReminder { remaining : Some( n ) } ) = &event.kind
    {
      self.tokens_remaining = Some( *n );
    }

    // A line's byte count always fits u64 — usize is never wider than 64 bits on any
    // target this crate supports (matches `claude_storage_core::ContextFold`'s identical cast).
    #[ allow( clippy::cast_possible_truncation ) ]
    let bytes = trimmed.len() as u64;
    self.total_bytes += bytes;
    let weight = bands.weigh( bytes );

    let ( src, force ) = classify( &event.kind );
    let is_conversation = event.is_conversation();
    if is_conversation
    {
      self.turn_number += 1;
    }

    let label = scrub( label_for( &event.kind, self.turn_number ) );
    let carries = scrub( carries_for( &event.kind, redact_p ) );

    self.blocks.push( BlockRow { position, label, src, carries, bytes, weight, force } );

    if is_conversation
    {
      self.last_conversation_row = Some( self.blocks.len() - 1 );
    }

    for ( raw_path, kind, claim ) in paths_named( &event.kind )
    {
      let exists = Path::new( &raw_path ).exists();
      let state = match ( claim, exists )
      {
        ( _, false ) => PathState::Absent,
        ( PathClaim::ContentLoaded, true ) =>
        {
          self.loaded_paths.insert( raw_path.clone() );
          PathState::Loaded
        },
        ( PathClaim::ReferenceOnly, true ) if self.loaded_paths.contains( &raw_path ) => PathState::Evicted,
        ( PathClaim::ReferenceOnly, true ) => PathState::Named,
      };
      self.paths.push( PathRow { row : position, kind, path : scrub( redact_p( &raw_path ) ), state } );
    }

    bump_unmodelled( &mut self.unmodelled, &event.kind );
  }

  /// Assemble the final report once every line has been applied.
  fn finish( mut self, bands : Bands, redaction : RedactionLevel, lines_read : u64 ) -> ContextReport
  {
    if let Some( idx ) = self.last_conversation_row
    {
      // Knowable only once the whole stream has been read — the most recent
      // conversation turn is "the turn currently being answered" (`Force::Live`);
      // every earlier one is retained history.
      self.blocks[ idx ].force = Force::Live;
    }

    let layers = partition_layers( &self.blocks, self.total_bytes, bands );
    let legend = Legend { bands, redaction, unit : "bytes" };

    ContextReport
    {
      session_id : self.session_id,
      version : self.version,
      legend,
      blocks : self.blocks,
      paths : self.paths,
      layers,
      // Detecting a contradicted context claim is not one of R1–R8 (task 564's own
      // Out of Scope) — empty is the honest value when no such detection runs, not a
      // stand-in for unimplemented work.
      corrections : Vec::new(),
      unmodelled : self.unmodelled,
      total_bytes : self.total_bytes,
      lines_read,
      tokens_remaining : self.tokens_remaining,
    }
  }
}

/// Fold the session transcript at `path` into a [`ContextReport`].
///
/// # Errors
///
/// Returns [`Error::NoTranscript`] if `path` does not exist, or [`Error::Read`] if it
/// exists but cannot be opened or read.
#[ inline ]
pub fn fold_transcript( path : &Path, options : &FoldOptions ) -> Result< ContextReport >
{
  if !path.exists()
  {
    return Err( Error::NoTranscript { path : path.to_path_buf() } );
  }

  let text = std::fs::read_to_string( path ).map_err( | e |
    Error::Read { path : path.to_path_buf(), source : claude_storage_core::Error::io( e, "read transcript for context report" ) }
  )?;

  let policy = RedactionPolicy::default();
  let repo_root = options.repo_root.as_deref();
  let scrub = | s : String | json_redact::redact_str( &s, &policy );
  let redact_p = | raw : &str | redact_path( raw, options.redaction, repo_root );

  let mut acc = Accumulator::default();
  let mut lines_read : u64 = 0;

  for raw_line in text.lines()
  {
    let trimmed = raw_line.trim();
    if trimmed.is_empty()
    {
      continue;
    }
    lines_read += 1;
    acc.apply_line( trimmed, options.bands, &redact_p, &scrub );
  }

  Ok( acc.finish( options.bands, options.redaction, lines_read ) )
}

/// R4: partition block rows into the fixed layer order, dropping a layer no block used.
fn partition_layers( blocks : &[ BlockRow ], total_bytes : u64, bands : Bands ) -> Vec< LayerRow >
{
  let mut rows_by_layer : BTreeMap< Layer, Vec< usize > > = BTreeMap::new();
  let mut bytes_by_layer : BTreeMap< Layer, u64 > = BTreeMap::new();

  for block in blocks
  {
    let layer = block.src.layer();
    rows_by_layer.entry( layer ).or_default().push( block.position );
    *bytes_by_layer.entry( layer ).or_insert( 0 ) += block.bytes;
  }

  Layer::ALL.into_iter()
    .filter_map( | layer |
    {
      let rows = rows_by_layer.remove( &layer )?;
      let layer_bytes = bytes_by_layer.remove( &layer ).unwrap_or( 0 );
      let share_percent = if total_bytes == 0 { 0.0 } else { ( layer_bytes as f64 / total_bytes as f64 ) * 100.0 };
      Some( LayerRow { layer, rows, bytes : layer_bytes, weight : bands.weigh( layer_bytes ), share_percent } )
    })
    .collect()
}

/// R7: count an envelope or attachment kind this build does not model.
fn bump_unmodelled( unmodelled : &mut BTreeMap< String, u64 >, event_kind : &EventKind )
{
  let name = match event_kind
  {
    EventKind::Other { kind } | EventKind::Attachment( Attachment::Other { kind } ) => kind.clone(),
    _ => return,
  };
  *unmodelled.entry( name ).or_insert( 0 ) += 1;
}

/// R2: assign each block exactly one `Src` and one `Force`.
///
/// `User`/`Assistant` provisionally get [`Force::History`] — the single most recent
/// conversation row is promoted to [`Force::Live`] by [`Accumulator::finish`] once the
/// whole stream has been read, since "most recent" is only knowable after the last line.
fn classify( event_kind : &EventKind ) -> ( Src, Force )
{
  match event_kind
  {
    EventKind::User => ( Src::Usr, Force::History ),
    EventKind::Assistant => ( Src::Ast, Force::History ),
    // Permission mode is a behavioural constraint, not a mere fact.
    EventKind::PermissionMode { .. } => ( Src::Rem, Force::Rule ),
    EventKind::Attachment( attachment ) => classify_attachment( attachment ),
    // `System`/`Mode`/`LastPrompt`/`AiTitle`/`QueueOperation` telemetry, and any kind
    // (including `Other`) this crate's schema does not specially handle, are all
    // harness-side facts with no behavioural demand — merged deliberately, not an
    // oversight (`clippy::match_same_arms`).
    _ => ( Src::Rem, Force::Data ),
  }
}

/// `Attachment`'s half of R2 — see `classify`.
fn classify_attachment( attachment : &Attachment ) -> ( Src, Force )
{
  match attachment
  {
    Attachment::DeferredToolsDelta { .. } | Attachment::AgentListingDelta { .. } | Attachment::SkillListing { .. } =>
      ( Src::Fn, Force::Catalog ),
    Attachment::McpInstructionsDelta { .. } | Attachment::CommandPermissions { .. } => ( Src::Cfg, Force::Rule ),
    Attachment::InvokedSkills { .. } | Attachment::EditedTextFile { .. } | Attachment::File { .. } =>
      ( Src::Fn, Force::Evidence ),
    Attachment::TotalTokensReminder { .. } | Attachment::TaskReminder { .. } | Attachment::DateChange { .. } =>
      ( Src::Rem, Force::Data ),
    Attachment::TaskStatus { .. } => ( Src::Fn, Force::Data ),
    Attachment::QueuedCommand { .. } => ( Src::Usr, Force::Dormant ),
    // `CompactFileReference` (a reference with nothing to assert about its force),
    // `Other`, and any future variant this crate's schema does not yet model —
    // merged deliberately, not an oversight (`clippy::match_same_arms`).
    _ => ( Src::Fn, Force::Info ),
  }
}

/// Block label — `M{n} · {role}` for conversation turns, a short structural name otherwise.
fn label_for( event_kind : &EventKind, turn_number : usize ) -> String
{
  match event_kind
  {
    EventKind::User => format!( "M{turn_number} · user" ),
    EventKind::Assistant => format!( "M{turn_number} · assistant" ),
    EventKind::System { subtype, .. } => format!( "system: {subtype}" ),
    EventKind::Mode { .. } => "mode change".to_string(),
    EventKind::PermissionMode { .. } => "permission mode change".to_string(),
    EventKind::LastPrompt { .. } => "last-prompt pointer".to_string(),
    EventKind::AiTitle { .. } => "generated title".to_string(),
    EventKind::QueueOperation { .. } => "queue operation".to_string(),
    EventKind::Attachment( attachment ) => label_for_attachment( attachment ),
    EventKind::Other { kind } => format!( "unmodelled: {kind}" ),
    _ => "unmodelled".to_string(),
  }
}

/// `Attachment`'s half of block labelling — see `label_for`.
fn label_for_attachment( attachment : &Attachment ) -> String
{
  let name : &str = match attachment
  {
    Attachment::TotalTokensReminder { .. } => "token budget reminder",
    Attachment::DeferredToolsDelta { .. } => "tool roster delta",
    Attachment::AgentListingDelta { .. } => "agent roster delta",
    Attachment::McpInstructionsDelta { .. } => "mcp instructions delta",
    Attachment::SkillListing { .. } => "skill listing",
    Attachment::InvokedSkills { .. } => "invoked skills",
    Attachment::TaskReminder { .. } => "task reminder",
    Attachment::TaskStatus { .. } => "task status",
    Attachment::CommandPermissions { .. } => "command permissions",
    Attachment::QueuedCommand { .. } => "queued command",
    Attachment::EditedTextFile { .. } => "edited file",
    Attachment::CompactFileReference { .. } => "compact file reference",
    Attachment::File { .. } => "file attachment",
    Attachment::DateChange { .. } => "date change",
    Attachment::Other { kind } => return format!( "unmodelled attachment: {kind}" ),
    _ => return "unmodelled attachment".to_string(),
  };
  name.to_string()
}

/// One-line, non-content summary of what a block holds — never the message text
/// itself (`docs/invariant/001_no_private_data.md`). Any embedded path is run through
/// `redact_p` while this string is built, so a raw path is never assembled and then
/// stripped back out; it is never assembled unredacted in the first place.
fn carries_for( event_kind : &EventKind, redact_p : &dyn Fn( &str ) -> String ) -> String
{
  match event_kind
  {
    EventKind::User => "user turn".to_string(),
    EventKind::Assistant => "assistant turn".to_string(),
    EventKind::System { subtype, duration_ms, message_count } => match ( duration_ms, message_count )
    {
      ( Some( d ), Some( m ) ) => format!( "{subtype}: {d}ms, {m} messages" ),
      ( Some( d ), None ) => format!( "{subtype}: {d}ms" ),
      _ => subtype.clone(),
    },
    EventKind::Mode { mode } => format!( "mode changed to {mode}" ),
    EventKind::PermissionMode { permission_mode } => format!( "permission mode changed to {permission_mode}" ),
    EventKind::LastPrompt { .. } => "pointer to most recent prompt".to_string(),
    // The generated title is derived from conversation content; stating its length
    // says something real about the block without reproducing that content.
    EventKind::AiTitle { title } => format!( "generated title ({} chars)", title.chars().count() ),
    EventKind::QueueOperation { operation } => format!( "queue operation: {operation}" ),
    EventKind::Attachment( attachment ) => carries_for_attachment( attachment, redact_p ),
    EventKind::Other { kind } => format!( "unmodelled event kind: {kind}" ),
    _ => "unmodelled event".to_string(),
  }
}

/// `Attachment`'s half of block summarising — see `carries_for`.
fn carries_for_attachment( attachment : &Attachment, redact_p : &dyn Fn( &str ) -> String ) -> String
{
  match attachment
  {
    Attachment::TotalTokensReminder { remaining } => match remaining
    {
      Some( n ) => format!( "{n} tokens remaining" ),
      None => "token budget reminder (unparsed)".to_string(),
    },
    Attachment::DeferredToolsDelta { added, removed, readded, pending_mcp_servers } => format!
    (
      "+{} -{} tools ({} readded, {} mcp pending)",
      added.len(), removed.len(), readded.len(), pending_mcp_servers.len(),
    ),
    Attachment::AgentListingDelta { added, removed, is_initial } =>
      format!( "agent roster {}: +{} -{}", if *is_initial { "listing" } else { "delta" }, added.len(), removed.len() ),
    Attachment::McpInstructionsDelta { added, removed } => format!( "mcp instructions: +{} -{}", added.len(), removed.len() ),
    Attachment::SkillListing { names, skill_count, is_initial } => format!
    (
      "{} skill listing: {} of {} reported",
      if *is_initial { "initial" } else { "replacement" }, names.len(), skill_count,
    ),
    Attachment::InvokedSkills { skills } => format!( "{} skill(s) invoked", skills.len() ),
    Attachment::TaskReminder { item_count } => format!( "{item_count} pending task(s)" ),
    Attachment::TaskStatus { task_type, status, .. } => format!( "task [{task_type}] -> {status}" ),
    Attachment::CommandPermissions { allowed_tools } => format!( "{} allowed tool(s)", allowed_tools.len() ),
    // `prompt` is message content (docs/invariant/001) and is deliberately never
    // read here, even though `QueuedCommand` carries it.
    Attachment::QueuedCommand { command_mode, .. } => match command_mode
    {
      Some( mode ) => format!( "queued command (mode: {mode})" ),
      None => "queued command".to_string(),
    },
    Attachment::EditedTextFile { filename } => format!( "edited file re-shown: {}", redact_p( filename ) ),
    Attachment::CompactFileReference { filename, .. } => format!( "file reference (post-compact): {}", redact_p( filename ) ),
    Attachment::File { filename, .. } => format!( "file attached: {}", redact_p( filename ) ),
    Attachment::DateChange { new_date } => format!( "date changed to {new_date}" ),
    Attachment::Other { kind } => format!( "unmodelled attachment kind: {kind}" ),
    _ => "unmodelled attachment".to_string(),
  }
}

/// R3: every path an event names, paired with its kind and whether it claims the
/// path's content is loaded or only referenced.
fn paths_named( event_kind : &EventKind ) -> Vec< ( String, PathKind, PathClaim ) >
{
  let EventKind::Attachment( attachment ) = event_kind else { return Vec::new() };

  match attachment
  {
    Attachment::File { filename, .. } | Attachment::EditedTextFile { filename } =>
      vec![ ( filename.clone(), PathKind::File, PathClaim::ContentLoaded ) ],
    Attachment::CompactFileReference { filename, .. } =>
      vec![ ( filename.clone(), PathKind::File, PathClaim::ReferenceOnly ) ],
    _ => Vec::new(),
  }
}
