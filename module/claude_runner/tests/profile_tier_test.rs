//! Integration tests for the profile tier (`.clr.yaml` / `config.yaml`) — sits
//! between the `CLR_*` env tier and the flat config-file tier in the 5-level
//! precedence chain (`docs/cli/config_param.md § Discovery & Precedence`).
#![ cfg( unix ) ]
#![ cfg( feature = "enabled" ) ]
//!
//! Test spec: `docs/cli/config_param.md`, `docs/cli/param/097_profile.md`,
//! `docs/feature/007_yaml_global_config.md`.
//!
//! The underlying tiering/walk-up/RMW logic is already exhaustively unit-tested
//! in `claude_runner_core::profile` (`profile_test.rs`, `yaml_path_test.rs`) and
//! `claude_core::yaml_io` (`yaml_io_test.rs`) — these tests cover only the
//! integration-level wiring in `clr` itself: flag/env selection, mode-specific
//! default-profile pointer, precedence against the other tiers, the
//! not-found error, and the Provider Gate still applying to a profile-sourced
//! model.
//!
//! # Test Case Index
//!
//! | ID  | Name                                                          | Category   |
//! |-----|---------------------------------------------------------------|------------|
//! | T01 | `--profile` selects a user-tier profile's model                | Selection  |
//! | T02 | `CLR_PROFILE` env var selects a profile (no `--profile` flag)   | Selection  |
//! | T03 | no selector, print mode -> `default_profile.print` pointer used | Mode Default |
//! | T04 | no selector, `--interactive` -> `default_profile.interactive` pointer used | Mode Default |
//! | T05 | CLI `--model` still wins over the selected profile's model      | Precedence |
//! | T06 | project `.clr.yaml` profile overrides a same-named user profile | Precedence |
//! | T07 | unknown profile name -> exit 1, stderr lists available profiles | Error Handling |
//! | T08 | profile sets only `effort` -> `model` still falls through to built-in default | Partial Profile |
//! | T09 | live seat env block suppresses a profile-sourced `model` (Provider Gate) | Provider Gate |

mod cli_binary_test_helpers;
use cli_binary_test_helpers::{ exit_code, run_cli_with_env, run_cli_in_dir, stderr_str, stdout_str };

/// Write a minimal profile YAML file with one profile's `model`/`effort` fields.
fn write_profile_yaml( dir : &std::path::Path, filename : &str, profile : &str, model : Option< &str >, effort : Option< &str > )
{
  let mut body = format!( "{profile}:\n" );
  if let Some( m ) = model { body.push_str( &format!( "  model: {m}\n" ) ); }
  if let Some( e ) = effort { body.push_str( &format!( "  effort: {e}\n" ) ); }
  std::fs::write( dir.join( filename ), body ).expect( "write profile yaml" );
}

fn write_default_profile_pointer( dir : &std::path::Path, filename : &str, mode : &str, name : &str )
{
  let existing = std::fs::read_to_string( dir.join( filename ) ).unwrap_or_default();
  let body = format!( "{existing}default_profile:\n  {mode}: {name}\n" );
  std::fs::write( dir.join( filename ), body ).expect( "write default_profile pointer" );
}

fn isolated_home() -> tempfile::TempDir
{
  tempfile::TempDir::new().expect( "home dir" )
}

// ── T01: --profile selects a user-tier profile's model ──────────────────────────

#[ test ]
fn t01_explicit_profile_flag_selects_model()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "fast", Some( "claude-haiku-4-5-20251001" ), None );
  let home = isolated_home();

  let out = run_cli_with_env(
    &[ "--profile", "fast", "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T01: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( "--model" ) && stdout.contains( "claude-haiku-4-5-20251001" ),
    "T01: --profile fast must apply its model. Got:\n{stdout}"
  );
}

// ── T02: CLR_PROFILE env var selects a profile ───────────────────────────────────

#[ test ]
fn t02_clr_profile_env_selects_model()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "deep", Some( "claude-opus-5-5" ), None );
  let home = isolated_home();

  let out = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
      ( "CLR_PROFILE", "deep" ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T02: must exit 0; stderr: {}", stderr_str( &out ) );
  assert!(
    stdout_str( &out ).contains( "claude-opus-5-5" ),
    "T02: CLR_PROFILE=deep must apply its model. Got:\n{}", stdout_str( &out )
  );
}

// ── T03: print mode uses default_profile.print ───────────────────────────────────

#[ test ]
fn t03_print_mode_uses_default_profile_print_pointer()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "batch", Some( "claude-haiku-4-5-20251001" ), None );
  write_default_profile_pointer( config_dir.path(), "config.yaml", "print", "batch" );
  let home = isolated_home();

  // A positional message with no --interactive is print mode (is_print_invocation).
  let out = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T03: must exit 0; stderr: {}", stderr_str( &out ) );
  assert!(
    stdout_str( &out ).contains( "claude-haiku-4-5-20251001" ),
    "T03: print-mode invocation must pick up default_profile.print. Got:\n{}", stdout_str( &out )
  );
}

// ── T04: --interactive forces default_profile.interactive ────────────────────────

#[ test ]
fn t04_interactive_flag_uses_default_profile_interactive_pointer()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "chat", Some( "claude-opus-5-5" ), None );
  write_default_profile_pointer( config_dir.path(), "config.yaml", "interactive", "chat" );
  let home = isolated_home();

  // --interactive forces is_print_invocation() false via its own `!cli.interactive`
  // short-circuit, regardless of the test harness's non-TTY stdin — --dry-run still
  // exits before any real interactive spawn, so this stays fast and side-effect-free.
  let out = run_cli_with_env(
    &[ "--interactive", "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T04: must exit 0; stderr: {}", stderr_str( &out ) );
  assert!(
    stdout_str( &out ).contains( "claude-opus-5-5" ),
    "T04: --interactive must pick up default_profile.interactive, not .print. Got:\n{}", stdout_str( &out )
  );
}

// ── T05: CLI --model wins over the selected profile ──────────────────────────────

#[ test ]
fn t05_cli_model_wins_over_profile()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "fast", Some( "claude-haiku-4-5-20251001" ), None );
  let home = isolated_home();

  let out = run_cli_with_env(
    &[ "--profile", "fast", "--model", "claude-opus-4-8", "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T05: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!( stdout.contains( "claude-opus-4-8" ), "T05: explicit --model must win. Got:\n{stdout}" );
  assert!( !stdout.contains( "claude-haiku-4-5-20251001" ), "T05: profile's model must not leak through. Got:\n{stdout}" );
}

// ── T06: project .clr.yaml overrides a same-named user profile ──────────────────

#[ test ]
fn t06_project_profile_overrides_user_profile()
{
  let config_dir  = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "fast", Some( "user-model" ), None );
  let project_dir = tempfile::TempDir::new().expect( "project dir" );
  write_profile_yaml( project_dir.path(), ".clr.yaml", "fast", Some( "project-model" ), None );
  let home = isolated_home();

  let out = run_cli_in_dir(
    &[ "--profile", "fast", "--dry-run", "task" ],
    project_dir.path(),
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T06: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!( stdout.contains( "project-model" ), "T06: project profile must win. Got:\n{stdout}" );
  assert!( !stdout.contains( "user-model" ), "T06: user profile's model must not leak through. Got:\n{stdout}" );
}

// ── T07: unknown profile name -> exit 1, lists available profiles ────────────────

#[ test ]
fn t07_unknown_profile_exits_1_lists_available()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "fast", Some( "x" ), None );
  let home = isolated_home();

  let out = run_cli_with_env(
    &[ "--profile", "nope", "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 1, "T07: unknown profile must exit 1; stdout: {}", stdout_str( &out ) );
  let stderr = stderr_str( &out );
  assert!( stderr.contains( "nope" ), "T07: stderr must name the missing profile. Got:\n{stderr}" );
  assert!( stderr.contains( "fast" ), "T07: stderr must list the profile that does exist. Got:\n{stderr}" );
}

// ── T08: profile sets only effort -> model still falls through ──────────────────

#[ test ]
fn t08_partial_profile_model_falls_through_to_default()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "careful", None, Some( "max" ) );
  let home = isolated_home();

  let out = run_cli_with_env(
    &[ "--profile", "careful", "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T08: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( claude_runner_core::DEFAULT_MODEL ),
    "T08: profile without a model key must fall through to the built-in default. Got:\n{stdout}"
  );
  assert!( stdout.contains( "--effort" ) && stdout.contains( "max" ), "T08: profile's effort must still apply. Got:\n{stdout}" );
}

// ── T09: Provider Gate still suppresses a profile-sourced model ─────────────────

#[ test ]
fn t09_provider_gate_suppresses_profile_model()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_profile_yaml( config_dir.path(), "config.yaml", "fast", Some( "claude-haiku-4-5-20251001" ), None );
  let home = isolated_home();
  let claude_dir = home.path().join( ".claude" );
  std::fs::create_dir_all( &claude_dir ).expect( "create .claude dir" );
  std::fs::write(
    claude_dir.join( "settings.json" ),
    r#"{ "env" : { "ANTHROPIC_BASE_URL" : "https://api.moonshot.ai/anthropic", "ANTHROPIC_MODEL" : "kimi-k3" } }"#,
  ).expect( "write settings.json" );

  let out = run_cli_with_env(
    &[ "--profile", "fast", "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T09: must exit 0; stderr: {}", stderr_str( &out ) );
  assert!(
    !stdout_str( &out ).contains( "claude-haiku-4-5-20251001" ),
    "T09: a live seat env redirect must suppress a profile-sourced model exactly like the flat config tier (BUG-548). Got:\n{}",
    stdout_str( &out )
  );
}
