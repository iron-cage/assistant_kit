//! Tiered TOML config I/O: read (project + user) and write (user-tier only)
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
//! key, or agrees to refuse the file (BUG-593). `set_user_tier`/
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
/// not a string, or if a tier's file fails to parse as TOML (BUG-593: a
/// malformed file is treated as absent, never misread).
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
/// absent. Every other key keeps its TOML type and table placement — a
/// sibling `[table]`'s keys are never moved to the top level. Uses atomic
/// write (tmp file + rename).
///
/// # Errors
///
/// Returns `Err` if the file cannot be read (except `NotFound`, treated as
/// empty), if the existing content fails to parse as TOML, or if the write
/// fails.
#[ inline ]
pub fn set_user_tier( user_path : &Path, key : &str, value : &str ) -> Result< (), io::Error >
{
  let mut table = read_table_for_write( user_path )?;
  table.insert( key.to_string(), toml::Value::String( value.to_string() ) );
  let toml = serialize_table( &table, user_path )?;
  atomic_write( user_path, &toml )
}

/// Remove a key from the user-tier TOML file. Every other key keeps its
/// TOML type and table placement. No-op (no write, no file created) if the
/// key or the file itself is absent — mirrors `settings_io::remove_setting`'s
/// idempotent-reset semantics.
///
/// # Errors
///
/// Returns `Err` if the file cannot be read (except `NotFound`, treated as
/// empty), if the existing content fails to parse as TOML, or if the write
/// fails.
#[ inline ]
pub fn remove_user_tier( user_path : &Path, key : &str ) -> Result< (), io::Error >
{
  let mut table = read_table_for_write( user_path )?;
  if table.remove( key ).is_none()
  {
    return Ok( () );
  }
  let toml = serialize_table( &table, user_path )?;
  atomic_write( user_path, &toml )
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
/// Pitfall: sharing a file's path never means sharing its contents — two
///   readers with different grammars still disagree on the same bytes, and the
///   reader that understands less does so silently. A malformed file is now
///   treated as absent (never misread) rather than misreading the first
///   duplicate key; matching `clr run`'s hard failure on a malformed file would
///   need `get_tiered`'s `Option<String>` signature to become fallible, which
///   ripples into every caller — left as a documented, deliberately deferred
///   decision (BUG-593 `## Fix Location`, "Malformed file (TBD)").
fn read_table( path : &Path ) -> Option< toml::Table >
{
  match std::fs::read_to_string( path )
  {
    Ok( src ) => src.parse::< toml::Table >().ok(),
    Err( e ) if e.kind() == io::ErrorKind::NotFound => Some( toml::Table::new() ),
    Err( _ ) => None,
  }
}

fn read_string_key( path : &Path, key : &str ) -> Option< String >
{
  read_table( path )?.get( key )?.as_str().map( str::to_string )
}

/// Like [`read_table`], but for a write path: a malformed existing file is an
/// `Err`, never silently treated as empty — overwriting unparseable content as
/// if it held nothing would destroy it without warning.
fn read_table_for_write( path : &Path ) -> Result< toml::Table, io::Error >
{
  match std::fs::read_to_string( path )
  {
    Ok( src ) => src.parse::< toml::Table >()
      .map_err( | e | io::Error::new( io::ErrorKind::InvalidData, format!( "invalid TOML in {}: {e}", path.display() ) ) ),
    Err( e ) if e.kind() == io::ErrorKind::NotFound => Ok( toml::Table::new() ),
    Err( e ) => Err( e ),
  }
}

fn serialize_table( table : &toml::Table, path : &Path ) -> Result< String, io::Error >
{
  toml::to_string( table )
    .map_err( | e | io::Error::new( io::ErrorKind::InvalidData, format!( "failed to serialize {}: {e}", path.display() ) ) )
}
