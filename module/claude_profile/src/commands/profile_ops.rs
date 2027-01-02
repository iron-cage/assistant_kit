//! `.profile.save` / `.profile.delete` / `.profile.use` command handlers —
//! create-or-update, delete, and default-pointer selection for named profiles.
//!
//! All three write through `claude_runner_core::profile`'s `ProfileScope`-keyed
//! functions onto the same tiered `.clr.yaml` (project) / `config.yaml` (user)
//! storage `clr`'s `--profile`/`CLR_PROFILE` selector reads. Listing lives in
//! `profiles.rs`.

use core::fmt::Write;
use unilang::data::{ ErrorCode, ErrorData, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang::semantic::VerifiedCommand;
use unilang::types::Value;
use claude_runner_core::{ ProfileScope, scope_target_path, profile_names, read_default_profile_name,
  write_profile_field, remove_profile_field, remove_profile, write_default_profile };
use super::cmd_args::{ require_nonempty_string_arg, io_err_to_error_data };

const MODES : &[ &str ] = &[ "print", "interactive" ];

// ── Shared scope parsing ──────────────────────────────────────────────────────

/// Parse `scope::` (default `"user"`); reject anything but `project`/`user`.
fn parse_scope( cmd : &VerifiedCommand ) -> Result< ( ProfileScope, &'static str ), ErrorData >
{
  let raw = match cmd.arguments.get( "scope" )
  {
    Some( Value::String( s ) ) => s.clone(),
    _                          => "user".to_string(),
  };
  match raw.as_str()
  {
    "project" => Ok( ( ProfileScope::Project, "project" ) ),
    "user"    => Ok( ( ProfileScope::User, "user" ) ),
    _ => Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      format!( "scope:: must be one of: project, user; got {raw:?}" ),
    ) ),
  }
}

/// Resolve the file path a `ProfileScope` targets, for display in confirmation lines.
fn require_scope_path( scope : ProfileScope, scope_str : &str ) -> Result< std::path::PathBuf, ErrorData >
{
  scope_target_path( scope ).ok_or_else( || ErrorData::new(
    ErrorCode::InternalError,
    format!( "cannot resolve {scope_str}-tier profile location: set HOME or CLR_CONFIG_DIR" ),
  ) )
}

/// Expand `mode::` (default `"both"`) into the concrete mode(s) to touch.
fn parse_modes( cmd : &VerifiedCommand ) -> Result< Vec< &'static str >, ErrorData >
{
  let raw = match cmd.arguments.get( "mode" )
  {
    Some( Value::String( s ) ) => s.clone(),
    _                          => "both".to_string(),
  };
  match raw.as_str()
  {
    "both"        => Ok( MODES.to_vec() ),
    "print"       => Ok( vec![ "print" ] ),
    "interactive" => Ok( vec![ "interactive" ] ),
    _ => Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      format!( "mode:: must be one of: print, interactive, both; got {raw:?}" ),
    ) ),
  }
}

// ── .profile.save ─────────────────────────────────────────────────────────────

struct SaveArgs
{
  name           : String,
  model          : Option< String >,
  effort         : Option< String >,
  provider       : Option< String >,
  reset_model    : bool,
  reset_effort   : bool,
  reset_provider : bool,
}

impl SaveArgs
{
  fn from_cmd( cmd : &VerifiedCommand ) -> Result< Self, ErrorData >
  {
    Ok( Self
    {
      name           : require_nonempty_string_arg( cmd, "name" )?,
      model          : str_arg( cmd, "model" ),
      effort         : str_arg( cmd, "effort" ),
      provider       : str_arg( cmd, "provider" ),
      reset_model    : int_one( cmd, "reset_model" ),
      reset_effort   : int_one( cmd, "reset_effort" ),
      reset_provider : int_one( cmd, "reset_provider" ),
    } )
  }
}

fn str_arg( cmd : &VerifiedCommand, name : &str ) -> Option< String >
{
  match cmd.arguments.get( name )
  {
    Some( Value::String( s ) ) => Some( s.clone() ),
    _                          => None,
  }
}

fn int_one( cmd : &VerifiedCommand, name : &str ) -> bool
{
  matches!( cmd.arguments.get( name ), Some( Value::Integer( 1 ) ) )
}

/// `.profile.save` — create or update a named profile's `model`/`effort`/`provider`
/// fields in `scope::project|user` (default `user`).
///
/// At least one of `model::`/`effort::`/`provider::`/`reset_model::1`/
/// `reset_effort::1`/`reset_provider::1` must be present — a bare `name::` with
/// no field action is rejected rather than silently doing nothing, since there
/// is no "create an empty profile" primitive underneath. Prints one confirmation
/// line per applied action.
///
/// # Errors
///
/// Returns `ErrorData` on: missing/empty `name::`; a field's set+reset pair both
/// present; unknown `scope::`; no user tier configured with `scope::user`; or a
/// YAML read/write failure.
#[ inline ]
pub fn profile_save_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let args = SaveArgs::from_cmd( &cmd )?;
  let ( scope, scope_str ) = parse_scope( &cmd )?;

  if args.model.is_some() && args.reset_model
  {
    return Err( ErrorData::new( ErrorCode::ArgumentTypeMismatch, "model:: and reset_model::1 are mutually exclusive".to_string() ) );
  }
  if args.effort.is_some() && args.reset_effort
  {
    return Err( ErrorData::new( ErrorCode::ArgumentTypeMismatch, "effort:: and reset_effort::1 are mutually exclusive".to_string() ) );
  }
  if args.provider.is_some() && args.reset_provider
  {
    return Err( ErrorData::new( ErrorCode::ArgumentTypeMismatch, "provider:: and reset_provider::1 are mutually exclusive".to_string() ) );
  }
  if args.model.is_none() && args.effort.is_none() && args.provider.is_none()
    && !args.reset_model && !args.reset_effort && !args.reset_provider
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentMissing,
      "profile.save: at least one of model::/effort::/provider::/reset_model::1/reset_effort::1/reset_provider::1 is required".to_string(),
    ) );
  }

  let path_str = require_scope_path( scope, scope_str )?.display().to_string();
  let mut out = String::new();
  apply_field( scope, &args.name, "model",    &args.model,    args.reset_model,    &path_str, scope_str, &mut out )?;
  apply_field( scope, &args.name, "effort",   &args.effort,   args.reset_effort,   &path_str, scope_str, &mut out )?;
  apply_field( scope, &args.name, "provider", &args.provider, args.reset_provider, &path_str, scope_str, &mut out )?;
  Ok( OutputData::new( out, "text" ) )
}

#[ allow( clippy::too_many_arguments ) ]
fn apply_field(
  scope      : ProfileScope,
  name       : &str,
  field      : &str,
  set_value  : &Option< String >,
  reset      : bool,
  path_str   : &str,
  scope_str  : &str,
  out        : &mut String,
) -> Result< (), ErrorData >
{
  if let Some( val ) = set_value
  {
    write_profile_field( scope, name, field, val ).map_err( | e | io_err_to_error_data( &e, "failed to write profile" ) )?;
    let _ = writeln!( out, "profile '{name}' {field}: {val}  →  {path_str} ({scope_str})" );
  }
  if reset
  {
    remove_profile_field( scope, name, field ).map_err( | e | io_err_to_error_data( &e, "failed to write profile" ) )?;
    let _ = writeln!( out, "profile '{name}' {field}: (reset)  →  {path_str} ({scope_str})" );
  }
  Ok( () )
}

// ── .profile.delete ───────────────────────────────────────────────────────────

/// `.profile.delete` — remove an entire named profile from `scope::project|user`
/// (default `user`). Idempotent: no error if the profile is absent from that
/// scope's file.
///
/// # Errors
///
/// Returns `ErrorData` on: missing/empty `name::`; unknown `scope::`; no user
/// tier configured with `scope::user`; or a YAML read/write failure.
#[ inline ]
pub fn profile_delete_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let name = require_nonempty_string_arg( &cmd, "name" )?;
  let ( scope, scope_str ) = parse_scope( &cmd )?;
  let path_str = require_scope_path( scope, scope_str )?.display().to_string();

  remove_profile( scope, &name ).map_err( | e | io_err_to_error_data( &e, "failed to write profile" ) )?;
  Ok( OutputData::new( format!( "profile '{name}' removed  →  {path_str} ({scope_str})\n" ), "text" ) )
}

// ── .profile.use ──────────────────────────────────────────────────────────────

/// `.profile.use` — get, set, or clear the `default_profile.<mode>` pointer.
///
/// **Get mode** (no `name::`, no `reset::1`): prints the current tiered
/// `default_profile.print` and `default_profile.interactive` pointers
/// (`(unset)` when absent).
///
/// **Set mode** (`name::VALUE`): validates the name exists in at least one
/// profile tier, then points `mode::` (default `both`) at it in `scope::`
/// (default `user`).
///
/// **Reset mode** (`reset::1`): clears the pointer(s) for `mode::` in `scope::`.
///
/// `name::` and `reset::1` together → exit 1 (mutually exclusive).
///
/// # Errors
///
/// Returns `ErrorData` on: `name::`+`reset::1` together; unknown `mode::`/`scope::`;
/// a `name::` that matches no profile in either tier; no user tier configured
/// with `scope::user`; or a YAML read/write failure.
#[ inline ]
pub fn profile_use_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let name  = str_arg( &cmd, "name" );
  let reset = int_one( &cmd, "reset" );

  if name.is_some() && reset
  {
    return Err( ErrorData::new( ErrorCode::ArgumentTypeMismatch, "name:: and reset::1 are mutually exclusive".to_string() ) );
  }

  let Some( name ) = name else
  {
    if reset { return profile_use_reset( &cmd ); }
    return profile_use_get();
  };
  if name.is_empty()
  {
    return Err( ErrorData::new( ErrorCode::ArgumentMissing, "name:: value cannot be empty".to_string() ) );
  }

  let known = profile_names().map_err( | e | io_err_to_error_data( &e, "failed to read profiles" ) )?;
  if !known.iter().any( | n | n == &name )
  {
    let available = if known.is_empty() { "(none defined)".to_string() } else { known.join( ", " ) };
    return Err( ErrorData::new(
      ErrorCode::InternalError,
      format!( "profile '{name}' not found — available: {available}" ),
    ) );
  }

  let modes = parse_modes( &cmd )?;
  let ( scope, scope_str ) = parse_scope( &cmd )?;
  let path_str = require_scope_path( scope, scope_str )?.display().to_string();

  let mut out = String::new();
  for mode in modes
  {
    write_default_profile( scope, mode, Some( &name ) ).map_err( | e | io_err_to_error_data( &e, "failed to write default_profile" ) )?;
    let _ = writeln!( out, "default_profile.{mode}: {name}  →  {path_str} ({scope_str})" );
  }
  Ok( OutputData::new( out, "text" ) )
}

fn profile_use_get() -> Result< OutputData, ErrorData >
{
  let mut out = String::new();
  for mode in MODES
  {
    let current = read_default_profile_name( mode ).map_err( | e | io_err_to_error_data( &e, "failed to read default_profile" ) )?;
    let _ = writeln!( out, "default_profile.{mode}: {}", current.as_deref().unwrap_or( "(unset)" ) );
  }
  Ok( OutputData::new( out, "text" ) )
}

fn profile_use_reset( cmd : &VerifiedCommand ) -> Result< OutputData, ErrorData >
{
  let modes = parse_modes( cmd )?;
  let ( scope, scope_str ) = parse_scope( cmd )?;
  let path_str = require_scope_path( scope, scope_str )?.display().to_string();

  let mut out = String::new();
  for mode in modes
  {
    write_default_profile( scope, mode, None ).map_err( | e | io_err_to_error_data( &e, "failed to write default_profile" ) )?;
    let _ = writeln!( out, "default_profile.{mode}: (reset)  →  {path_str} ({scope_str})" );
  }
  Ok( OutputData::new( out, "text" ) )
}
