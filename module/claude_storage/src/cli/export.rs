//! `.session.export` command — export a session to a file.
// BUG-653 — without `project::`, a failed export is reported as itself
// BUG-657 — a blank `session_id::` is rejected, not exported
// BUG-658 — `project::`, `path::` and `output::` are read through the shared blank checks
// BUG-660 — a failed export's exit code, documented as 2
// BUG-665 — a storage read error exits 2, given by `storage_error` from its cause

use unilang::{ VerifiedCommand, ExecutionContext, OutputData, ErrorData, ErrorCode };
use super::storage::
{
  create_storage, load_project_for_param, find_session_mut, project_holding_session, session_id_param,
  project_id_param, storage_error, storage_path_param,
};
use super::scope::{ validate_scope, resolve_scoped_projects };
use super::exit_code::exit_2_error;

/// Export session to file
///
/// Exports a session to the specified format (markdown, JSON, or text).
///
/// # Errors
///
/// Returns error if `session_id` or output are missing, format is invalid,
/// storage creation fails, project or session loading fails, or export fails.
#[ inline ]
pub fn export_routine( cmd : VerifiedCommand, _ctx : ExecutionContext )
  -> core::result::Result< OutputData, ErrorData >
{
  let session_id = session_id_param( &cmd, "session_id" )?
    .ok_or_else( || ErrorData::new( ErrorCode::InternalError, "session_id is required".to_string() ) )?;

  let output_path_str = storage_path_param( &cmd, "output" )?
    .ok_or_else( || ErrorData::new( ErrorCode::InternalError, "output is required".to_string() ) )?;

  let format_str = cmd.get_string( "format" ).unwrap_or( "markdown" );
  let project_id = project_id_param( &cmd )?;
  let path = storage_path_param( &cmd, "path" )?;

  // Parse export format
  let format = claude_storage_core::ExportFormat::from_str( format_str )
    .map_err( | e | ErrorData::new( ErrorCode::InternalError, format!( "Invalid format: {e}" ) ) )?;

  // Create storage instance
  let storage = create_storage()?;
  let output_path = std::path::Path::new( output_path_str );

  // Fix(issue-012): Support path projects in .export command
  //
  // Root cause: Hardcoded ProjectId::uuid() prevented path projects from working.
  // Commands .count/.search/.export shared this bug which was fixed for .show (Finding #008)
  // but not propagated.
  //
  // Pitfall: When fixing a bug in one command, grep for identical patterns in other commands.
  // Bugs often exist in multiple locations sharing the same flawed assumption.
  if let Some( proj_id ) = project_id
  {
    // scope::/path:: only apply to the "project:: absent" branch below — an
    // explicit project:: is already fully scoped.
    let project = load_project_for_param( &storage, proj_id )?;
    export_from_project( &project, session_id, format, output_path )
  }
  else
  {
    let scope = validate_scope( cmd.get_string( "scope" ), "local" )?;
    let scoped_projects = resolve_scoped_projects( &storage, &scope, path )?;

    // Fix(BUG-653): find the project first, then export once, so a failed write
    //   is reported as itself, not as a missing session.
    // Root cause: the loop ran `export_from_project` per project inside
    //   `if let Ok( … )`, dropping every `Err`, then reported "not found".
    // Pitfall: see `storage::project_holding_session`.
    let project = project_holding_session( &scoped_projects, session_id )?
      .ok_or_else( || ErrorData::new
      (
        ErrorCode::InternalError,
        format!( "Session '{session_id}' not found in scope-resolved projects" ),
      ))?;

    export_from_project( project, session_id, format, output_path )
  }
}

/// Helper: find `session_id` in `project`, export it to `output_path`, and
/// build the confirmation message.
///
/// # Errors
///
/// Returns error if the session cannot be found in `project`, sessions
/// cannot be listed, or the export write itself fails.
fn export_from_project(
  project     : &claude_storage_core::Project,
  session_id  : &str,
  format      : claude_storage_core::ExportFormat,
  output_path : &std::path::Path,
) -> core::result::Result< OutputData, ErrorData >
{
  let mut sessions = project.all_sessions()
    .map_err( | e | storage_error( format!( "Failed to list sessions: {e}" ), &e ) )?;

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

  // Fix(BUG-660)
  // Root cause: a failed write was an ordinary error, which the one-shot path
  // exits 1 for; the Exit line and spec EC-6 give 2 for a write error.
  // Pitfall: an error value carries no exit code. A failure the docs give 2
  // for must be built with `exit_2_error`, or it exits 1 whatever they say.
  claude_storage_core::export_session_to_file( session, format, output_path )
    .map_err( | e | exit_2_error( format!( "Export failed: {e}" ) ) )?;

  let output = format!( "Exported session '{session_id}' to {} (format: {format:?})", output_path.display() );
  Ok( OutputData::new( output, "text" ) )
}
