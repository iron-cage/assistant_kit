//! Named profiles (`model`/`effort`/`provider`) and the per-mode
//! `default_profile` pointer, backed by `claude_core::yaml_io` over the YAML
//! paths resolved in [`crate::config_path`].
//!
//! # Read vs write path asymmetry
//!
//! Reads resolve the project tier by walking up from the current directory
//! ([`crate::config_path::project_yaml_path`]) — a profile defined by an
//! ancestor directory's `.clr.yaml` is visible from any descendant. Writes
//! (`scope::project`) always target the current directory's own `.clr.yaml`
//! exactly, via [`scope_target_path`] — never an ancestor-discovered file —
//! so `.profile.save`/`.profile.delete scope::project` can never silently
//! edit a file outside the directory the caller is standing in.
//!
//! `provider` is stored and returned like any other field here, but nothing
//! in this module feeds it into `clr`'s own launch resolution — see the
//! Provider Gate note in `claude_runner/docs/cli/config_param.md` for why
//! (BUG-548): `clr` must key model-routing suppression on the live seat
//! pin, never on a standing config value.

use std::io;
use std::path::PathBuf;

use crate::config_path::{ project_yaml_path, user_yaml_path };

/// Which tier an explicit profile operation (`clp .profile.save`/`.delete`/
/// `.use`) targets. Unlike profile *reads* (which walk up to find an
/// ancestor's `.clr.yaml`), a *write* under `Project` always targets the
/// current directory's own file — see the module doc's read/write asymmetry
/// note.
#[ derive( Debug, Clone, Copy, PartialEq, Eq ) ]
pub enum ProfileScope
{
  /// The current directory's own `.clr.yaml` (created if absent). Never an
  /// ancestor directory's file, even if one would be found on a read.
  Project,
  /// The user-tier `config.yaml` located by [`user_yaml_path`].
  User,
}

/// Resolve the file an explicit-scope write/delete operation targets.
/// `None` only for `ProfileScope::User` when neither `CLR_CONFIG_DIR` nor
/// `HOME` is set (no user tier to write to) — `ProfileScope::Project`
/// resolves to `None` only if the current directory cannot be read at all.
#[ must_use ]
pub fn scope_target_path( scope : ProfileScope ) -> Option< PathBuf >
{
  match scope
  {
    ProfileScope::Project => std::env::current_dir().ok().map( | d | d.join( ".clr.yaml" ) ),
    ProfileScope::User    => user_yaml_path(),
  }
}

fn no_user_tier_error() -> io::Error
{
  io::Error::new(
    io::ErrorKind::NotFound,
    "no user-tier profile location: set HOME or CLR_CONFIG_DIR",
  )
}

/// Get one field (`"model"`, `"effort"`, or `"provider"`) from a named
/// profile, checking the ancestor-discovered project `.clr.yaml` first, then
/// the user `config.yaml`. `Ok(None)` when neither tier defines the field —
/// including when no user tier is configured and no project file exists.
///
/// # Errors
///
/// Returns `Err` if a tier's file exists but fails to parse as YAML.
pub fn read_profile_field( name : &str, field : &str ) -> Result< Option< String >, io::Error >
{
  let project = project_yaml_path();
  match user_yaml_path()
  {
    Some( user ) => claude_core::yaml_io::get_profile_field( project.as_deref(), &user, name, field ),
    None => match project
    {
      Some( p ) => claude_core::yaml_io::get_profile_field( None, &p, name, field ),
      None      => Ok( None ),
    },
  }
}

/// Get the `default_profile.<mode>` pointer (`mode` = `"print"` or
/// `"interactive"`), tiered the same way as [`read_profile_field`].
///
/// # Errors
///
/// Returns `Err` if a tier's file exists but fails to parse as YAML.
pub fn read_default_profile_name( mode : &str ) -> Result< Option< String >, io::Error >
{
  let project = project_yaml_path();
  match user_yaml_path()
  {
    Some( user ) => claude_core::yaml_io::get_default_profile( project.as_deref(), &user, mode ),
    None => match project
    {
      Some( p ) => claude_core::yaml_io::get_default_profile( None, &p, mode ),
      None      => Ok( None ),
    },
  }
}

/// List every named profile across both tiers (union, deduped, sorted) —
/// used to report available names when a requested profile is not found.
///
/// # Errors
///
/// Returns `Err` if a tier's file exists but fails to parse as YAML.
pub fn profile_names() -> Result< Vec< String >, io::Error >
{
  let project = project_yaml_path();
  match user_yaml_path()
  {
    Some( user ) => claude_core::yaml_io::profile_names( project.as_deref(), &user ),
    None => match project
    {
      Some( p ) => claude_core::yaml_io::profile_names( None, &p ),
      None      => Ok( Vec::new() ),
    },
  }
}

/// List the named profiles defined in exactly one scope's own file (no
/// tiering) — used by `clp .profiles scope::project|user` to report which
/// tier each profile actually lives in. `Ok(empty)` when that scope resolves
/// to no path or the file does not exist.
///
/// # Errors
///
/// Returns `Err` if the scope's file exists but fails to parse as YAML.
pub fn profile_names_in_scope( scope : ProfileScope ) -> Result< Vec< String >, io::Error >
{
  match scope
  {
    ProfileScope::Project => match project_yaml_path()
    {
      Some( p ) => claude_core::yaml_io::profile_names( None, &p ),
      None      => Ok( Vec::new() ),
    },
    ProfileScope::User => match user_yaml_path()
    {
      Some( p ) => claude_core::yaml_io::profile_names( None, &p ),
      None      => Ok( Vec::new() ),
    },
  }
}

/// Set one field in a named profile in the given scope's file, creating the
/// file/profile if absent.
///
/// # Errors
///
/// Returns `Err` if `scope` is `User` and no user tier is configured, if the
/// target file exists but fails to parse as YAML, or if the write fails.
pub fn write_profile_field( scope : ProfileScope, name : &str, field : &str, value : &str ) -> Result< (), io::Error >
{
  let path = scope_target_path( scope ).ok_or_else( no_user_tier_error )?;
  claude_core::yaml_io::set_profile_field( &path, name, field, value )
}

/// Remove one field from a named profile in the given scope's file. No-op if
/// the field, profile, or file is absent.
///
/// # Errors
///
/// Returns `Err` if `scope` is `User` and no user tier is configured, if the
/// target file exists but fails to parse as YAML, or if the write fails.
pub fn remove_profile_field( scope : ProfileScope, name : &str, field : &str ) -> Result< (), io::Error >
{
  let path = scope_target_path( scope ).ok_or_else( no_user_tier_error )?;
  claude_core::yaml_io::remove_profile_field( &path, name, field )
}

/// Remove an entire named profile from the given scope's file. No-op if the
/// profile or file is absent.
///
/// # Errors
///
/// Returns `Err` if `scope` is `User` and no user tier is configured, if the
/// target file exists but fails to parse as YAML, or if the write fails.
pub fn remove_profile( scope : ProfileScope, name : &str ) -> Result< (), io::Error >
{
  let path = scope_target_path( scope ).ok_or_else( no_user_tier_error )?;
  claude_core::yaml_io::remove_profile( &path, name )
}

/// Set or clear the `default_profile.<mode>` pointer in the given scope's
/// file. `name = None` clears the pointer for that mode.
///
/// # Errors
///
/// Returns `Err` if `scope` is `User` and no user tier is configured, if the
/// target file exists but fails to parse as YAML, or if the write fails.
pub fn write_default_profile( scope : ProfileScope, mode : &str, name : Option< &str > ) -> Result< (), io::Error >
{
  let path = scope_target_path( scope ).ok_or_else( no_user_tier_error )?;
  claude_core::yaml_io::set_default_profile( &path, mode, name )
}
