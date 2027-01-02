//! `profile` module: tiered profile + `default_profile` read/write tests.
//!
//! Each test runs in its own process under cargo-nextest (same guarantee
//! `config_path_test.rs` relies on for env mutation), so pinning
//! `CLR_CONFIG_DIR` (user scope) and `set_current_dir` (project scope,
//! which `ProfileScope::Project` always targets exactly — see `profile.rs`'s
//! read/write asymmetry note) is safe per test.
//!
//! ## Test Matrix
//!
//! | Test | Scenario |
//! |------|----------|
//! | `write_then_read_profile_field_user_scope` | write `chat.model` in User scope -> read back |
//! | `write_then_read_profile_field_project_scope` | write `chat.model` in Project scope (cwd) -> read back |
//! | `project_scope_overrides_user_for_same_field` | both set `chat.model` differently -> project wins on read |
//! | `provider_field_round_trips_like_any_other` | `provider` stores/reads with no special-casing |
//! | `default_profile_write_then_read_per_mode` | write `print`/`interactive` pointers -> read back independently |
//! | `profile_names_unions_both_tiers` | project has `chat`, user has `batch` -> both listed |
//! | `profile_names_in_scope_is_single_tier` | user-scope listing excludes a project-only profile |
//! | `remove_profile_field_then_read_is_none` | remove -> read returns `None` |
//! | `remove_profile_missing_is_ok_noop` | removing an absent profile is `Ok(())`, no error |
//! | `write_profile_field_user_scope_without_tier_errs` | `CLR_CONFIG_DIR`/`HOME` both unset -> `Err`, not a silent no-op |

use claude_runner_core::{
  ProfileScope, read_profile_field, read_default_profile_name, write_profile_field,
  remove_profile_field, remove_profile, write_default_profile, profile_names, profile_names_in_scope,
};

fn pin_user_tier() -> tempfile::TempDir
{
  let dir = tempfile::TempDir::new().expect( "temp dir" );
  std::env::set_var( "CLR_CONFIG_DIR", dir.path() );
  dir
}

fn enter_project_dir() -> tempfile::TempDir
{
  let dir = tempfile::TempDir::new().expect( "temp dir" );
  std::env::set_current_dir( dir.path() ).expect( "set cwd" );
  dir
}

#[ test ]
fn write_then_read_profile_field_user_scope()
{
  let _user = pin_user_tier();
  write_profile_field( ProfileScope::User, "chat", "model", "claude-opus-5-5" ).expect( "write must succeed" );
  assert_eq!(
    read_profile_field( "chat", "model" ).expect( "read must succeed" ),
    Some( "claude-opus-5-5".to_string() )
  );
}

#[ test ]
fn write_then_read_profile_field_project_scope()
{
  let _cwd = enter_project_dir();
  write_profile_field( ProfileScope::Project, "chat", "model", "claude-haiku-4-5-20251001" ).expect( "write must succeed" );
  assert_eq!(
    read_profile_field( "chat", "model" ).expect( "read must succeed" ),
    Some( "claude-haiku-4-5-20251001".to_string() )
  );
}

#[ test ]
fn project_scope_overrides_user_for_same_field()
{
  let _user = pin_user_tier();
  let _cwd  = enter_project_dir();
  write_profile_field( ProfileScope::User, "chat", "model", "user-value" ).expect( "write must succeed" );
  write_profile_field( ProfileScope::Project, "chat", "model", "project-value" ).expect( "write must succeed" );
  assert_eq!(
    read_profile_field( "chat", "model" ).expect( "read must succeed" ),
    Some( "project-value".to_string() ),
    "project scope must win over user scope for the same profile/field"
  );
}

#[ test ]
fn provider_field_round_trips_like_any_other()
{
  let _user = pin_user_tier();
  write_profile_field( ProfileScope::User, "chat", "provider", "anthropic" ).expect( "write must succeed" );
  assert_eq!(
    read_profile_field( "chat", "provider" ).expect( "read must succeed" ),
    Some( "anthropic".to_string() ),
    "storage has no special-casing for 'provider' — clr's own code is what never reads it"
  );
}

#[ test ]
fn default_profile_write_then_read_per_mode()
{
  let _user = pin_user_tier();
  write_default_profile( ProfileScope::User, "print", Some( "batch" ) ).expect( "write must succeed" );
  write_default_profile( ProfileScope::User, "interactive", Some( "chat" ) ).expect( "write must succeed" );
  assert_eq!( read_default_profile_name( "print" ).expect( "read must succeed" ), Some( "batch".to_string() ) );
  assert_eq!( read_default_profile_name( "interactive" ).expect( "read must succeed" ), Some( "chat".to_string() ) );
}

#[ test ]
fn profile_names_unions_both_tiers()
{
  let _user = pin_user_tier();
  let _cwd  = enter_project_dir();
  write_profile_field( ProfileScope::User, "batch", "model", "haiku" ).expect( "write must succeed" );
  write_profile_field( ProfileScope::Project, "chat", "model", "opus" ).expect( "write must succeed" );
  assert_eq!( profile_names().expect( "must succeed" ), vec![ "batch".to_string(), "chat".to_string() ] );
}

#[ test ]
fn profile_names_in_scope_is_single_tier()
{
  let _user = pin_user_tier();
  let _cwd  = enter_project_dir();
  write_profile_field( ProfileScope::User, "batch", "model", "haiku" ).expect( "write must succeed" );
  write_profile_field( ProfileScope::Project, "chat", "model", "opus" ).expect( "write must succeed" );
  assert_eq!(
    profile_names_in_scope( ProfileScope::User ).expect( "must succeed" ),
    vec![ "batch".to_string() ],
    "user-scope listing must not include a project-only profile"
  );
}

#[ test ]
fn remove_profile_field_then_read_is_none()
{
  let _user = pin_user_tier();
  write_profile_field( ProfileScope::User, "chat", "model", "x" ).expect( "write must succeed" );
  remove_profile_field( ProfileScope::User, "chat", "model" ).expect( "remove must succeed" );
  assert_eq!( read_profile_field( "chat", "model" ).expect( "read must succeed" ), None );
}

#[ test ]
fn remove_profile_missing_is_ok_noop()
{
  let _user = pin_user_tier();
  remove_profile( ProfileScope::User, "nonexistent" ).expect( "removing an absent profile must be Ok, not an error" );
}

#[ test ]
fn write_profile_field_user_scope_without_tier_errs()
{
  std::env::remove_var( "CLR_CONFIG_DIR" );
  std::env::remove_var( "HOME" );
  assert!(
    write_profile_field( ProfileScope::User, "chat", "model", "x" ).is_err(),
    "writing to User scope with no user tier configured must error, never silently no-op"
  );
}
