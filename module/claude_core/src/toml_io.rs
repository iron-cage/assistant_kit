//! Tiered TOML config I/O: read (project + user) and write (user-tier only)
//! entries in a `.toml` file.
//!
//! Mirrors `settings_io`'s JSON precedent's atomicity and type-rejection
//! guarantees, for TOML's full syntax.
//!
//! # Design
//!
//! Fix(BUG-593): parses with the `toml` crate — the same grammar `clr run`
//!   uses (`claude_runner::cli::config::read_toml_table`) — so every reader
//!   of `config.toml`/`.clr.toml` agrees on the same file's value for the
//!   same key, or refuses it the same way. This ends this module's prior
//!   "stdlib only, hand-rolled parser" design (`toml` is already a
//!   workspace dependency and `clr run`'s own parser, so this extends an
//!   existing dependency's use rather than adding a new one to the
//!   ecosystem); see `readme.md` for the crate-level charter note.
//! Root cause: a hand-rolled line-oriented subset silently diverged from
//!   real TOML on comments, literal strings, `[section]` headers, and
//!   duplicate keys.
//! Pitfall: a value is read only at the document's TOP level — matching
//!   `clr run`'s own `ConfigDefaults` deserialization, which never descends
//!   into a `[table]` for a top-level field. Reading inside a table would
//!   silently reintroduce the same disagreement this fix removes.
//!
//! A write re-serializes the whole parsed document, so sibling top-level
//! keys and every table's own contents survive untouched; comments do not
//! survive a write (a format-preserving edit would need `toml_edit`, not
//! adopted here — no concrete need for it yet). A file that fails to parse
//! as TOML reads as absent (`None`, matching "no value found") and refuses
//! a write (`Err`) rather than risk discarding content it cannot
//! understand.

use std::io;
use std::path::Path;

use crate::file_io::atomic_write;

/// Get a key's string value, checking `project_path` first (if given) then
/// `user_path`. Missing files are treated as absent, not an error. Returns
/// `None` if the key is absent from both tiers, if its value is present but
/// not a plain string, or if the file fails to parse as TOML.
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

// BUG-593 — reads with the same grammar `clr run` uses; a malformed file reads as absent.
fn read_string_key( path : &Path, key : &str ) -> Option< String >
{
  let table = read_table( path ).ok().flatten()?;
  table.get( key )?.as_str().map( str::to_string )
}

/// Read and parse an existing file as a TOML table. `Ok(None)` for a
/// missing file (caller's absent-is-empty policy); `Err` for any other read
/// failure, including TOML that fails to parse.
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
