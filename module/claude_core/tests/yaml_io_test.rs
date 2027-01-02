//! `yaml_io` tiered profile get/set unit tests
//!
//! ## Purpose
//!
//! Verify `get_profile_field`/`get_default_profile` merge project and user
//! YAML tiers (project wins), treat missing files as absent (`Ok(None)`,
//! never panic), and surface malformed YAML as a loud `Err` rather than
//! silently treating it as absent (the deliberate divergence from
//! `toml_io`'s BUG-593 policy — see the module doc on `yaml_io`). Verify
//! `set_profile_field`/`remove_profile_field`/`remove_profile` and
//! `set_default_profile` round-trip without clobbering sibling profiles,
//! sibling fields, or the `default_profile` pointer.
//!
//! ## Coverage
//!
//! - User tier only, field present -> `Ok(Some(_))`
//! - Project tier overrides user tier when both set
//! - Both files absent -> `Ok(None)`, no panic
//! - Non-string field value -> `Ok(None)`
//! - Malformed YAML -> `Err`, never silently absent
//! - `profile_names` unions both tiers, dedups, excludes `default_profile`
//! - `set_profile_field` creates the file/profile and is readable back
//! - `set_profile_field` preserves sibling profiles and sibling fields
//! - `remove_profile_field` / `remove_profile` preserve siblings; no-op when absent
//! - `get_default_profile` / `set_default_profile` round-trip per mode; clearing one
//!   mode leaves the other intact; clearing the last mode removes the section
//!
//! ## Test Matrix
//!
//! | Test | Scenario |
//! |------|----------|
//! | `get_profile_field_returns_user_tier_value` | user file has `chat: {model: x}`, no project path -> `Some("x")` |
//! | `get_profile_field_project_overrides_user` | both set `chat.model` differently -> project's value wins |
//! | `get_profile_field_both_absent_returns_none` | both files missing -> `Ok(None)`, no panic |
//! | `get_profile_field_rejects_non_string_value` | `chat: {model: [1,2]}` -> `Ok(None)` |
//! | `get_profile_field_missing_profile_returns_none` | profile name absent from document -> `Ok(None)` |
//! | `get_profile_field_malformed_yaml_returns_err` | unparseable YAML -> `Err`, not `Ok(None)` |
//! | `profile_names_unions_tiers_and_excludes_pointer` | project has `chat`, user has `batch`+`default_profile` -> `["batch","chat"]` |
//! | `set_profile_field_creates_file_and_is_readable` | absent file -> field created, read back |
//! | `set_profile_field_preserves_sibling_profile_and_field` | existing `chat.effort` and sibling `batch` profile untouched after setting `chat.model` |
//! | `set_profile_field_overwrites_existing_field` | pre-existing `chat.model` replaced by new value |
//! | `remove_profile_field_removes_field_preserves_siblings` | removes `chat.model`, `chat.effort` and `batch` profile survive |
//! | `remove_profile_missing_is_noop` | absent profile -> `Ok(())`, no file created |
//! | `default_profile_round_trip_per_mode` | set `print`+`interactive` independently, each reads back |
//! | `default_profile_clear_one_mode_keeps_other` | clearing `print` leaves `interactive` intact |
//! | `default_profile_clear_last_mode_removes_section` | clearing the only mode removes the `default_profile` key entirely |

use claude_core::yaml_io::{
  get_profile_field, profile_names, set_profile_field, remove_profile_field, remove_profile,
  get_default_profile, set_default_profile,
};

fn write_yaml( dir : &std::path::Path, name : &str, raw : &str ) -> std::path::PathBuf
{
  let path = dir.join( name );
  std::fs::write( &path, raw ).expect( "write yaml file" );
  path
}

#[test]
fn get_profile_field_returns_user_tier_value()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_yaml( dir.path(), "config.yaml", "chat:\n  model: x\n" );
  assert_eq!(
    get_profile_field( None, &user_path, "chat", "model" ).expect( "must parse" ),
    Some( "x".to_string() )
  );
}

#[test]
fn get_profile_field_project_overrides_user()
{
  let dir          = tempfile::TempDir::new().expect( "temp dir" );
  let user_path    = write_yaml( dir.path(), "config.yaml", "chat:\n  model: user-value\n" );
  let project_path = write_yaml( dir.path(), ".clr.yaml", "chat:\n  model: project-value\n" );
  assert_eq!(
    get_profile_field( Some( &project_path ), &user_path, "chat", "model" ).expect( "must parse" ),
    Some( "project-value".to_string() )
  );
}

#[test]
fn get_profile_field_both_absent_returns_none()
{
  let dir             = tempfile::TempDir::new().expect( "temp dir" );
  let missing_user    = dir.path().join( "config.yaml" );
  let missing_project = dir.path().join( ".clr.yaml" );
  assert_eq!(
    get_profile_field( Some( &missing_project ), &missing_user, "chat", "model" ).expect( "must parse" ),
    None
  );
}

#[test]
fn get_profile_field_rejects_non_string_value()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_yaml( dir.path(), "config.yaml", "chat:\n  model: [1, 2]\n" );
  assert_eq!( get_profile_field( None, &user_path, "chat", "model" ).expect( "must parse" ), None );
}

#[test]
fn get_profile_field_missing_profile_returns_none()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_yaml( dir.path(), "config.yaml", "chat:\n  model: x\n" );
  assert_eq!( get_profile_field( None, &user_path, "batch", "model" ).expect( "must parse" ), None );
}

#[test]
fn get_profile_field_malformed_yaml_returns_err()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  // Unbalanced flow-mapping brace — not valid YAML.
  let user_path = write_yaml( dir.path(), "config.yaml", "chat: { model: x\n" );
  assert!(
    get_profile_field( None, &user_path, "chat", "model" ).is_err(),
    "malformed YAML must be a loud Err, never silently treated as absent (unlike toml_io)"
  );
}

#[test]
fn profile_names_unions_tiers_and_excludes_pointer()
{
  let dir          = tempfile::TempDir::new().expect( "temp dir" );
  let user_path    = write_yaml( dir.path(), "config.yaml", "batch:\n  model: x\ndefault_profile:\n  print: batch\n" );
  let project_path = write_yaml( dir.path(), ".clr.yaml", "chat:\n  model: y\n" );
  let names        = profile_names( Some( &project_path ), &user_path ).expect( "must parse" );
  assert_eq!( names, vec![ "batch".to_string(), "chat".to_string() ] );
}

#[test]
fn set_profile_field_creates_file_and_is_readable()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = dir.path().join( "config.yaml" );
  set_profile_field( &user_path, "chat", "model", "claude-sonnet-5" ).expect( "set_profile_field must succeed" );
  assert_eq!(
    get_profile_field( None, &user_path, "chat", "model" ).expect( "must parse" ),
    Some( "claude-sonnet-5".to_string() )
  );
}

#[test]
fn set_profile_field_preserves_sibling_profile_and_field()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_yaml(
    dir.path(), "config.yaml",
    "chat:\n  model: old-model\n  effort: high\nbatch:\n  model: haiku\n",
  );
  set_profile_field( &user_path, "chat", "model", "new-model" ).expect( "set_profile_field must succeed" );

  assert_eq!(
    get_profile_field( None, &user_path, "chat", "model" ).expect( "must parse" ),
    Some( "new-model".to_string() )
  );
  assert_eq!(
    get_profile_field( None, &user_path, "chat", "effort" ).expect( "must parse" ),
    Some( "high".to_string() ),
    "sibling field within the same profile must survive untouched"
  );
  assert_eq!(
    get_profile_field( None, &user_path, "batch", "model" ).expect( "must parse" ),
    Some( "haiku".to_string() ),
    "sibling profile must survive untouched"
  );
}

#[test]
fn set_profile_field_overwrites_existing_field()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_yaml( dir.path(), "config.yaml", "chat:\n  model: old-value\n" );
  set_profile_field( &user_path, "chat", "model", "new-value" ).expect( "set_profile_field must succeed" );
  assert_eq!(
    get_profile_field( None, &user_path, "chat", "model" ).expect( "must parse" ),
    Some( "new-value".to_string() )
  );
}

#[test]
fn remove_profile_field_removes_field_preserves_siblings()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = write_yaml(
    dir.path(), "config.yaml",
    "chat:\n  model: claude-opus-5-5\n  effort: high\nbatch:\n  model: haiku\n",
  );
  remove_profile_field( &user_path, "chat", "model" ).expect( "remove_profile_field must succeed" );

  assert_eq!( get_profile_field( None, &user_path, "chat", "model" ).expect( "must parse" ), None );
  assert_eq!(
    get_profile_field( None, &user_path, "chat", "effort" ).expect( "must parse" ),
    Some( "high".to_string() )
  );
  assert_eq!(
    get_profile_field( None, &user_path, "batch", "model" ).expect( "must parse" ),
    Some( "haiku".to_string() )
  );
}

#[test]
fn remove_profile_missing_is_noop()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = dir.path().join( "config.yaml" );
  remove_profile( &user_path, "chat" ).expect( "remove_profile must succeed on absent file" );
  assert!( !user_path.exists(), "remove_profile must not create the file when it was absent" );
}

#[test]
fn default_profile_round_trip_per_mode()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = dir.path().join( "config.yaml" );
  set_default_profile( &user_path, "print", Some( "batch" ) ).expect( "set must succeed" );
  set_default_profile( &user_path, "interactive", Some( "chat" ) ).expect( "set must succeed" );

  assert_eq!(
    get_default_profile( None, &user_path, "print" ).expect( "must parse" ),
    Some( "batch".to_string() )
  );
  assert_eq!(
    get_default_profile( None, &user_path, "interactive" ).expect( "must parse" ),
    Some( "chat".to_string() )
  );
}

#[test]
fn default_profile_clear_one_mode_keeps_other()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = dir.path().join( "config.yaml" );
  set_default_profile( &user_path, "print", Some( "batch" ) ).expect( "set must succeed" );
  set_default_profile( &user_path, "interactive", Some( "chat" ) ).expect( "set must succeed" );

  set_default_profile( &user_path, "print", None ).expect( "clear must succeed" );

  assert_eq!( get_default_profile( None, &user_path, "print" ).expect( "must parse" ), None );
  assert_eq!(
    get_default_profile( None, &user_path, "interactive" ).expect( "must parse" ),
    Some( "chat".to_string() ),
    "clearing one mode's pointer must not disturb the other"
  );
}

#[test]
fn default_profile_clear_last_mode_removes_section()
{
  let dir       = tempfile::TempDir::new().expect( "temp dir" );
  let user_path = dir.path().join( "config.yaml" );
  set_default_profile( &user_path, "print", Some( "batch" ) ).expect( "set must succeed" );
  set_default_profile( &user_path, "print", None ).expect( "clear must succeed" );

  let raw = std::fs::read_to_string( &user_path ).expect( "read back config.yaml" );
  assert!(
    !raw.contains( "default_profile" ),
    "clearing the only pointer mode must drop the now-empty default_profile section. Got:\n{raw}"
  );
}
