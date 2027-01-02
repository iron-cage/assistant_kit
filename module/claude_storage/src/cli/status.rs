//! `.storage.show` command — storage statistics overview.
// BUG-658 — a blank `path::` is rejected, not taken for a storage root
// BUG-660 — a missing default storage root exits 2, as a missing `path::` does
// BUG-662 — how a missing storage path gets its exit code 2
// BUG-665 — a storage read error exits 2, given by `storage_error` from its cause

use unilang::{ VerifiedCommand, ExecutionContext, OutputData, ErrorData, ErrorCode };
use claude_storage_core::Storage;
use super::storage::{ create_storage, resolve_path_parameter, storage_error, storage_path_param };
use super::exit_code::exit_2_error;

/// Show storage status and statistics
///
/// Displays comprehensive information about Claude Code storage including
/// project counts, session counts, token usage, and storage location.
///
/// # Errors
///
/// Returns error if path resolution fails, storage creation fails, the
/// storage root does not exist, or statistics retrieval fails.
// Sequential handler — path resolution, existence gate, statistics aggregation, then report
// assembly; each stage consumes the previous stage's locals.
#[ allow( clippy::too_many_lines ) ]
// CLI routine handler builds two distinct output formats (fast default vs. full
// show_tokens breakdown) alongside path resolution and error handling — extraction
// would obscure the command's logic without reducing complexity.
#[ inline ]
pub fn status_routine( cmd : VerifiedCommand, _ctx : ExecutionContext )
  -> core::result::Result< OutputData, ErrorData >
{
  let show_tokens = cmd.get_boolean( "show_tokens" ).unwrap_or( false );
  let custom_path = storage_path_param( &cmd, "path" )?;

  // Fix(issue-014): Resolve path parameter before using
  //
  // Root cause: status_routine passed path directly to Storage::with_root() without
  // resolving special markers (".", "..", "~"), unlike list_routine which uses
  // resolve_path_parameter().
  //
  // Pitfall: Inconsistent parameter handling across commands leads to confusing UX
  // where the same parameter format works in one command but not another.
  let resolved_path = custom_path
    .map( | path | resolve_path_parameter( path )
      .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Failed to resolve path '{path}': {e}" ) ) )
    )
    .transpose()?;

  // Create storage instance
  let storage = if let Some( path ) = resolved_path
  {
    Storage::with_root( &path )
  }
  else
  {
    create_storage()?
  };

  // Exit code 2 when the storage root does not exist (not found = usage error, not command error).
  // Fix(BUG-660)
  // Root cause: only a `path::` root was checked; a missing default root read as
  // an empty storage and exited 0, where the Algorithm's step 1 and INT-7 give 2.
  // Pitfall: the default root and `path::` are two ways to name one root; a
  // check on the parameter alone misses the root every bare call reads.
  if !storage.root().exists()
  {
    return Err( exit_2_error( format!( "Storage root does not exist: {}", storage.root().display() ) ) );
  }

  // Fix(issue-015): Use fast stats (filesystem-only) by default; full
  // JSONL-parsing stats only when show_tokens::1 is explicitly requested.
  //
  // Root cause: global_stats() parsed all session JSONL files to count entries and
  // tokens. With 1903 projects / 2449 sessions / 7 GB of JSONL this took >2 minutes,
  // making .status completely unusable at the default invocation.
  //
  // Pitfall: Never call global_stats() for a command that only needs project/session
  // counts — the entry/token parsing is O(total JSONL bytes), not O(project count).

  let output = if show_tokens
  {
    // Full path: parses all JSONL files for entry counts and token usage.
    // Slow for large storage (minutes for thousands of sessions) but gives complete stats.
    let stats = storage.global_stats()
      .map_err( | e | storage_error( format!( "Failed to get statistics: {e}" ), &e ) )?;

    // Detailed: include entry breakdown and token usage (show_tokens::1)
    format!
    (
      "Storage: {}\n\
      Projects: {} (UUID: {}, Path: {})\n\
      Sessions: {} (Main: {}, Agent: {})\n\
      Entries: {} (User: {}, Assistant: {})\n\
      Tokens:\n\
      - Input: {}\n\
      - Output: {}\n\
      - Cache Read: {}\n\
      - Cache Creation: {}",
      storage.root().display(),
      stats.total_projects,
      stats.uuid_projects,
      stats.path_projects,
      stats.total_sessions,
      stats.main_sessions,
      stats.agent_sessions,
      stats.total_entries,
      stats.total_user_entries,
      stats.total_assistant_entries,
      stats.total_input_tokens,
      stats.total_output_tokens,
      stats.total_cache_read_tokens,
      stats.total_cache_creation_tokens
    )
  }
  else
  {
    // Fast path: filesystem listing only — no JSONL parsing, completes in < 1 second
    let stats = storage.global_stats_fast()
      .map_err( | e | storage_error( format!( "Failed to get statistics: {e}" ), &e ) )?;

    // Standard: storage + project + session overview (no entry count — fast path)
    format!
    (
      "Storage: {}\nProjects: {} (UUID: {}, Path: {})\nSessions: {} (Main: {}, Agent: {})",
      storage.root().display(),
      stats.total_projects,
      stats.uuid_projects,
      stats.path_projects,
      stats.total_sessions,
      stats.main_sessions,
      stats.agent_sessions,
    )
  };

  Ok( OutputData::new( output, "text" ) )
}
