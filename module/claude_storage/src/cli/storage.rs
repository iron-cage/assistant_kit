//! Shared storage utilities: factory, validation, addressing helpers.
//!
//! Collected here because every command routine depends on at least one of
//! these functions, so a single import site per module (`use super::storage::*`)
//! is cleaner than scattering them across individual command files.
// BUG-653 — `project_holding_session` separates "which project?" from "run the command"
// BUG-654 — an exact session id wins; a prefix resolves only when it is unique
// BUG-657 — a blank session id is rejected where it is read, never looked up
// BUG-658 — a blank `path::` or `project::` is rejected where it is read
// BUG-661 — how `load_project_for_param`'s error names the project
// BUG-662 — the read-error sites' note: `exit_2_error` came with its fix, for misses
// BUG-665 — a storage read error exits 2, given by `storage_error` from its cause
// BUG-666 — a scan warns of a project or session it skips

use unilang::{ VerifiedCommand, ErrorData, ErrorCode };
use claude_storage_core::Storage;
use super::exit_code::exit_2_error;

// ─── storage factory ───────────────────────────────────────────────────────

/// Create a `Storage` instance, respecting `CLAUDE_STORAGE_ROOT` env var.
///
/// Precedence: `CLAUDE_STORAGE_ROOT` env var > `~/.claude/` default.
/// An empty env var falls back to the default. Does not override an explicit
/// `path::` command parameter — callers handling `path::` must use
/// `Storage::with_root()` directly (see `status_routine`).
///
/// # Errors
///
/// Returns an `ErrorData` if storage creation fails (e.g., path does not exist).
pub( super ) fn create_storage() -> core::result::Result< Storage, ErrorData >
{
  match std::env::var( "CLAUDE_STORAGE_ROOT" )
  {
    Ok( root ) if !root.is_empty() =>
      Ok( Storage::with_root( std::path::Path::new( &root ) ) ),
    _ =>
      Storage::new()
        .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to create storage: {e}" ) ) ),
  }
}

// ─── storage read failures ─────────────────────────────────────────────────

/// The command's error for a failed storage operation: `message`, exiting 2
/// when `cause` is a read error (`Error::Io`), as every `Exit` line gives for a
/// storage read error, and 1 otherwise: a miss, a bad path, or storage that was
/// read and holds something wrong.
///
/// Fix(BUG-665): every site that turns a failed storage read into the command's
/// error builds it here.
///
/// Root cause: the sites built their error with `ErrorData::new`, which exits 1.
/// `exit_2_error` came with BUG-662 for misses, and the read-error sites were
/// never part of that sweep.
///
/// Pitfall: `exit_2_error` records its code when the error is built, so build it
/// only where it's returned: an error kept for later, or only warned about,
/// would give its 2 to whatever fails next.
#[ must_use ]
pub( super ) fn storage_error( message : String, cause : &claude_storage_core::Error ) -> ErrorData
{
  match cause
  {
    claude_storage_core::Error::Io { .. } => exit_2_error( message ),
    _ => ErrorData::new( ErrorCode::InternalError, message ),
  }
}

/// Warn on stderr that a scan passes over `project`, whose sessions can't be
/// listed: `Warning: skipping project {storage dir}: {cause}`.
///
/// Fix(BUG-666): a scan warns of each project or session it can't read, and
/// goes on with the rest.
///
/// Root cause: eight scans dropped a read error with `let Ok( x ) = read() else
/// { continue }` and said nothing, and three ended on one with `?`.
///
/// Pitfall: `let Ok( x ) = read() else { continue }` reads like graceful
/// handling, but the result comes out short with nothing to say so.
pub( super ) fn warn_skipped_project(
  project : &claude_storage_core::Project,
  cause   : &impl core::fmt::Display,
)
{
  eprintln!( "Warning: skipping project {}: {cause}", project.storage_dir().display() );
}

/// Warn on stderr that a scan passes over `session`, which can't be read:
/// `Warning: skipping session {file}: {cause}`. See [`warn_skipped_project`]
/// for BUG-666.
pub( super ) fn warn_skipped_session(
  session : &claude_storage_core::Session,
  cause   : &impl core::fmt::Display,
)
{
  eprintln!( "Warning: skipping session {}: {cause}", session.storage_path().display() );
}

// ─── path resolution ───────────────────────────────────────────────────────

/// Resolve path parameter with smart detection
///
/// ## Behavior
///
/// - `.` → Current working directory (absolute)
/// - `..` → Parent directory (absolute)
/// - `~` → Home directory (absolute)
/// - `~/path` → Home + path (absolute)
/// - `/abs/path` → Use as-is (already absolute)
/// - `rel/path` → Resolve to absolute
/// - `pattern` → Use as-is (no path separators = pattern)
///
/// ## Examples
///
/// ```text
/// // Current dir: /home/user/project
/// resolve_path_parameter(".") → "/home/user/project"
/// resolve_path_parameter("..") → "/home/user"
/// resolve_path_parameter("~") → "/home/user"
/// resolve_path_parameter("myproject") → "myproject" (unchanged)
/// ```
pub( super ) fn resolve_path_parameter( param : &str ) -> core::result::Result< String, String >
{
  use std::path::Path;

  match param
  {
    // Current directory
    "." =>
    {
      std::env::current_dir()
        .map( | p | p.to_string_lossy().to_string() )
        .map_err( | e | format!( "Failed to get current directory: {e}" ) )
    },

    // Parent directory
    ".." =>
    {
      let current = std::env::current_dir()
        .map_err( | e | format!( "Failed to get current directory: {e}" ) )?;

      let parent = current.parent()
        .ok_or_else( || "Current directory has no parent".to_string() )?;

      Ok( parent.to_string_lossy().to_string() )
    },

    // Home directory or home + relative path
    s if s.starts_with( '~' ) =>
    {
      let home = std::env::var( "HOME" )
        .map_err( | e | format!( "Failed to get HOME directory: {e}" ) )?;

      if s.len() == 1
      {
        // Just "~"
        Ok( home )
      }
      else if let Some( stripped ) = s.strip_prefix( "~/" )
      {
        // "~/path"
        let path = Path::new( &home ).join( stripped );
        Ok( path.to_string_lossy().to_string() )
      }
      else
      {
        // "~user" not supported, use as-is
        Ok( s.to_string() )
      }
    },

    // Absolute path - use as-is
    s if s.starts_with( '/' ) =>
    {
      Ok( s.to_string() )
    },

    // Relative path with separators - resolve to absolute
    s if s.contains( '/' ) =>
    {
      let current = std::env::current_dir()
        .map_err( | e | format!( "Failed to get current directory: {e}" ) )?;

      let resolved = current.join( s );
      Ok( resolved.to_string_lossy().to_string() )
    },

    // Pattern (no path separators) - use as-is
    s =>
    {
      Ok( s.to_string() )
    },
  }
}

// ─── project addressing ────────────────────────────────────────────────────

/// Parse project parameter into `ProjectId`
///
/// Supports multiple formats:
/// - Absolute path: `/home/user/project` → `ProjectId::Path`
/// - Path-encoded: `-home-user-project` → `ProjectId::Path` (decoded)
/// - UUID: `abc-123-def` → `ProjectId::Uuid`
/// - Debug format: `Path("/home/user/project")` → `ProjectId::Path`
///
/// # Fix
///
/// Fix(issue-project-param-2025-11-30): Project parameter always treated as UUID
///
/// # Root Cause
///
/// Code at line 239 hardcoded `ProjectId::uuid(proj_id)` without checking
/// if the parameter was a path. This caused all path projects to fail with
/// "Project not found" error.
///
/// # Pitfall
///
/// When accepting string parameters that could have multiple formats, always
/// implement smart detection logic. Hardcoding assumptions about parameter
/// format leads to silent failures for valid inputs.
///
/// # Errors
///
/// Returns error if a path-encoded input cannot be decoded, or if the current
/// directory cannot be resolved for relative path inputs.
#[ inline ]
pub fn parse_project_parameter( input : &str )
  -> core::result::Result< claude_storage_core::ProjectId, String >
{
  use claude_storage_core::{ ProjectId, decode_path };
  use std::path::PathBuf;

  // [1] Debug format `Path("…")`, as the removed `.list` command once printed it
  if let Some( path_str ) = input.strip_prefix( "Path(\"" ).and_then( | s | s.strip_suffix( "\")" ) )
  {
    return Ok( ProjectId::path( path_str ) );
  }

  // [2] Check for absolute path (cross-platform)
  let path = PathBuf::from( input );
  if path.is_absolute()
  {
    return Ok( ProjectId::path( input ) );
  }

  // [3] Check for path-encoded
  if input.starts_with( '-' )
  {
    match decode_path( input )
    {
      Ok( decoded ) => return Ok( ProjectId::path( decoded ) ),
      Err( e ) => return Err( format!( "Failed to decode path: {e}" ) ),
    }
  }

  // Fix(issue-013): Handle relative paths (".", "..", "~", "./foo", "../bar")
  //
  // Root cause: Only checked for absolute paths and path-encoded, missing relative
  // path conventions that users commonly use for directory references.
  //
  // Pitfall: Assuming only absolute paths need path treatment; users commonly use
  // "." for CWD, ".." for parent, "~" for home in shell contexts.

  // [4] Check for home directory expansion (~)
  if input == "~" || input.starts_with( "~/" )
  {
    let home = std::env::var( "HOME" )
      .map_err( | _ | "HOME environment variable not set".to_string() )?;
    let expanded = if input == "~"
    {
      home
    }
    else
    {
      format!( "{}{}", home, &input[ 1.. ] )
    };
    return Ok( ProjectId::path( expanded ) );
  }

  // [5] Check for relative path markers (".", "..", "./", "../")
  if input == "." || input == ".." ||
     input.starts_with( "./" ) || input.starts_with( "../" )
  {
    // Get current working directory and resolve relative path
    let cwd = std::env::current_dir()
      .map_err( | e | format!( "Failed to get current directory: {e}" ) )?;
    let path = cwd.join( input );

    // For "." and "..", try to canonicalize (they should exist)
    // For "./foo" patterns, normalize without requiring existence
    if input == "." || input == ".."
    {
      match path.canonicalize()
      {
        Ok( abs_path ) => return Ok( ProjectId::path( abs_path.to_string_lossy().to_string() ) ),
        Err( e ) => return Err( format!( "Failed to resolve path '{input}': {e}" ) ),
      }
    }

    // For "./foo" or "../bar" - normalize path components without canonicalize
    // This handles non-existent paths correctly
    use std::path::Component;
    let mut normalized = PathBuf::new();
    for component in path.components()
    {
      match component
      {
        Component::ParentDir =>
        {
          normalized.pop();
        }
        Component::CurDir =>
        {
          // Skip "." components
        }
        _ => normalized.push( component ),
      }
    }
    return Ok( ProjectId::path( normalized.to_string_lossy().to_string() ) );
  }

  // [6] Default: UUID
  Ok( ProjectId::uuid( input ) )
}

/// Parse a raw project ID string and load the corresponding project.
///
/// Combines `parse_project_parameter` + `storage.load_project` into a single
/// call, eliminating the repeated two-step pattern at every command site that
/// accepts a `project::` parameter.
///
/// # Errors
///
/// Returns `ErrorData` when parsing fails or the project cannot be loaded; a
/// failed load is `Failed to load project {proj_id}: {cause}`.
pub( super ) fn load_project_for_param(
  storage  : &Storage,
  proj_id  : &str,
) -> core::result::Result< claude_storage_core::Project, ErrorData >
{
  let id = parse_project_parameter( proj_id )
    .map_err( | e | ErrorData::new( ErrorCode::InternalError, e ) )?;
  // Fix(BUG-661)
  // Root cause: the error named no project, while `.project.show` and
  // `.session.show` named the parsed id, which for a path-encoded `-a-b` is `/a/b`.
  // Pitfall: name the value as given, never the parsed id: decoding turns it
  // into a path the user never typed.
  storage.load_project( &id )
    .map_err( | e | storage_error( format!( "Failed to load project {proj_id}: {e}" ), &e ) )
}

/// The value of the session id parameter `name`, trimmed; `None` when it is not
/// given.
///
/// Every routine that reads a `SessionId` reads it here, so a blank value is
/// rejected the same way whichever command is given it.
///
/// # Errors
///
/// Returns `ErrorData` (`session_id must be non-empty`) when the value is empty
/// or spaces only.
///
/// Fix(issue-030): whitespace-only values are rejected, not only empty ones.
///
/// Root cause: `cli_main.rs` quotes argv values containing spaces before joining
/// them into the REPL command line, so `session_id::   ` (spaces only) becomes
/// `session_id::"   "`. The REPL parser preserves the whitespace-only string as a
/// non-empty value, bypassing the prior implicit empty-check that relied on the
/// REPL splitting spaces away.
///
/// Pitfall: always trim-validate string parameters with a "must be non-empty"
/// constraint; `"   ".is_empty()` is false.
///
/// Fix(BUG-657): one reader for every session id parameter.
///
/// Root cause: only `.session.show` and `.session.tail` trimmed and rejected a
/// blank id, each with its own copy of this check. `.session.export`,
/// `.session.search` and `.storage.count` passed `""` to [`session_match`], which
/// every id `starts_with`, and acted on a project's only session.
///
/// Pitfall: a prefix lookup turns an empty string into a wildcard; a check copied
/// into the routines that remembered it misses the ones that did not.
pub( super ) fn session_id_param< 'c >(
  cmd  : &'c VerifiedCommand,
  name : &str,
) -> core::result::Result< Option< &'c str >, ErrorData >
{
  non_blank( cmd.get_string( name ).map( str::trim ), "session_id must be non-empty" )
}

/// The value of the `StoragePath` parameter `name` — `path::` or `output::` —
/// as given; `None` when it is not given.
///
/// Unlike a session id, a path is not trimmed: spaces may be part of it. Only a
/// value of nothing but spaces is blank.
///
/// # Errors
///
/// Returns `ErrorData` (`path must be non-empty`) when the value is empty or
/// spaces only.
///
/// Fix(BUG-658): every `StoragePath` and `ProjectId` parameter is read here or
/// in [`project_id_param`], and a blank one is rejected.
///
/// Root cause: every routine read `path::`, `output::` and `project::` with
/// `cmd.get_string` and passed the value on. [`resolve_path_parameter`] keeps a
/// value without `/` as a relative path, and [`parse_project_parameter`] makes
/// a UUID of any value no other format claims, so `""` named the cwd or the
/// storage's own `projects/` directory.
///
/// Pitfall: the parser rejects a bare `path::`, never a quoted `""` or spaces;
/// a resolver with a catch-all arm turns whatever gets past it into a target.
pub( super ) fn storage_path_param< 'c >(
  cmd  : &'c VerifiedCommand,
  name : &str,
) -> core::result::Result< Option< &'c str >, ErrorData >
{
  non_blank( cmd.get_string( name ), "path must be non-empty" )
}

/// The value of `project::`, as given; `None` when it is not given.
///
/// # Errors
///
/// Returns `ErrorData` (`project must be non-empty`) when the value is empty or
/// spaces only. See [`storage_path_param`] for BUG-658.
pub( super ) fn project_id_param( cmd : &VerifiedCommand )
  -> core::result::Result< Option< &str >, ErrorData >
{
  non_blank( cmd.get_string( "project" ), "project must be non-empty" )
}

/// `value`, or the error `message` when it is empty or spaces only.
fn non_blank< 'c >( value : Option< &'c str >, message : &str )
  -> core::result::Result< Option< &'c str >, ErrorData >
{
  match value
  {
    Some( given ) if given.trim().is_empty() =>
      Err( ErrorData::new( ErrorCode::InternalError, message.to_string() ) ),
    other => Ok( other ),
  }
}

/// How a session id resolves among one project's sessions.
pub( super ) enum SessionMatch
{
  /// Position of the one session the id names: the session whose id equals it,
  /// else the only session whose id starts with it
  Found( usize ),
  /// No session's id equals or starts with it
  Missing,
  /// Several sessions' ids start with it and none equals it — their ids, sorted
  Ambiguous( Vec< String > ),
}

/// Resolve `session_id` among `sessions`: an exact id wins, then a prefix that
/// exactly one session carries; a prefix several carry is ambiguous.
///
/// The answer never depends on the order `sessions` comes in — core lists
/// session files in `read_dir` order, which is no order at all.
///
/// Fix(BUG-654): exact match first, then a unique prefix, else `Ambiguous`.
///
/// Root cause: one `find` over `id == x || id.starts_with( x )` let directory
/// order decide between an exact id and the longer ids it prefixes (`-work`
/// lost to `-workday`), and silently picked one session for a shared prefix.
///
/// Pitfall: a lookup that accepts abbreviations must rank its matches; "the
/// first match" in an unordered list differs between filesystems and copies.
pub( super ) fn session_match(
  sessions   : &[ claude_storage_core::Session ],
  session_id : &str,
) -> SessionMatch
{
  if let Some( index ) = sessions.iter().position( | s | s.id() == session_id )
  {
    return SessionMatch::Found( index );
  }

  let prefixed : Vec< usize > = sessions.iter()
    .enumerate()
    .filter( | ( _, s ) | s.id().starts_with( session_id ) )
    .map( | ( index, _ ) | index )
    .collect();

  match prefixed.as_slice()
  {
    [] => SessionMatch::Missing,
    [ index ] => SessionMatch::Found( *index ),
    several =>
    {
      let mut ids : Vec< String > = several.iter()
        .map( | &index | sessions[ index ].id().to_string() )
        .collect();
      ids.sort();
      SessionMatch::Ambiguous( ids )
    }
  }
}

/// The error for a `session_id` that is a prefix of several sessions' `ids`:
/// `session_id '-wor' matches 5 sessions: -work, -work2, …` — at most five
/// ids named, in the order given, then `…`.
pub( super ) fn ambiguous_session_error( session_id : &str, ids : &[ String ] ) -> ErrorData
{
  const NAMED : usize = 5;

  let mut named = ids.iter().take( NAMED ).map( String::as_str ).collect::< Vec< _ > >().join( ", " );
  if ids.len() > NAMED
  {
    named.push_str( ", …" );
  }
  ErrorData::new
  (
    ErrorCode::InternalError,
    format!( "session_id '{session_id}' matches {} sessions: {named}", ids.len() ),
  )
}

/// Find a mutable session reference by exact ID or unique prefix ([`session_match`]).
///
/// Both full UUIDs and 8-character prefixes resolve, and so does any other
/// prefix exactly one session carries.
///
/// # Errors
///
/// Returns `ErrorData` when no session matches (`Session not found: …`), or when
/// `session_id` is a prefix of several sessions and the id of none
/// ([`ambiguous_session_error`]).
///
/// Fix(BUG-490): Reverted `s.id().contains(session_id)` to
/// `s.id().starts_with(session_id)`.
///
/// Root cause: commit a405168a ("docs: restructure CLI documentation...")
/// accidentally changed this predicate from `starts_with` to `contains` while
/// performing unrelated refactor work in the same commit — the doc comment
/// above was never updated, so it kept describing the pre-regression
/// contract this fix restores.
///
/// Pitfall: a commit's stated scope is not proof of its actual diff; grep the
/// full diff of any large commit touching source files for unrelated
/// mechanical changes, even when the message says "docs" only.
pub( super ) fn find_session_mut< 'a >(
  sessions   : &'a mut [ claude_storage_core::Session ],
  session_id : &str,
) -> core::result::Result< &'a mut claude_storage_core::Session, ErrorData >
{
  match session_match( sessions, session_id )
  {
    SessionMatch::Found( index ) => Ok( &mut sessions[ index ] ),
    SessionMatch::Missing =>
      Err( ErrorData::new( ErrorCode::InternalError, format!( "Session not found: {session_id}" ) ) ),
    SessionMatch::Ambiguous( ids ) => Err( ambiguous_session_error( session_id, &ids ) ),
  }
}

/// The first of `projects` holding a session `session_id` names, or `None` when
/// none holds one.
///
/// Answers only "which project?" — the caller then runs its command against that
/// project and reports whatever that fails with as itself. A project whose
/// sessions can't be listed is passed over while another may hold the session;
/// when none does, the first listing failure is the error, since "not found"
/// can't be claimed for a project that was never searched.
///
/// # Errors
///
/// Returns `ErrorData` when `session_id` is a prefix of several sessions of one
/// project ([`ambiguous_session_error`]), or when no project holds the session
/// and some project's sessions could not be listed.
///
/// Fix(BUG-653): the lookup is separated from the command it serves.
///
/// Root cause: `.session.show` and `.session.export` ran the whole command per
/// candidate project inside `if let Ok( … )`, so an error raised after the
/// session was found (an out-of-range `index::`, a failed write) was discarded
/// and reported as "not found".
///
/// Pitfall: `if let Ok( x ) = f() { return x }` in a search loop turns every
/// failure of `f` into "not found" — right only when `f` can fail no other way.
///
/// The first listing failure is kept as its cause, and its error is built only
/// when it's returned ([`storage_error`], BUG-665): the session may yet be found
/// in a project listed after it.
pub( super ) fn project_holding_session< 'p >(
  projects   : &'p [ claude_storage_core::Project ],
  session_id : &str,
) -> core::result::Result< Option< &'p claude_storage_core::Project >, ErrorData >
{
  let mut listing_failure = None;

  for project in projects
  {
    match project.all_sessions()
    {
      Ok( sessions ) => match session_match( &sessions, session_id )
      {
        SessionMatch::Found( _ ) => return Ok( Some( project ) ),
        SessionMatch::Missing => {}
        SessionMatch::Ambiguous( ids ) => return Err( ambiguous_session_error( session_id, &ids ) ),
      },
      Err( e ) =>
      {
        listing_failure.get_or_insert( e );
      }
    }
  }

  listing_failure.map_or
  (
    Ok( None ),
    | e | Err( storage_error( format!( "Failed to list sessions: {e}" ), &e ) ),
  )
}

/// Find the mutable reference to the most recently modified, content-qualifying
/// non-agent session.
///
/// Used as the zero-parameter fallback when no `topic::` is given — real Claude
/// Code sessions are UUID-named, not topic-tagged, so guessing a fixed
/// `-{topic}` session ID cannot find them (BUG-488). Recency (file mtime) is the
/// same signal `claude_storage_core::continuation` uses for `--continue`-style
/// "resume the current session" resolution elsewhere in this ecosystem.
///
/// Agent sessions (`id` starting with `agent-`) are excluded, matching
/// `continuation::most_recent_session_in_dir`'s own exclusion — a sub-agent's
/// sidecar session file being newer than the main session must never make the
/// fallback show sub-agent content instead of the main conversation.
///
/// Among non-agent candidates, only a session with at least one recorded entry
/// (BUG-645) qualifies — candidates are tried from most-recently-modified to
/// least, returning the first that also passes this check.
///
/// Fix(BUG-645): require `count_entries() > 0` before a candidate qualifies — not
///   just non-agent and newest-by-mtime.
///
/// Root cause: identical in shape to BUG-632/BUG-644
///   (`claude_storage_core::continuation::most_recent_session_in_dir`) — this
///   function picked the newest non-agent session by mtime alone, with no content
///   check. A zero-turn `.jsonl` file (e.g. left behind by a `-p` run) newer than
///   the real conversation was silently selected and tailed as "the" session by
///   `.session.tail`'s zero-arg fallback.
///
/// Pitfall: reuses `Session::count_entries()` (`claude_storage_core::session`)
///   rather than reimplementing the line-scan done by `continuation::
///   has_model_turn` — this call site already holds a constructed `Session`, so
///   there is no early-exiting-sibling performance argument the way there was for
///   `continuation.rs`'s own raw-path, O(every-`clr`-invocation) call site.
///
/// A candidate that can't be read is passed over with a warning
/// ([`warn_skipped_session`], BUG-666); one with no entries, in silence.
///
/// # Errors
///
/// Returns `ErrorData` when no non-agent session with at least one entry exists.
pub( super ) fn most_recent_session_mut(
  sessions : &mut [ claude_storage_core::Session ],
) -> core::result::Result< &mut claude_storage_core::Session, ErrorData >
{
  let mut candidates : Vec< ( usize, std::time::SystemTime ) > = sessions.iter()
    .enumerate()
    .filter( | ( _, s ) | !s.is_agent_session() )
    .filter_map( | ( i, s ) | match std::fs::metadata( s.storage_path() ).and_then( | m | m.modified() )
    {
      Ok( modified ) => Some( ( i, modified ) ),
      Err( e ) =>
      {
        warn_skipped_session( s, &e );
        None
      }
    })
    .collect();

  candidates.sort_by_key( | &( _, t ) | core::cmp::Reverse( t ) );

  let idx = candidates
    .into_iter()
    .find( | &( i, _ ) | match sessions[ i ].count_entries()
    {
      Ok( entries ) => entries > 0,
      Err( e ) =>
      {
        warn_skipped_session( &sessions[ i ], &e );
        false
      }
    })
    .map( | ( i, _ ) | i )
    .ok_or_else( || ErrorData::new( ErrorCode::InternalError, "No session found in project".to_string() ) )?;

  Ok( &mut sessions[ idx ] )
}
