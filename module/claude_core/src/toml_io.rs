//! key-value entries in a `.toml` file.
//!
//! Mirrors `settings_io`'s JSON precedent's atomicity and type-rejection
//! guarantees, but for TOML. Only string values are ever returned by the
//! string-typed getter; any other value type (number, bool, array, inline
//! table) is preserved through read-modify-write but never surfaced as a
//! string.
//!
//! # Design
//!
//! Parses with the `toml` crate — the same grammar `clr run`'s config tier
//! uses (`claude_runner/src/cli/config.rs::read_toml_table`) — so every
//! reader of `config.toml`/`.clr.toml` agrees on the same value for the same
//! key (BUG-593), with one deliberate read/write asymmetry on a malformed
//! file — see `read_string_key`'s doc comment below. `set_user_tier`/
//! `remove_user_tier` round-trip through a `toml::Table`: a sibling key's
//! number, bool, array, or `[table]` survives untouched and is never
//! flattened to the top level. Comments and exact formatting are not
//! preserved on write (true before BUG-593 too) — only value identity and
//! structural placement are guaranteed.

use std::io;
use std::path::Path;

use crate::file_io::atomic_write;

/// Get a key's string value, checking `project_path` first (if given) then
/// `user_path`. Missing files are treated as absent, not an error. Returns
/// `None` if the key is absent from both tiers, if its value is present but
/// not a plain string, if its value lives inside a `[table]` rather than at
/// the document's top level, or if a tier's file fails to parse as TOML
/// (BUG-593: a malformed file is treated as absent, never misread).
#[ inline ]
#[ must_use ]
pub fn get_tiered( project_path : Option< &Path >, user_path : &Path, key : &str ) -> Option< String >
{
  if let Some( path ) = project_path
  {
    if let Some( value ) = read_string_key( path, key )
    {
      return Some( value );
    }
  }
  read_string_key( user_path, key )
}

/// Set a key's value in the user-tier TOML file, creating the file if
/// absent. Every other top-level key and every table's own contents are
/// preserved unchanged (comments are not). Uses atomic write (tmp file +
/// rename).
///
/// # Errors
///
/// Returns `Err` if the file cannot be read (except `NotFound`, treated as
/// empty), if its existing content fails to parse as TOML, or if the write
/// fails.
#[ inline ]
pub fn set_user_tier( user_path : &Path, key : &str, value : &str ) -> Result< (), io::Error >
{
  let mut table = read_table_or_empty( user_path )?;
  table.insert( key.to_string(), toml::Value::String( value.to_string() ) );
  atomic_write( user_path, &serialize_table( user_path, &table )? )
}

/// Remove a key from the user-tier TOML file. Every other top-level key and
/// every table's own contents are preserved unchanged. No-op (no write, no
/// file created) if the key or the file itself is absent — mirrors
/// `settings_io::remove_setting`'s idempotent-reset semantics.
///
/// # Errors
///
/// Returns `Err` if the file cannot be read (except `NotFound`, treated as
/// empty), if its existing content fails to parse as TOML, or if the write
/// fails.
#[ inline ]
pub fn remove_user_tier( user_path : &Path, key : &str ) -> Result< (), io::Error >
{
  let mut table = read_table_or_empty( user_path )?;
  if table.remove( key ).is_none()
  {
    return Ok( () );
  }
  atomic_write( user_path, &serialize_table( user_path, &table )? )
}

// ─── Private helpers ──────────────────────────────────────────────────────────

/// Fix(BUG-593): every reader of `config.toml`/`.clr.toml` now parses with the
/// same TOML grammar `clr run` uses, instead of a hand-rolled line-oriented
/// subset.
/// Root cause: `toml_io` was written (task 407) for files assumed to hold only
///   `key = "value"` lines and parsed them one line at a time — a trailing
///   comment, a literal string, a `[table]` header, or a duplicate key all
///   round-tripped differently than `clr run`'s real TOML parser saw them, so
///   `clr isolated` and clp silently disagreed with `clr run` on the same file.
/// Pitfall: two distinct gaps remain, both deliberate. (1) A malformed file
///   reads as absent here (never misread) rather than erroring, unlike `clr
///   run`'s hard failure on the same file — matching it would need
///   `get_tiered`'s `Option<String>` signature to become fallible, which
///   ripples into every caller (BUG-593 `## Fix Location`, "Malformed file
///   (TBD)"). (2) A value is read only at the document's TOP level, matching
///   `clr run`'s own `ConfigDefaults` deserialization, which never descends
///   into a `[table]` for a top-level field — reading inside a table would
///   silently reintroduce the same disagreement this fix removes.
fn read_string_key( path : &Path, key : &str ) -> Option< String >
{
  let table = read_table( path ).ok().flatten()?;
  table.get( key )?.as_str().map( str::to_string )
}

/// Read and parse an existing file as a TOML table (BUG-593: parses with the
/// same grammar `clr run` uses). `Ok(None)` for a missing file (caller's
/// absent-is-empty policy); `Err` for any other read failure, including TOML
/// that fails to parse.
fn read_table( path : &Path ) -> Result< Option< toml::Table >, io::Error >
{
  match std::fs::read_to_string( path )
  {
    Ok( src ) => src.parse::< toml::Table >()
      .map( Some )
      .map_err( | e | io::Error::new( io::ErrorKind::InvalidData, format!( "malformed TOML in {}: {e}", path.display() ) ) ),
    Err( e ) if e.kind() == io::ErrorKind::NotFound => Ok( None ),
    Err( e ) => Err( e ),
  }
}

fn read_table_or_empty( path : &Path ) -> Result< toml::Table, io::Error >
{
  Ok( read_table( path )?.unwrap_or_default() )
}

fn serialize_table( path : &Path, table : &toml::Table ) -> Result< String, io::Error >
{
  toml::to_string( table )
    .map_err( | e | io::Error::new( io::ErrorKind::InvalidData, format!( "cannot serialize TOML for {}: {e}", path.display() ) ) )
}
