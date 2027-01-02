//! `.profiles` command handler — list named profiles across both YAML tiers.
//!
//! Read-only discovery surface over `claude_runner_core::profile` — the same
//! tiered `.clr.yaml` (project, ancestor walk-up) / `config.yaml` (user)
//! storage `clr`'s `--profile`/`CLR_PROFILE` selector and `default_profile.*`
//! pointer resolve against. Mutations live in `profile_ops.rs`
//! (`.profile.save`/`.profile.delete`/`.profile.use`).

use unilang::data::{ ErrorCode, ErrorData, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang::semantic::VerifiedCommand;
use unilang::types::Value;
use claude_runner_core::{ ProfileScope, profile_names, profile_names_in_scope, read_profile_field, read_default_profile_name };
use crate::output::{ OutputFormat, OutputOptions, json_escape };
use super::cmd_args::io_err_to_error_data;

/// One row in the `.profiles` listing.
struct ProfileRow
{
  name    : String,
  scopes  : Vec< &'static str >,
  model   : Option< String >,
  effort  : Option< String >,
  provider: Option< String >,
  defaults: Vec< &'static str >,
}

// ── Handler ───────────────────────────────────────────────────────────────────

/// `.profiles` — list named profiles, optionally filtered by `name::` substring
/// or restricted to one tier via `scope::project|user` (default `all`).
///
/// Each row shows the profile's name, which scope(s) define it, its resolved
/// (tiered) `model`/`effort`/`provider` fields, and which `default_profile.*`
/// mode(s) — `print`, `interactive` — currently point at it, if any.
///
/// # Errors
///
/// Returns `ErrorData` with `ArgumentTypeMismatch` for an unknown `scope::`
/// value, or `InternalError` if a tier's YAML file exists but fails to parse.
#[ inline ]
pub fn profiles_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let opts = OutputOptions::from_cmd( &cmd )?;
  let scope_filter = match cmd.arguments.get( "scope" )
  {
    Some( Value::String( s ) ) => s.clone(),
    _                          => "all".to_string(),
  };
  if !matches!( scope_filter.as_str(), "all" | "project" | "user" )
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      format!( "scope:: must be one of: all, project, user; got {scope_filter:?}" ),
    ) );
  }
  let name_filter = match cmd.arguments.get( "name" )
  {
    Some( Value::String( s ) ) => Some( s.to_ascii_lowercase() ),
    _                          => None,
  };

  let names = collect_names( &scope_filter )?;
  let default_print       = read_default_profile_name( "print" ).map_err( | e | io_err_to_error_data( &e, "failed to read default_profile.print" ) )?;
  let default_interactive = read_default_profile_name( "interactive" ).map_err( | e | io_err_to_error_data( &e, "failed to read default_profile.interactive" ) )?;

  let mut rows = Vec::new();
  for name in names
  {
    if let Some( ref filt ) = name_filter
    {
      if !name.to_ascii_lowercase().contains( filt.as_str() ) { continue; }
    }
    let mut scopes = Vec::new();
    if profile_names_in_scope( ProfileScope::Project ).map_err( | e | io_err_to_error_data( &e, "failed to read project profiles" ) )?.contains( &name )
    { scopes.push( "project" ); }
    if profile_names_in_scope( ProfileScope::User ).map_err( | e | io_err_to_error_data( &e, "failed to read user profiles" ) )?.contains( &name )
    { scopes.push( "user" ); }

    let mut defaults = Vec::new();
    if default_print.as_deref() == Some( name.as_str() ) { defaults.push( "print" ); }
    if default_interactive.as_deref() == Some( name.as_str() ) { defaults.push( "interactive" ); }

    rows.push( ProfileRow
    {
      model    : read_profile_field( &name, "model" ).map_err( | e | io_err_to_error_data( &e, "failed to read profile" ) )?,
      effort   : read_profile_field( &name, "effort" ).map_err( | e | io_err_to_error_data( &e, "failed to read profile" ) )?,
      provider : read_profile_field( &name, "provider" ).map_err( | e | io_err_to_error_data( &e, "failed to read profile" ) )?,
      name,
      scopes,
      defaults,
    } );
  }

  Ok( OutputData::new( render( &rows, opts.format ), "text" ) )
}

/// Resolve the candidate name set per `scope::`: union (`all`) or one tier alone.
fn collect_names( scope_filter : &str ) -> Result< Vec< String >, ErrorData >
{
  match scope_filter
  {
    "project" => profile_names_in_scope( ProfileScope::Project ).map_err( | e | io_err_to_error_data( &e, "failed to read project profiles" ) ),
    "user"    => profile_names_in_scope( ProfileScope::User    ).map_err( | e | io_err_to_error_data( &e, "failed to read user profiles" ) ),
    _         => profile_names().map_err( | e | io_err_to_error_data( &e, "failed to read profiles" ) ),
  }
}

// ── Rendering ─────────────────────────────────────────────────────────────────

fn render( rows : &[ ProfileRow ], format : OutputFormat ) -> String
{
  match format
  {
    OutputFormat::Json => render_json( rows ),
    OutputFormat::Text | OutputFormat::Table => render_text( rows ),
  }
}

fn render_text( rows : &[ ProfileRow ] ) -> String
{
  if rows.is_empty() { return "(no profiles defined)\n".to_string(); }
  let mut out = String::new();
  for row in rows
  {
    let defaults = if row.defaults.is_empty() { String::new() } else { format!( "  [default: {}]", row.defaults.join( ", " ) ) };
    out.push_str( &format!(
      "{}  (scope: {})  model={} effort={} provider={}{defaults}\n",
      row.name,
      row.scopes.join( ", " ),
      row.model.as_deref().unwrap_or( "-" ),
      row.effort.as_deref().unwrap_or( "-" ),
      row.provider.as_deref().unwrap_or( "-" ),
    ) );
  }
  out
}

fn render_json( rows : &[ ProfileRow ] ) -> String
{
  let opt_json = | v : &Option< String > | v.as_deref().map_or( "null".to_string(), | s | format!( "\"{}\"", json_escape( s ) ) );
  let items : Vec< String > = rows.iter().map( | row |
  {
    let scopes   : Vec< String > = row.scopes.iter().map( | s | format!( "\"{s}\"" ) ).collect();
    let defaults : Vec< String > = row.defaults.iter().map( | s | format!( "\"{s}\"" ) ).collect();
    format!(
      "{{\"name\":\"{}\",\"scopes\":[{}],\"model\":{},\"effort\":{},\"provider\":{},\"defaults\":[{}]}}",
      json_escape( &row.name ),
      scopes.join( "," ),
      opt_json( &row.model ),
      opt_json( &row.effort ),
      opt_json( &row.provider ),
      defaults.join( "," ),
    )
  } ).collect();
  format!( "[{}]\n", items.join( "," ) )
}
