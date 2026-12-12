//! `toml_io` tiered get/set unit tests
//!
//! ## Purpose
//!
//! Verify `get_tiered` merges project and user TOML tiers (project wins),
//! treats missing files as absent (never panics/errors), and only accepts
//! plain string values at the document's top level. Verify `set_user_tier`
//! writes the user-tier file and never clobbers sibling keys or tables.
//! Verify `remove_user_tier` deletes a key without disturbing siblings and
//! is a true no-op (no file created) when the key or file is absent.
//! Fix(BUG-593): also verify every TOML form `clr run` accepts but the
//! prior hand-rolled subset diverged on (trailing comment, literal string,
//! `[table]` header, duplicate key) now agrees with `clr run`'s own
//! `toml`-crate parsing.
//!
//! ## Coverage
//!
//! - User tier only, key present → `Some`
//! - Project tier overrides user tier when both set
//! - Both files absent → `None`, no panic
//! - Non-string value (bare/number) → `None`
//! - A value followed by a trailing comment still reads
//! - A literal (single-quoted) string value reads
//! - A key nested inside `[table]` is not a top-level value → `None`
//! - A duplicate key (invalid TOML) reads as absent, not the first value
//! - `set_user_tier` creates the file and the key is readable back
//! - `set_user_tier` preserves sibling keys of other types untouched
//! - `set_user_tier` preserves a sibling `[table]`'s own contents untouched
//! - `set_user_tier` overwrites an existing key's value
//! - `remove_user_tier` removes the key; `get_tiered` then returns `None`
//! - `remove_user_tier` preserves sibling keys
//! - `remove_user_tier` on an absent file is a no-op (no file created)
//! - BUG-593: a trailing comment, a literal string, a `[table]` header, and a
//!   duplicate key each read the same value `clr run`'s real TOML parser would
//!   (or `None`/refuse, never a silently-wrong value); a write never flattens
//!   a sibling `[table]`'s keys to the top level
//!
//! ## Test Matrix
//!
//! | Test | Scenario |
//! |------|----------|
//! | `get_tiered_returns_user_tier_value` | T1: user file has `model = "x"`, no project path → `Some("x")` |
//! | `get_tiered_project_overrides_user` | T2: both set to different values → project's value wins |
//! | `get_tiered_both_absent_returns_none` | T3: both files missing → `None`, no panic |
//! | `get_tiered_rejects_non_string_value` | `model = 42` (bare number) → `None` |
//! | `get_tiered_reads_value_with_trailing_comment` | BUG-593: `model = "x" # pinned` → `Some("x")` |
//! | `get_tiered_reads_literal_string_value` | BUG-593: `model = 'x'` → `Some("x")` |
//! | `get_tiered_ignores_key_inside_table` | BUG-593: `[profile]\nmodel = "x"` → `None` (not top-level) |
//! | `get_tiered_malformed_toml_returns_none` | BUG-593: duplicate `model` key (invalid TOML) → `None`, not the first value |
//! | `set_user_tier_creates_file_and_is_readable` | absent file → key created, `get_tiered` reads it back |
//! | `set_user_tier_preserves_sibling_keys` | pre-existing string/number/bool keys untouched after setting `model` |
//! | `set_user_tier_preserves_sibling_table` | BUG-593: a sibling `[notes]` table's own key stays nested, not promoted to top level |
//! | `set_user_tier_overwrites_existing_key` | pre-existing `model` value replaced by new value |
//! | `remove_user_tier_removes_key` | pre-existing `model` key → removed, `get_tiered` returns `None` |
//! | `remove_user_tier_preserves_sibling_keys` | pre-existing sibling keys untouched after removing `model` |
//! | `remove_user_tier_missing_file_is_noop` | absent file → `Ok(())`, no file created |

use claude_core::toml_io::{ get_tiered, set_user_tier, remove_user_tier };

fn write_toml( dir : &std::path::Path, name : &str, raw : &str ) -> std::path::PathBuf
{
  let path = dir.join( name );
  std::fs::write( &path, raw ).expect( "write toml file" );
  path
}

#[test]
fn get_tiered_returns_user_tier_value()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "model = \"x\"\n" );
  assert_eq!( get_tiered( None, &user_path, "model" ), Some( "x".to_string() ) );
}

#[test]
fn get_tiered_project_overrides_user()
{
  let dir          = tempfile::TempDir::new().expect( "temp dir" );
  let user_path    = write_toml( dir.path(), "config.toml", "model = \"user-value\"\n" );
  let project_path = write_toml( dir.path(), ".clr.toml", "model = \"project-value\"\n" );
  assert_eq!(
    get_tiered( Some( &project_path ), &user_path, "model" ),
    Some( "project-value".to_string() )
  );
}

#[test]
fn get_tiered_both_absent_returns_none()
{
  let dir             = tempfile::TempDir::new().expect( "temp dir" );
  let missing_user    = dir.path().join( "config.toml" );
  let missing_project = dir.path().join( ".clr.toml" );
  assert_eq!( get_tiered( Some( &missing_project ), &missing_user, "model" ), None );
}

#[test]
fn get_tiered_rejects_non_string_value()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "model = 42\n" );
  assert_eq!( get_tiered( None, &user_path, "model" ), None );
}

// BUG-593 — `clr run` parses this file as real TOML; these four forms diverged under the old subset.
#[test]
fn get_tiered_reads_value_with_trailing_comment()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "model = \"x\" # pinned\n" );
  assert_eq!( get_tiered( None, &user_path, "model" ), Some( "x".to_string() ) );
}

#[test]
fn get_tiered_reads_literal_string_value()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "model = 'x'\n" );
  assert_eq!( get_tiered( None, &user_path, "model" ), Some( "x".to_string() ) );
}

#[test]
fn get_tiered_ignores_key_inside_table()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "[profile]\nmodel = \"x\"\n" );
  assert_eq!(
    get_tiered( None, &user_path, "model" ), None,
    "a key nested under [profile] must not be read as a top-level key"
  );
}

#[test]
fn get_tiered_malformed_toml_returns_none()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "model = \"a\"\nmodel = \"b\"\n" );
  assert_eq!(
    get_tiered( None, &user_path, "model" ), None,
    "a duplicate key makes the file invalid TOML; the first value must never be silently returned"
  );
}

#[test]
fn set_user_tier_creates_file_and_is_readable()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = dir.path().join( "config.toml" );
  set_user_tier( &user_path, "model", "claude-sonnet-5" ).expect( "set_user_tier must succeed" );
  assert_eq!( get_tiered( None, &user_path, "model" ), Some( "claude-sonnet-5".to_string() ) );
}

#[test]
fn set_user_tier_preserves_sibling_keys()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml(
    dir.path(),
    "config.toml",
    "max_tokens = 200000\nno_effort_max = true\nname = \"unchanged\"\n",
  );
  set_user_tier( &user_path, "model", "claude-opus-4-8" ).expect( "set_user_tier must succeed" );

  let raw = std::fs::read_to_string( &user_path ).expect( "read back config.toml" );
  assert!( raw.contains( "max_tokens = 200000" ), "sibling number key must survive untouched. Got:\n{raw}" );
  assert!( raw.contains( "no_effort_max = true" ), "sibling bool key must survive untouched. Got:\n{raw}" );
  assert_eq!( get_tiered( None, &user_path, "name" ), Some( "unchanged".to_string() ) );
  assert_eq!( get_tiered( None, &user_path, "model" ), Some( "claude-opus-4-8".to_string() ) );
}

// BUG-593 — a write re-serializes the whole document; a sibling table's own key must stay nested.
#[test]
fn set_user_tier_preserves_sibling_table()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "[notes]\nowner = \"ci\"\n" );
  assert_eq!(
    get_tiered( None, &user_path, "owner" ), None,
    "owner starts nested under [notes], not readable as a top-level key"
  );

  set_user_tier( &user_path, "model", "claude-opus-4-8" ).expect( "set_user_tier must succeed" );

  assert_eq!( get_tiered( None, &user_path, "model" ), Some( "claude-opus-4-8".to_string() ) );
  // `owner` must still be nested under `[notes]`, not promoted to a top-level key.
  assert_eq!( get_tiered( None, &user_path, "owner" ), None );
  let raw   = std::fs::read_to_string( &user_path ).expect( "read back config.toml" );
  let table = raw.parse::< toml::Table >().expect( "written file must still be valid TOML" );
  assert_eq!(
    table.get( "notes" ).and_then( | notes | notes.get( "owner" ) ).and_then( toml::Value::as_str ),
    Some( "ci" ),
    "owner must stay nested under [notes]. Got:\n{raw}"
  );
}

#[test]
fn set_user_tier_overwrites_existing_key()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "model = \"old-value\"\n" );
  set_user_tier( &user_path, "model", "new-value" ).expect( "set_user_tier must succeed" );
  assert_eq!( get_tiered( None, &user_path, "model" ), Some( "new-value".to_string() ) );
}

#[test]
fn remove_user_tier_removes_key()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml( dir.path(), "config.toml", "model = \"claude-opus-4-8\"\n" );
  remove_user_tier( &user_path, "model" ).expect( "remove_user_tier must succeed" );
  assert_eq!( get_tiered( None, &user_path, "model" ), None );
}

#[test]
fn remove_user_tier_preserves_sibling_keys()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_toml(
    dir.path(),
    "config.toml",
    "model = \"claude-opus-4-8\"\nmax_tokens = 200000\nname = \"unchanged\"\n",
  );
  remove_user_tier( &user_path, "model" ).expect( "remove_user_tier must succeed" );

  let raw = std::fs::read_to_string( &user_path ).expect( "read back config.toml" );
  assert!( raw.contains( "max_tokens = 200000" ), "sibling number key must survive untouched. Got:\n{raw}" );
  assert_eq!( get_tiered( None, &user_path, "name" ), Some( "unchanged".to_string() ) );
  assert_eq!( get_tiered( None, &user_path, "model" ), None );
}

#[test]
fn remove_user_tier_missing_file_is_noop()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = dir.path().join( "config.toml" );
  remove_user_tier( &user_path, "model" ).expect( "remove_user_tier must succeed on absent file" );
  assert!( !user_path.exists(), "remove_user_tier must not create the file when it was absent" );
}
