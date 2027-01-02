//! User-tier `config.toml` location — the single resolver every clr config
//! reader and writer shares (`clr run`/`ask`/`topic`'s config tier, `clr isolated`'s
//! default-model lookup, clp's `.model scope::subprocess`, `.provider.select`, and
//! `.usage` Gate 10).
//!
//! Resolution, first match wins:
//! 1. `$CLR_CONFIG_DIR/config.toml` when `CLR_CONFIG_DIR` is set and non-empty;
//! 2. `$HOME/.clr/config.toml` when `HOME` is set and non-empty;
//! 3. no user tier at all (`None`).
//!
//! Step 3 is deliberately not a cwd-relative `.clr/config.toml`: with neither
//! variable set there is no user to scope the file to, and a relative path would
//! read (or, for clp's writers, create) a `.clr/` directory wherever the process
//! happened to start.
//!
//! Also resolves the YAML profile-store paths used by the profile mechanism
//! (`crate::profile`): [`user_yaml_path`] mirrors [`user_config_path`] exactly
//! (same tiers, `config.yaml` instead of `config.toml`); [`project_yaml_path`]
//! is the one path in this module that is NOT cwd-only — it walks up from the
//! current directory looking for `.clr.yaml`, stopping at (and including) the
//! first ancestor containing `.git`, or at `$HOME` if reached first. This is a
//! deliberate, narrow exception for the profile mechanism alone: the existing
//! `.clr.toml` project tier stays cwd-only, unchanged.

use std::ffi::OsStr;
use std::path::{ Path, PathBuf };

/// Pure form of [`user_config_path`]: resolves from explicit variable values
/// instead of reading the process environment, so callers and tests can pin
/// every combination without mutating global state.
///
/// An empty value counts as unset for both variables.
#[ must_use ]
#[ inline ]
pub fn user_config_path_from( clr_config_dir : Option< &OsStr >, home : Option< &OsStr > ) -> Option< PathBuf >
{
  if let Some( dir ) = clr_config_dir.filter( | v | !v.is_empty() )
  {
    return Some( PathBuf::from( dir ).join( "config.toml" ) );
  }
  home
    .filter( | v | !v.is_empty() )
    .map( | h | PathBuf::from( h ).join( ".clr" ).join( "config.toml" ) )
}

/// Resolve the user-tier `config.toml` path from the process environment
/// (`CLR_CONFIG_DIR`, then `HOME`). `None` means there is no user tier — readers
/// treat it as "nothing set", writers must refuse rather than guess a location.
#[ must_use ]
#[ inline ]
pub fn user_config_path() -> Option< PathBuf >
{
  user_config_path_from
  (
    std::env::var_os( "CLR_CONFIG_DIR" ).as_deref(),
    std::env::var_os( "HOME" ).as_deref(),
  )
}

/// Pure form of [`user_yaml_path`]: same resolution as [`user_config_path_from`]
/// (`CLR_CONFIG_DIR` then `HOME`), just naming `config.yaml` instead of
/// `config.toml` — the YAML profile store lives alongside the existing TOML
/// tier, not at a separate (e.g. XDG-based) location.
#[ must_use ]
#[ inline ]
pub fn user_yaml_path_from( clr_config_dir : Option< &OsStr >, home : Option< &OsStr > ) -> Option< PathBuf >
{
  if let Some( dir ) = clr_config_dir.filter( | v | !v.is_empty() )
  {
    return Some( PathBuf::from( dir ).join( "config.yaml" ) );
  }
  home
    .filter( | v | !v.is_empty() )
    .map( | h | PathBuf::from( h ).join( ".clr" ).join( "config.yaml" ) )
}

/// Resolve the user-tier `config.yaml` path from the process environment.
/// `None` means there is no user tier — mirrors [`user_config_path`]'s contract.
#[ must_use ]
#[ inline ]
pub fn user_yaml_path() -> Option< PathBuf >
{
  user_yaml_path_from
  (
    std::env::var_os( "CLR_CONFIG_DIR" ).as_deref(),
    std::env::var_os( "HOME" ).as_deref(),
  )
}

/// Pure form of [`project_yaml_path`]: walks up from `start_dir` looking for
/// `.clr.yaml`, stopping at (and including) the first ancestor containing a
/// `.git` entry, or at `home` if reached first — whichever comes first. A
/// `.clr.yaml` found at the boundary directory itself still counts (the
/// boundary check only decides whether to continue walking *past* it).
/// Returns `None` if no `.clr.yaml` file is found before the walk stops.
#[ must_use ]
pub fn project_yaml_path_from( start_dir : &Path, home : Option< &Path > ) -> Option< PathBuf >
{
  for dir in start_dir.ancestors()
  {
    let candidate = dir.join( ".clr.yaml" );
    if candidate.is_file()
    {
      return Some( candidate );
    }
    if dir.join( ".git" ).exists() || home.is_some_and( | h | h == dir )
    {
      return None;
    }
  }
  None
}

/// Resolve the project-tier `.clr.yaml` path by walking up from the current
/// directory (see [`project_yaml_path_from`]). `None` when the current
/// directory cannot be read or no `.clr.yaml` is found before the walk stops.
#[ must_use ]
pub fn project_yaml_path() -> Option< PathBuf >
{
  let cwd  = std::env::current_dir().ok()?;
  let home = std::env::var_os( "HOME" ).map( PathBuf::from );
  project_yaml_path_from( &cwd, home.as_deref() )
}
