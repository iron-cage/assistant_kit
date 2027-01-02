//! Tiered (project + user) read/write of YAML profile data: named profiles
//! (`model`/`effort`/`provider` fields) plus the `default_profile` pointer
//! mapping (`print`/`interactive` mode -> profile name).
//!
//! # Design
//!
//! Unlike `toml_io`, a malformed file is a hard `Err` here, never silently
//! treated as absent. `toml_io`'s silent-absent policy on a malformed file
//! exists because a second, hand-rolled parser once disagreed with `clr
//! run`'s real TOML parser (BUG-593) — masking that disagreement was the
//! safer failure. Here every reader (`clr` and `clp` alike) parses with the
//! same `serde_yaml` crate, so there is no second-parser disagreement to
//! mask, and a loud, actionable error better serves both callers than a
//! silently-empty profile.
//!
//! Every read/write round-trips through a `serde_yaml::Mapping` so sibling
//! profiles and unrelated top-level keys survive untouched — the same
//! guarantee `toml_io::set_user_tier`/`remove_user_tier` make for TOML.

use std::io;
use std::path::Path;

use crate::file_io::atomic_write;

const DEFAULT_PROFILE_KEY : &str = "default_profile";

fn key( s : &str ) -> serde_yaml::Value
{
  serde_yaml::Value::String( s.to_string() )
}

fn malformed( path : &Path, detail : impl std::fmt::Display ) -> io::Error
{
  io::Error::new( io::ErrorKind::InvalidData, format!( "malformed YAML in {}: {detail}", path.display() ) )
}

/// Read and parse an existing file as a YAML mapping. `Ok(None)` for a
/// missing file; `Err` for any other read failure or malformed YAML — see
/// the module doc for why this differs from `toml_io`'s silent-absent
/// policy on a malformed file. An empty or all-whitespace file parses as an
/// empty mapping rather than an error (a freshly-touched file is valid,
/// not malformed).
fn read_mapping( path : &Path ) -> Result< Option< serde_yaml::Mapping >, io::Error >
{
  match std::fs::read_to_string( path )
  {
    Ok( src ) if src.trim().is_empty() => Ok( Some( serde_yaml::Mapping::new() ) ),
    Ok( src ) => match serde_yaml::from_str::< serde_yaml::Value >( &src ).map_err( | e | malformed( path, e ) )?
    {
      serde_yaml::Value::Mapping( m ) => Ok( Some( m ) ),
      serde_yaml::Value::Null         => Ok( Some( serde_yaml::Mapping::new() ) ),
      _ => Err( malformed( path, "document top level is not a mapping" ) ),
    },
    Err( e ) if e.kind() == io::ErrorKind::NotFound => Ok( None ),
    Err( e ) => Err( e ),
  }
}

fn read_mapping_or_empty( path : &Path ) -> Result< serde_yaml::Mapping, io::Error >
{
  Ok( read_mapping( path )?.unwrap_or_default() )
}

fn write_mapping( path : &Path, mapping : &serde_yaml::Mapping ) -> Result< (), io::Error >
{
  let text = serde_yaml::to_string( mapping )
    .map_err( | e | io::Error::new( io::ErrorKind::InvalidData, format!( "cannot serialize YAML for {}: {e}", path.display() ) ) )?;
  atomic_write( path, &text )
}

fn section_get< 'a >( doc : &'a serde_yaml::Mapping, name : &str ) -> Option< &'a serde_yaml::Mapping >
{
  match doc.get( &key( name ) )
  {
    Some( serde_yaml::Value::Mapping( m ) ) => Some( m ),
    _ => None,
  }
}

/// Get one field (e.g. `"model"`, `"effort"`, `"provider"`) from a named
/// profile section, checking `project_path` first (if given) then
/// `user_path`. `None` when the key/profile/file is absent, or the field's
/// value is present but not a plain string.
///
/// # Errors
///
/// Returns `Err` if either tier's file exists but fails to parse as YAML.
#[ inline ]
pub fn get_profile_field(
  project_path : Option< &Path >,
  user_path    : &Path,
  profile      : &str,
  field        : &str,
) -> Result< Option< String >, io::Error >
{
  if let Some( path ) = project_path
  {
    if let Some( value ) = read_profile_field_from( path, profile, field )?
    {
      return Ok( Some( value ) );
    }
  }
  read_profile_field_from( user_path, profile, field )
}

fn read_profile_field_from( path : &Path, profile : &str, field : &str ) -> Result< Option< String >, io::Error >
{
  let Some( doc ) = read_mapping( path )? else { return Ok( None ); };
  let Some( section ) = section_get( &doc, profile ) else { return Ok( None ); };
  Ok( section.get( &key( field ) ).and_then( serde_yaml::Value::as_str ).map( str::to_string ) )
}

/// List every named profile across both tiers (union, deduped, sorted),
/// excluding the reserved `default_profile` key.
///
/// # Errors
///
/// Returns `Err` if either tier's file exists but fails to parse as YAML.
#[ inline ]
pub fn profile_names( project_path : Option< &Path >, user_path : &Path ) -> Result< Vec< String >, io::Error >
{
  let mut names = std::collections::BTreeSet::new();
  if let Some( path ) = project_path
  {
    collect_profile_names( path, &mut names )?;
  }
  collect_profile_names( user_path, &mut names )?;
  Ok( names.into_iter().collect() )
}

fn collect_profile_names( path : &Path, out : &mut std::collections::BTreeSet< String > ) -> Result< (), io::Error >
{
  let Some( doc ) = read_mapping( path )? else { return Ok( () ); };
  for ( k, v ) in &doc
  {
    if let ( Some( name ), serde_yaml::Value::Mapping( _ ) ) = ( k.as_str(), v )
    {
      if name != DEFAULT_PROFILE_KEY
      {
        out.insert( name.to_string() );
      }
    }
  }
  Ok( () )
}

/// Set one field in a named profile section of `path`, creating the file
/// and/or the profile section if absent. Every other top-level key, every
/// other profile, and every other field within this profile are preserved
/// unchanged. Uses atomic write (tmp file + rename).
///
/// # Errors
///
/// Returns `Err` if the file exists but fails to parse as YAML, or if the
/// write fails.
#[ inline ]
pub fn set_profile_field( path : &Path, profile : &str, field : &str, value : &str ) -> Result< (), io::Error >
{
  let mut doc = read_mapping_or_empty( path )?;
  let mut section = section_get( &doc, profile ).cloned().unwrap_or_default();
  section.insert( key( field ), serde_yaml::Value::String( value.to_string() ) );
  doc.insert( key( profile ), serde_yaml::Value::Mapping( section ) );
  write_mapping( path, &doc )
}

/// Remove one field from a named profile section. No-op (no write, no file
/// created) if the field, profile, or file itself is absent.
///
/// # Errors
///
/// Returns `Err` if the file exists but fails to parse as YAML, or if the
/// write fails.
#[ inline ]
pub fn remove_profile_field( path : &Path, profile : &str, field : &str ) -> Result< (), io::Error >
{
  let mut doc = read_mapping_or_empty( path )?;
  let Some( mut section ) = section_get( &doc, profile ).cloned() else { return Ok( () ); };
  if section.remove( &key( field ) ).is_none()
  {
    return Ok( () );
  }
  doc.insert( key( profile ), serde_yaml::Value::Mapping( section ) );
  write_mapping( path, &doc )
}

/// Remove an entire named profile section. No-op (no write, no file
/// created) if the profile or file itself is absent.
///
/// # Errors
///
/// Returns `Err` if the file exists but fails to parse as YAML, or if the
/// write fails.
#[ inline ]
pub fn remove_profile( path : &Path, profile : &str ) -> Result< (), io::Error >
{
  let mut doc = read_mapping_or_empty( path )?;
  if doc.remove( &key( profile ) ).is_none()
  {
    return Ok( () );
  }
  write_mapping( path, &doc )
}

/// Get the `default_profile.<mode>` pointer (e.g. `mode = "print"` or
/// `"interactive"`), checking `project_path` first then `user_path`.
///
/// # Errors
///
/// Returns `Err` if either tier's file exists but fails to parse as YAML.
#[ inline ]
pub fn get_default_profile(
  project_path : Option< &Path >,
  user_path    : &Path,
  mode         : &str,
) -> Result< Option< String >, io::Error >
{
  if let Some( path ) = project_path
  {
    if let Some( value ) = read_default_profile_from( path, mode )?
    {
      return Ok( Some( value ) );
    }
  }
  read_default_profile_from( user_path, mode )
}

fn read_default_profile_from( path : &Path, mode : &str ) -> Result< Option< String >, io::Error >
{
  let Some( doc ) = read_mapping( path )? else { return Ok( None ); };
  let Some( pointer ) = section_get( &doc, DEFAULT_PROFILE_KEY ) else { return Ok( None ); };
  Ok( pointer.get( &key( mode ) ).and_then( serde_yaml::Value::as_str ).map( str::to_string ) )
}

/// Set or clear the `default_profile.<mode>` pointer. `name = None` clears
/// the pointer for that mode (removing the `default_profile` section
/// entirely once it becomes empty).
///
/// # Errors
///
/// Returns `Err` if the file exists but fails to parse as YAML, or if the
/// write fails.
#[ inline ]
pub fn set_default_profile( path : &Path, mode : &str, name : Option< &str > ) -> Result< (), io::Error >
{
  let mut doc = read_mapping_or_empty( path )?;
  let mut pointer = section_get( &doc, DEFAULT_PROFILE_KEY ).cloned().unwrap_or_default();
  match name
  {
    Some( n ) => { pointer.insert( key( mode ), serde_yaml::Value::String( n.to_string() ) ); }
    None      => { pointer.remove( &key( mode ) ); }
  }
  if pointer.is_empty()
  {
    doc.remove( &key( DEFAULT_PROFILE_KEY ) );
  }
  else
  {
    doc.insert( key( DEFAULT_PROFILE_KEY ), serde_yaml::Value::Mapping( pointer ) );
  }
  write_mapping( path, &doc )
}
