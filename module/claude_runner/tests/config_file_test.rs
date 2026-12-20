//! Integration tests for the config-file parameter tier (`~/.clr/config.toml` and
//! project-level `.clr.toml`) — the 4th of 5 CLI parameter precedence levels.
#![ cfg( unix ) ]
#![ cfg( feature = "enabled" ) ]
//!
//! Test spec: `docs/cli/config_param.md`; Test Matrix defined in TSK-204
//! (`task/claude_runner/completed/204_config_file_tier.md`).
//!
//! T01-T05 prove `Option<u32>` precedence (`max_sessions`) via real gate contention,
//! mirroring `concurrency_gate_test.rs`'s established pattern (`--dry-run` bypasses
//! the gate entirely and cannot observe this field). T06-T12 use the lighter
//! `--dry-run` / `--keep-claudecode` observation points available to `bool` and
//! `String` fields.
//!
//! # Test Case Index
//!
//! | ID  | Name                                                         | Category        |
//! |-----|---------------------------------------------------------------|-----------------|
//! | T01 | user config alone sets `max_sessions`                          | Precedence      |
//! | T02 | project `.clr.toml` overrides user config                     | Precedence      |
//! | T03 | CLI flag overrides config                                      | Precedence      |
//! | T04 | `--args-file` JSON overrides config                            | Precedence      |
//! | T05 | env var overrides config                                       | Precedence      |
//! | T06 | config-only bool field (`quiet`) applies                      | Bool Handling   |
//! | T07 | everything absent → hardcoded default, no error                | Bool Handling   |
//! | T08 | malformed TOML → exit 1, stderr names the file                 | Error Handling  |
//! | T09 | unknown key silently ignored; other keys still apply            | Forward Compat  |
//! | T10 | `CLR_CONFIG_DIR` redirects user-level discovery away from `HOME` | Test Injection  |
//! | T11 | project discovery unaffected when `CLR_CONFIG_DIR` is unset      | Test Injection  |
//! | T12 | `--dry-run` reflects a config-supplied value                    | Dry Run         |
//! | T13 | invalid `output_style` config value → exit 1                    | Error Handling  |
//! | T14 | invalid `journal` config value → exit 1                         | Error Handling  |
//! | T15 | invalid `summary_fields` config value → exit 1                  | Error Handling  |
//! | T16 | config-only `gate_poll_secs`/`gate_max_attempts` change real gate timing | Precedence |
//! | T17 | live seat env block suppresses config `model`/`fallback_model`           | Provider Gate |
//! | T18 | settings.json without `env.ANTHROPIC_MODEL` leaves config `model` effective | Provider Gate |
//! | T19 | CLI `--model` still wins on an env-pinned seat                           | Provider Gate |
//! | T20 | `--trace` names the suppressed config model and the seat's pinned model  | Provider Gate |
//! | T21 | stale `provider` pin alone no longer suppresses (MRE BUG-548)            | Provider Gate |
//! | T22 | live seat env block withholds the built-in default model too             | Provider Gate |
//! | T23 | `HOME` unset or empty, no `CLR_CONFIG_DIR` → no user tier (cwd `.clr/` not read) | Test Injection |
//! | T24 | live seat env block doesn't gate `isolated`'s config `model`             | Provider Gate |
//! | T25 | `--no-project-config` / `CLR_NO_PROJECT_CONFIG` skip the project `.clr.toml` (BUG-595) | Test Injection |

mod cli_binary_test_helpers;
use cli_binary_test_helpers::
{
  exit_code, fake_claude_binary_dir, fake_claude_dir, make_proc_dir,
  run_cli_in_dir, run_cli_with_env, spawn_print_claude, spawn_print_claude_for,
  stderr_str, stdout_str, wait_bounded,
};
use claude_runner_core::DEFAULT_MODEL;
use std::process::Command;

/// Write `content` to `<dir>/config.toml`.
fn write_config_file( dir : &std::path::Path, content : &str )
{
  std::fs::write( dir.join( "config.toml" ), content ).expect( "write config.toml" );
}

/// Write `<home>/.claude/settings.json` with raw JSON `content` — the live seat-state
/// artifact the Provider Gate reads (`docs/cli/config_param.md § Provider Gate`).
fn write_seat_settings( home : &std::path::Path, content : &str )
{
  let dir = home.join( ".claude" );
  std::fs::create_dir_all( &dir ).expect( "create .claude dir" );
  std::fs::write( dir.join( "settings.json" ), content ).expect( "write settings.json" );
}

/// A Feature-071-shaped redirect seat env block, as `clp .account.use` writes it
/// when activating a redirect (kimi) account.
const KIMI_SEAT_ENV : &str =
  r#"{ "env" : { "ANTHROPIC_BASE_URL" : "https://api.moonshot.ai/anthropic", "ANTHROPIC_MODEL" : "kimi-k3" } }"#;

// ── T01: user-level config.toml alone sets max_sessions ─────────────────────────

/// T01: `~/.clr/config.toml` (redirected via `CLR_CONFIG_DIR`) sets `max_sessions = 5`;
/// no CLI flag, env var, or `--args-file`. Effective `max_sessions` must be 5 — proven
/// by placing exactly 5 print-mode occupiers (4 long-lived + 1 that self-exits after
/// 5s) and observing the gate report "5/5 sessions active" then release once the
/// short-lived occupier exits.
#[ test ]
fn t01_user_config_only_sets_max_sessions()
{
  let ( _occupier_dir, occupier_path ) = fake_claude_binary_dir();
  let mut long_lived : Vec< std::process::Child > =
    ( 0..4 ).map( |_| spawn_print_claude( &occupier_path ) ).collect();
  let mut short_lived = spawn_print_claude_for( &occupier_path, 5 );

  let mut pids : Vec< u32 > = long_lived.iter().map( std::process::Child::id ).collect();
  pids.push( short_lived.id() );
  let proc = make_proc_dir( &pids );

  let ( _script_dir, script_path ) = fake_claude_dir( "exit 0" );
  let gate_dir = tempfile::TempDir::new().expect( "gate dir" );
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "max_sessions = 5\n" );

  let bin = env!( "CARGO_BIN_EXE_clr" );
  let out = Command::new( bin )
    .args( [ "-p", "--journal", "off", "x" ] )
    .env( "PATH", &script_path )
    .env( "CLR_PROC_DIR", proc.path().to_str().expect( "proc dir UTF-8" ) )
    .env( "CLR_GATE_DIR", gate_dir.path() )
    .env( "CLR_GATE_POLL_SECS", "1" )
    .env( "CLR_CONFIG_DIR", config_dir.path() )
    .output()
    .expect( "invoke clr" );

  for child in &mut long_lived { let _ = child.kill(); let _ = child.wait(); }
  let _ = short_lived.kill();
  let _ = short_lived.wait();

  assert!(
    out.status.success(),
    "T01: exit must be 0 after gate releases. stderr: {}",
    String::from_utf8_lossy( &out.stderr )
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!(
    stderr.contains( "gate-wait  active=5/5" ),
    "T01: config-supplied max_sessions=5 must be effective. Got:\n{stderr}"
  );
}

// ── T02: project .clr.toml overrides user config.toml ────────────────────────────

/// T02: project `.clr.toml` (cwd) sets `max_sessions = 3`; user config (via
/// `CLR_CONFIG_DIR`) sets `max_sessions = 5`. Effective value must be 3 (project
/// wins) — proven with exactly 3 occupiers (2 long-lived + 1 short-lived).
#[ test ]
fn t02_project_config_overrides_user_config()
{
  let ( _occupier_dir, occupier_path ) = fake_claude_binary_dir();
  let mut long_lived : Vec< std::process::Child > =
    ( 0..2 ).map( |_| spawn_print_claude( &occupier_path ) ).collect();
  let mut short_lived = spawn_print_claude_for( &occupier_path, 5 );

  let mut pids : Vec< u32 > = long_lived.iter().map( std::process::Child::id ).collect();
  pids.push( short_lived.id() );
  let proc = make_proc_dir( &pids );

  let ( _script_dir, script_path ) = fake_claude_dir( "exit 0" );
  let gate_dir = tempfile::TempDir::new().expect( "gate dir" );
  let user_dir = tempfile::TempDir::new().expect( "user config dir" );
  write_config_file( user_dir.path(), "max_sessions = 5\n" );
  let project_dir = tempfile::TempDir::new().expect( "project dir" );
  std::fs::write( project_dir.path().join( ".clr.toml" ), "max_sessions = 3\n" )
    .expect( "write .clr.toml" );

  let bin = env!( "CARGO_BIN_EXE_clr" );
  let out = Command::new( bin )
    .args( [ "-p", "--journal", "off", "x" ] )
    .current_dir( project_dir.path() )
    .env( "PATH", &script_path )
    .env( "CLR_PROC_DIR", proc.path().to_str().expect( "proc dir UTF-8" ) )
    .env( "CLR_GATE_DIR", gate_dir.path() )
    .env( "CLR_GATE_POLL_SECS", "1" )
    .env( "CLR_CONFIG_DIR", user_dir.path() )
    .output()
    .expect( "invoke clr" );

  for child in &mut long_lived { let _ = child.kill(); let _ = child.wait(); }
  let _ = short_lived.kill();
  let _ = short_lived.wait();

  assert!(
    out.status.success(),
    "T02: exit must be 0 after gate releases. stderr: {}",
    String::from_utf8_lossy( &out.stderr )
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!(
    stderr.contains( "gate-wait  active=3/3" ),
    "T02: project .clr.toml (max_sessions=3) must override user config (max_sessions=5). Got:\n{stderr}"
  );
}

// ── T03: CLI flag overrides config ───────────────────────────────────────────────

/// T03: `--max-sessions 7` on the CLI, config sets `max_sessions = 5`. Effective
/// value must be 7 (CLI wins over every lower tier) — proven with 7 occupiers
/// (6 long-lived + 1 short-lived).
#[ test ]
fn t03_cli_overrides_config_max_sessions()
{
  let ( _occupier_dir, occupier_path ) = fake_claude_binary_dir();
  let mut long_lived : Vec< std::process::Child > =
    ( 0..6 ).map( |_| spawn_print_claude( &occupier_path ) ).collect();
  let mut short_lived = spawn_print_claude_for( &occupier_path, 5 );

  let mut pids : Vec< u32 > = long_lived.iter().map( std::process::Child::id ).collect();
  pids.push( short_lived.id() );
  let proc = make_proc_dir( &pids );

  let ( _script_dir, script_path ) = fake_claude_dir( "exit 0" );
  let gate_dir = tempfile::TempDir::new().expect( "gate dir" );
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "max_sessions = 5\n" );

  let bin = env!( "CARGO_BIN_EXE_clr" );
  let out = Command::new( bin )
    .args( [ "-p", "--max-sessions", "7", "--journal", "off", "x" ] )
    .env( "PATH", &script_path )
    .env( "CLR_PROC_DIR", proc.path().to_str().expect( "proc dir UTF-8" ) )
    .env( "CLR_GATE_DIR", gate_dir.path() )
    .env( "CLR_GATE_POLL_SECS", "1" )
    .env( "CLR_CONFIG_DIR", config_dir.path() )
    .output()
    .expect( "invoke clr" );

  for child in &mut long_lived { let _ = child.kill(); let _ = child.wait(); }
  let _ = short_lived.kill();
  let _ = short_lived.wait();

  assert!(
    out.status.success(),
    "T03: exit must be 0 after gate releases. stderr: {}",
    String::from_utf8_lossy( &out.stderr )
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!(
    stderr.contains( "gate-wait  active=7/7" ),
    "T03: CLI --max-sessions 7 must override config (max_sessions=5). Got:\n{stderr}"
  );
}

// ── T04: --args-file JSON overrides config ───────────────────────────────────────

/// T04: `--args-file` JSON supplies `{"max-sessions": 9}`, config sets
/// `max_sessions = 5`. Effective value must be 9 — proven with 9 occupiers
/// (8 long-lived + 1 short-lived).
#[ test ]
fn t04_args_file_json_overrides_config_max_sessions()
{
  let ( _occupier_dir, occupier_path ) = fake_claude_binary_dir();
  let mut long_lived : Vec< std::process::Child > =
    ( 0..8 ).map( |_| spawn_print_claude( &occupier_path ) ).collect();
  let mut short_lived = spawn_print_claude_for( &occupier_path, 5 );

  let mut pids : Vec< u32 > = long_lived.iter().map( std::process::Child::id ).collect();
  pids.push( short_lived.id() );
  let proc = make_proc_dir( &pids );

  let ( _script_dir, script_path ) = fake_claude_dir( "exit 0" );
  let gate_dir = tempfile::TempDir::new().expect( "gate dir" );
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "max_sessions = 5\n" );
  let args_dir = tempfile::TempDir::new().expect( "args dir" );
  let args_path = args_dir.path().join( "args.json" );
  std::fs::write( &args_path, r#"{"max-sessions": 9}"# ).expect( "write args-file" );

  let bin = env!( "CARGO_BIN_EXE_clr" );
  let out = Command::new( bin )
    .args( [ "-p", "--args-file", args_path.to_str().expect( "args path UTF-8" ), "--journal", "off", "x" ] )
    .env( "PATH", &script_path )
    .env( "CLR_PROC_DIR", proc.path().to_str().expect( "proc dir UTF-8" ) )
    .env( "CLR_GATE_DIR", gate_dir.path() )
    .env( "CLR_GATE_POLL_SECS", "1" )
    .env( "CLR_CONFIG_DIR", config_dir.path() )
    .output()
    .expect( "invoke clr" );

  for child in &mut long_lived { let _ = child.kill(); let _ = child.wait(); }
  let _ = short_lived.kill();
  let _ = short_lived.wait();

  assert!(
    out.status.success(),
    "T04: exit must be 0 after gate releases. stderr: {}",
    String::from_utf8_lossy( &out.stderr )
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!(
    stderr.contains( "gate-wait  active=9/9" ),
    "T04: --args-file JSON (max-sessions=9) must override config (max_sessions=5). Got:\n{stderr}"
  );
}

// ── T05: env var overrides config ────────────────────────────────────────────────

/// T05: `CLR_MAX_SESSIONS=2` env var, config sets `max_sessions = 5`. Effective
/// value must be 2 — proven with 2 occupiers (1 long-lived + 1 short-lived).
#[ test ]
fn t05_env_var_overrides_config_max_sessions()
{
  let ( _occupier_dir, occupier_path ) = fake_claude_binary_dir();
  let mut long_lived : Vec< std::process::Child > =
    ( 0..1 ).map( |_| spawn_print_claude( &occupier_path ) ).collect();
  let mut short_lived = spawn_print_claude_for( &occupier_path, 5 );

  let mut pids : Vec< u32 > = long_lived.iter().map( std::process::Child::id ).collect();
  pids.push( short_lived.id() );
  let proc = make_proc_dir( &pids );

  let ( _script_dir, script_path ) = fake_claude_dir( "exit 0" );
  let gate_dir = tempfile::TempDir::new().expect( "gate dir" );
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "max_sessions = 5\n" );

  let bin = env!( "CARGO_BIN_EXE_clr" );
  let out = Command::new( bin )
    .args( [ "-p", "--journal", "off", "x" ] )
    .env( "PATH", &script_path )
    .env( "CLR_PROC_DIR", proc.path().to_str().expect( "proc dir UTF-8" ) )
    .env( "CLR_GATE_DIR", gate_dir.path() )
    .env( "CLR_GATE_POLL_SECS", "1" )
    .env( "CLR_CONFIG_DIR", config_dir.path() )
    .env( "CLR_MAX_SESSIONS", "2" )
    .output()
    .expect( "invoke clr" );

  for child in &mut long_lived { let _ = child.kill(); let _ = child.wait(); }
  let _ = short_lived.kill();
  let _ = short_lived.wait();

  assert!(
    out.status.success(),
    "T05: exit must be 0 after gate releases. stderr: {}",
    String::from_utf8_lossy( &out.stderr )
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!(
    stderr.contains( "gate-wait  active=2/2" ),
    "T05: CLR_MAX_SESSIONS=2 env var must override config (max_sessions=5). Got:\n{stderr}"
  );
}

// ── T06: config-only bool field (quiet) applies ──────────────────────────────────

/// T06: config `quiet = true`, no CLI/env → effective `quiet` = true. Observed via
/// the existing `--keep-claudecode` + `CLAUDECODE` nested-agent warning (BUG-248),
/// which is gated on `!cli.quiet` and fires before the `--dry-run` exit — no gate
/// contention needed for a bool field. `quiet = true` must suppress the warning.
#[ test ]
fn t06_config_only_bool_field_quiet_applies()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "quiet = true\n" );

  let out = run_cli_with_env(
    &[ "--keep-claudecode", "--dry-run", "task" ],
    &[ ( "CLAUDECODE", "1" ), ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ) ],
  );
  assert_eq!( exit_code( &out ), 0, "T06: dry-run must exit 0; stderr: {}", stderr_str( &out ) );
  let stderr = stderr_str( &out );
  assert!(
    !stderr.contains( "nested-agent mode" ),
    "T06: config quiet=true must suppress the --keep-claudecode warning. Got:\n{stderr}"
  );
}

// ── T07: everything absent → hardcoded default, no error ────────────────────────

/// T07: no CLI `--quiet`, no `CLR_QUIET`, no config file present at the
/// `CLR_CONFIG_DIR`-redirected location → effective `quiet` = false (hardcoded
/// default). The `--keep-claudecode` warning must still appear (`!quiet` gates it),
/// and there must be no error exit.
#[ test ]
fn t07_all_absent_bool_field_defaults_false_no_error()
{
  let config_dir = tempfile::TempDir::new().expect( "empty config dir" );
  let out = run_cli_with_env(
    &[ "--keep-claudecode", "--dry-run", "task" ],
    &[ ( "CLAUDECODE", "1" ), ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ) ],
  );
  assert_eq!( exit_code( &out ), 0, "T07: must exit 0 with no config file present; stderr: {}", stderr_str( &out ) );
  let stderr = stderr_str( &out );
  assert!(
    stderr.contains( "nested-agent mode" ),
    "T07: quiet must default to false (warning must appear) when no config/env/CLI set it. Got:\n{stderr}"
  );
}

// ── T08: malformed TOML → exit 1, stderr names the file ─────────────────────────

/// T08 (AF3): genuinely invalid TOML syntax (unclosed bracket, not just a type
/// mismatch) in `~/.clr/config.toml` (via `CLR_CONFIG_DIR`) → `clr` exits 1;
/// stderr names the offending file path.
#[ test ]
fn t08_malformed_toml_exits_1_names_file()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "max_sessions = [1, 2\n" );

  let out = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[ ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ) ],
  );
  assert_eq!(
    exit_code( &out ), 1,
    "T08: malformed TOML must exit 1; got {}; stderr: {}", exit_code( &out ), stderr_str( &out )
  );
  let stderr = stderr_str( &out );
  let config_path = config_dir.path().join( "config.toml" );
  assert!(
    stderr.contains( config_path.to_str().expect( "utf8" ) ),
    "T08: stderr must name the offending config file. Got:\n{stderr}"
  );
}

// ── T09: unknown key silently ignored; other keys still apply ───────────────────

/// T09: `.clr.toml` with an unrecognized key `foo = "bar"` alongside a recognized
/// key (`quiet = true`) → the unknown key is silently ignored; the recognized key
/// still applies (observed via the same `--keep-claudecode` warning-suppression
/// proxy as T06), and there is no error exit.
#[ test ]
fn t09_unknown_key_silently_ignored_others_apply()
{
  let project_dir = tempfile::TempDir::new().expect( "project dir" );
  std::fs::write(
    project_dir.path().join( ".clr.toml" ),
    "foo = \"bar\"\nquiet = true\n",
  ).expect( "write .clr.toml" );
  let empty_user_dir = tempfile::TempDir::new().expect( "empty user config dir" );

  let out = run_cli_in_dir(
    &[ "--keep-claudecode", "--dry-run", "task" ],
    project_dir.path(),
    &[ ( "CLAUDECODE", "1" ), ( "CLR_CONFIG_DIR", empty_user_dir.path().to_str().expect( "utf8" ) ) ],
  );
  assert_eq!( exit_code( &out ), 0, "T09: unknown key must not cause an error; stderr: {}", stderr_str( &out ) );
  let stderr = stderr_str( &out );
  assert!(
    !stderr.contains( "nested-agent mode" ),
    "T09: recognized key (quiet=true) in the same file must still apply. Got:\n{stderr}"
  );
}

// ── T10: CLR_CONFIG_DIR redirects user-level discovery ───────────────────────────

/// T10: `CLR_CONFIG_DIR` set to a tempdir containing `config.toml` with
/// `model = "claude-opus-4-8"`, and `HOME` set to a tempdir whose `.clr/config.toml`
/// says `model = "claude-haiku-4-5"` → the effective value comes from the redirected
/// location. Five more runs keep that `HOME` and point the override at directories whose
/// `config.toml` sets `effort` but no `model`, is missing, is empty or holds only a comment,
/// then at a directory that doesn't exist. `HOME`'s model applies in none of the six, so a
/// `run` that reads it first, or falls back to it in any of these cases, fails here. With no
/// `.claude/` in the temp `HOME`, the Provider Gate sees an anthropic seat and doesn't withhold
/// the config model. Observed via `--dry-run`'s printed `--model` and `--effort` values.
#[ test ]
fn t10_clr_config_dir_redirects_user_level_discovery()
{
  let config_dir = tempfile::TempDir::new().expect( "redirected config dir" );
  write_config_file( config_dir.path(), "model = \"claude-opus-4-8\"\n" );
  let home = tempfile::TempDir::new().expect( "home dir" );
  std::fs::create_dir( home.path().join( ".clr" ) ).expect( "create HOME/.clr" );
  write_config_file( &home.path().join( ".clr" ), "model = \"claude-haiku-4-5\"\n" );

  let out = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T10: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( "claude-opus-4-8" ),
    "T10: CLR_CONFIG_DIR-redirected config must be effective. Got:\n{stdout}"
  );
  assert!(
    !stdout.contains( "claude-haiku-4-5" ),
    "T10: HOME's config.toml must not win over CLR_CONFIG_DIR's. Got:\n{stdout}"
  );

  // Same HOME, override whose config.toml sets `effort` but no `model`: `--effort high` shows
  // the override's file is read, and HOME's model must not fill the gap below it.
  let effort_dir = tempfile::TempDir::new().expect( "effort-only config dir" );
  write_config_file( effort_dir.path(), "effort = \"high\"\n" );
  let out_effort = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[
      ( "CLR_CONFIG_DIR", effort_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!(
    exit_code( &out_effort ), 0,
    "T10: second run must exit 0; stderr: {}", stderr_str( &out_effort )
  );
  let stdout_effort = stdout_str( &out_effort );
  assert!(
    stdout_effort.contains( "--effort high" ),
    "T10: the override's config.toml must be read. Got:\n{stdout_effort}"
  );
  assert!(
    !stdout_effort.contains( "claude-haiku-4-5" ),
    "T10: HOME's model must not fill in for an override file without one. Got:\n{stdout_effort}"
  );
  assert!(
    stdout_effort.contains( &format!( "--model {DEFAULT_MODEL}" ) ),
    "T10: an override file without `model` leaves the built-in default. Got:\n{stdout_effort}"
  );

  // Same HOME, override naming a directory with no config.toml, then ones whose config.toml is
  // empty or holds only a comment, then a directory that doesn't exist: none gives a `model`,
  // so each run shows the built-in default only if it doesn't read HOME's file.
  let no_file_dir = tempfile::TempDir::new().expect( "config dir without config.toml" );
  let blank_dir = tempfile::TempDir::new().expect( "empty config.toml dir" );
  write_config_file( blank_dir.path(), "" );
  let comment_dir = tempfile::TempDir::new().expect( "comment-only config.toml dir" );
  write_config_file( comment_dir.path(), "# no keys yet\n" );
  let missing_dir = blank_dir.path().join( "missing" );
  for ( case, dir ) in
  [
    ( "an override directory with no config.toml", no_file_dir.path() ),
    ( "an empty override config.toml", blank_dir.path() ),
    ( "an override config.toml with only a comment", comment_dir.path() ),
    ( "an override directory that doesn't exist", missing_dir.as_path() ),
  ]
  {
    let out_case = run_cli_with_env(
      &[ "--dry-run", "task" ],
      &[
        ( "CLR_CONFIG_DIR", dir.to_str().expect( "utf8" ) ),
        ( "HOME", home.path().to_str().expect( "utf8" ) ),
      ],
    );
    assert_eq!(
      exit_code( &out_case ), 0,
      "T10 ({case}): must exit 0; stderr: {}", stderr_str( &out_case )
    );
    let stdout_case = stdout_str( &out_case );
    assert!(
      !stdout_case.contains( "claude-haiku-4-5" ),
      "T10 ({case}): HOME's model must not apply. Got:\n{stdout_case}"
    );
    assert!(
      stdout_case.contains( &format!( "--model {DEFAULT_MODEL}" ) ),
      "T10 ({case}): the built-in default applies. Got:\n{stdout_case}"
    );
  }
}

// ── T11: project discovery unaffected when CLR_CONFIG_DIR is unset ──────────────

/// T11: `.clr.toml` present in cwd, `CLR_CONFIG_DIR` unset → project-level
/// discovery is unaffected; the project file's `model` value still applies.
#[ test ]
fn t11_project_discovery_unaffected_by_clr_config_dir_absence()
{
  let project_dir = tempfile::TempDir::new().expect( "project dir" );
  std::fs::write(
    project_dir.path().join( ".clr.toml" ),
    "model = \"claude-opus-4-8\"\n",
  ).expect( "write .clr.toml" );

  let out = run_cli_in_dir( &[ "--dry-run", "task" ], project_dir.path(), &[] );
  assert_eq!( exit_code( &out ), 0, "T11: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( "claude-opus-4-8" ),
    "T11: project .clr.toml discovery must work even when CLR_CONFIG_DIR is unset. Got:\n{stdout}"
  );
}

// ── T12: --dry-run reflects a config-supplied value ──────────────────────────────

/// T12: config `model = "claude-opus-4-8"`, `clr run --dry-run "hi"` → the printed
/// command preview includes the config-resolved model, with no dry-run-specific
/// code required (a direct consequence of `apply_config_defaults()` running before
/// `handle_dry_run()`, mirroring how env var resolution already works) — and not the
/// level-5 built-in default, which the config tier outranks.
#[ test ]
fn t12_dry_run_reflects_config_supplied_model()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "model = \"claude-opus-4-8\"\n" );
  // Empty HOME = anthropic seat: the Provider Gate must not interfere here even
  // when the developer's real seat happens to carry a live env block.
  let home = tempfile::TempDir::new().expect( "home dir" );

  let out = run_cli_with_env(
    &[ "--dry-run", "hi" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T12: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( "claude-opus-4-8" ),
    "T12: dry-run preview must reflect config-supplied model. Got:\n{stdout}"
  );
  assert!(
    !stdout.contains( DEFAULT_MODEL ),
    "T12: config-supplied model must win over the built-in default. Got:\n{stdout}"
  );
}

// ── T13: invalid output_style config value → exit 1 ─────────────────────────────

/// T13: config `output_style = "bogus"` → `clr` exits 1; stderr names the invalid
/// value — `apply_config_defaults` must validate exactly as `apply_env_vars`
/// already validates `CLR_OUTPUT_STYLE` (adversarial review found config previously
/// accepted any string silently).
#[ test ]
fn t13_invalid_output_style_config_value_exits_1()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "output_style = \"bogus\"\n" );

  let out = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[ ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ) ],
  );
  assert_eq!(
    exit_code( &out ), 1,
    "T13: invalid output_style must exit 1; got {}; stderr: {}", exit_code( &out ), stderr_str( &out )
  );
  let stderr = stderr_str( &out );
  assert!(
    stderr.contains( "output_style" ) && stderr.contains( "bogus" ),
    "T13: stderr must name the invalid output_style value. Got:\n{stderr}"
  );
}

// ── T14: invalid journal config value → exit 1 ───────────────────────────────────

/// T14: config `journal = "bogus"` → `clr` exits 1; stderr names the invalid value —
/// same validation gap/fix as T13, applied to `CLR_JOURNAL`'s config-tier equivalent.
#[ test ]
fn t14_invalid_journal_config_value_exits_1()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "journal = \"bogus\"\n" );

  let out = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[ ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ) ],
  );
  assert_eq!(
    exit_code( &out ), 1,
    "T14: invalid journal must exit 1; got {}; stderr: {}", exit_code( &out ), stderr_str( &out )
  );
  let stderr = stderr_str( &out );
  assert!(
    stderr.contains( "journal" ) && stderr.contains( "bogus" ),
    "T14: stderr must name the invalid journal value. Got:\n{stderr}"
  );
}

// ── T15: invalid summary_fields config value → exit 1 ───────────────────────────

/// T15: config `summary_fields = "bogus"` → `clr` exits 1; stderr names the invalid
/// value — delegates to `summary::resolve_fields`, the same validator the CLI flag
/// and env var tiers already use.
#[ test ]
fn t15_invalid_summary_fields_config_value_exits_1()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "summary_fields = \"bogus\"\n" );

  let out = run_cli_with_env(
    &[ "--dry-run", "task" ],
    &[ ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ) ],
  );
  assert_eq!(
    exit_code( &out ), 1,
    "T15: invalid summary_fields must exit 1; got {}; stderr: {}", exit_code( &out ), stderr_str( &out )
  );
  let stderr = stderr_str( &out );
  assert!(
    stderr.contains( "summary_fields" ) && stderr.contains( "bogus" ),
    "T15: stderr must name the invalid summary_fields value. Got:\n{stderr}"
  );
}

// ── T16: gate_poll_secs/gate_max_attempts config.toml keys change real gate timing ──

/// T16 (hardening fix 3, config-file tier): `~/.clr/config.toml` (redirected via
/// `CLR_CONFIG_DIR`) sets `gate_poll_secs = 1` and `gate_max_attempts = 2`; no CLI
/// flag, env var, or `--args-file`. Effective values must actually change gate
/// timing — proven by forcing gate exhaustion (1 permanent occupier,
/// `--max-sessions 1`, `--retry-override 0`) and asserting it completes within a
/// bounded 10s deadline instead of the production 1000-attempt x 30s default
/// (~8.3h), mirroring `concurrency_gate_test.rs`'s T09 pattern for the
/// config-file tier.
#[ test ]
fn t16_config_only_sets_gate_poll_secs_and_max_attempts()
{
  let ( _occupier_dir, occupier_path ) = fake_claude_binary_dir();
  let mut occupier = spawn_print_claude_for( &occupier_path, 60 );
  let proc = make_proc_dir( &[ occupier.id() ] );

  let ( _script_dir, script_path ) = fake_claude_dir( "exit 0" );
  let gate_dir = tempfile::TempDir::new().expect( "gate dir" );
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "gate_poll_secs = 1\ngate_max_attempts = 2\n" );

  let bin = env!( "CARGO_BIN_EXE_clr" );
  let mut child = Command::new( bin )
    .args( [ "-p", "--max-sessions", "1", "--retry-override", "0", "--journal", "off", "x" ] )
    .env( "PATH", &script_path )
    .env( "CLR_PROC_DIR", proc.path().to_str().expect( "proc dir UTF-8" ) )
    .env( "CLR_GATE_DIR", gate_dir.path() )
    .env( "CLR_CONFIG_DIR", config_dir.path() )
    .stdout( std::process::Stdio::null() )
    .stderr( std::process::Stdio::piped() )
    .spawn()
    .expect( "spawn clr" );

  let deadline = std::time::Instant::now() + core::time::Duration::from_secs( 10 );
  let exited = wait_bounded( &mut child, deadline );
  if exited.is_none() { let _ = child.kill(); }
  let out = child.wait_with_output().expect( "reap clr" );

  let _ = occupier.kill();
  let _ = occupier.wait();

  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!(
    exited.is_some(),
    "T16: gate must exhaust within 10s when config supplies both overrides \
     (2 attempts x 1s poll) — still running means config values are not \
     taking effect. stderr:\n{stderr}"
  );
  assert_eq!(
    exited.and_then( |s| s.code() ), Some( 1 ),
    "T16: exit must be 1 once the gate exhausts. stderr: {stderr}"
  );
  assert!(
    stderr.contains(
      "Error: [Runner] session gate timed out — 1 print sessions, max-sessions=1 — retries exhausted (exit 1)"
    ),
    "T16: exact exhaustion message required. Got:\n{stderr}"
  );
}

// ── T17: live seat env block suppresses config-tier model keys ────────────────────

/// T17: `HOME/.claude/settings.json` carries a Feature-071 env block pinning
/// `ANTHROPIC_MODEL=kimi-k3`; user config sets `model` and `fallback_model` (no
/// `provider` key — the live block alone must trigger the gate). The dry-run preview
/// must contain neither `--model` nor `--fallback-model` — a config-tier model would
/// be promoted to an explicit `--model` flag silently overriding the seat binding on
/// every launch (`docs/cli/config_param.md § Provider Gate`). This is also the
/// BUG-536-resurfacing desync direction of BUG-548: redirect seat active but no
/// standing pin — the old pin-keyed gate would not have suppressed here.
#[ test ]
fn t17_seat_env_block_suppresses_config_model()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  // Not `DEFAULT_MODEL`, so a leaked config value and a leaked default stay distinguishable.
  write_config_file(
    config_dir.path(),
    "model = \"claude-opus-5-5\"\nfallback_model = \"claude-opus-4-8\"\n",
  );
  let home = tempfile::TempDir::new().expect( "home dir" );
  write_seat_settings( home.path(), KIMI_SEAT_ENV );

  let out = run_cli_with_env(
    &[ "--dry-run", "hi" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T17: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    !stdout.contains( "--model" ) && !stdout.contains( "claude-opus-5-5" ),
    "T17: config model must be suppressed while the seat env block is live. Got:\n{stdout}"
  );
  assert!(
    !stdout.contains( "--fallback-model" ) && !stdout.contains( "claude-opus-4-8" ),
    "T17: config fallback_model must be suppressed while the seat env block is live. Got:\n{stdout}"
  );
}

// ── T18: settings.json without ANTHROPIC_MODEL leaves config model effective ──────

/// T18: a settings.json that does NOT pin `env.ANTHROPIC_MODEL` must not trigger
/// suppression — config `model` applies exactly as with no settings.json at all
/// (which T12 pins). Two sub-cases: (a) settings.json present with unrelated keys
/// and no `env` block; (b) an `env` block present but without `ANTHROPIC_MODEL`.
#[ test ]
fn t18_settings_without_model_pin_leaves_config_model_effective()
{
  for ( label, settings ) in
  [
    ( "no env block", r#"{ "permissions" : { "allow" : [] } }"# ),
    ( "env block without ANTHROPIC_MODEL", r#"{ "env" : { "ANTHROPIC_BASE_URL" : "https://api.moonshot.ai/anthropic" } }"# ),
  ]
  {
    let config_dir = tempfile::TempDir::new().expect( "config dir" );
    // Not `DEFAULT_MODEL`: the default lands in the preview even when the config `model` is ignored.
    write_config_file( config_dir.path(), "model = \"claude-opus-5-5\"\n" );
    let home = tempfile::TempDir::new().expect( "home dir" );
    write_seat_settings( home.path(), settings );

    let out = run_cli_with_env(
      &[ "--dry-run", "hi" ],
      &[
        ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
        ( "HOME", home.path().to_str().expect( "utf8" ) ),
      ],
    );
    assert_eq!( exit_code( &out ), 0, "T18 ({label}): must exit 0; stderr: {}", stderr_str( &out ) );
    let stdout = stdout_str( &out );
    assert!(
      stdout.contains( "--model claude-opus-5-5" ),
      "T18 ({label}): settings.json without an ANTHROPIC_MODEL pin must not suppress config model. Got:\n{stdout}"
    );
  }
}

// ── T19: CLI --model still wins on an env-pinned seat ─────────────────────────────

/// T19: seat env block pins `ANTHROPIC_MODEL=kimi-k3`, config sets
/// `model = "claude-sonnet-5"`, but the CLI passes `--model claude-opus-4-8`. The
/// explicit flag is user intent — it must survive the Provider Gate (only the config
/// tier is suppressed, never levels 1-3).
#[ test ]
fn t19_cli_model_wins_over_provider_gate()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  write_config_file( config_dir.path(), "model = \"claude-sonnet-5\"\n" );
  let home = tempfile::TempDir::new().expect( "home dir" );
  write_seat_settings( home.path(), KIMI_SEAT_ENV );

  let out = run_cli_with_env(
    &[ "--model", "claude-opus-4-8", "--dry-run", "hi" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T19: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( "--model" ) && stdout.contains( "claude-opus-4-8" ),
    "T19: explicit CLI --model must survive the provider gate. Got:\n{stdout}"
  );
  assert!(
    !stdout.contains( "claude-sonnet-5" ),
    "T19: the suppressed config model must not leak into the command. Got:\n{stdout}"
  );
}

// ── T20: --trace names the suppressed config model and the seat's pinned model ────

/// T20: same setup as T17 plus `--trace` — stderr must carry one suppression note
/// per ignored key, naming both the config value and the live `ANTHROPIC_MODEL` the
/// seat is pinned to, so a `clr --trace` user can see why the config model vanished
/// and what the seat actually routes to.
#[ test ]
fn t20_trace_names_suppressed_config_model()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  // Not `DEFAULT_MODEL`, so a note naming the default instead of the config value fails.
  write_config_file(
    config_dir.path(),
    "model = \"claude-opus-5-5\"\nfallback_model = \"claude-opus-4-8\"\n",
  );
  let home = tempfile::TempDir::new().expect( "home dir" );
  write_seat_settings( home.path(), KIMI_SEAT_ENV );

  let out = run_cli_with_env(
    &[ "--trace", "--dry-run", "hi" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T20: must exit 0; stderr: {}", stderr_str( &out ) );
  let stderr = stderr_str( &out );
  assert!(
    stderr.contains( "config model 'claude-opus-5-5' ignored (seat env pins ANTHROPIC_MODEL=kimi-k3)" ),
    "T20: trace must name the suppressed model and the seat's pinned model. Got:\n{stderr}"
  );
  assert!(
    stderr.contains( "config fallback_model 'claude-opus-4-8' ignored (seat env pins ANTHROPIC_MODEL=kimi-k3)" ),
    "T20: trace must name the suppressed fallback_model too. Got:\n{stderr}"
  );
}

// ── T21: stale provider pin alone no longer suppresses (MRE BUG-548) ──────────────

/// T21: MRE for BUG-548 — the user's incident direction. Config carries a stale
/// `provider = "kimi"` pin AND a config `model`, but the seat has switched
/// back to anthropic (settings.json absent — `clp .account.use <anthropic>` removed
/// the env block per Feature 071). The config model MUST apply: the seat routes to
/// api.anthropic.com and nothing would be overridden.
///
/// ## Root Cause
/// The BUG-536 Provider Gate keyed `non_anthropic_seat` on the standing `provider`
/// pin in `~/.clr/config.toml` — written only by `clp .provider.select` and reset by
/// no switch-back path (`clp .account.use <anthropic>` clears the env block but never
/// touches the pin). After a kimi→anthropic switch the stale pin kept suppressing the
/// config model on a fully-anthropic seat: `clr --trace` printed
/// `config model 'claude-sonnet-5' ignored (provider: kimi)` while no kimi routing
/// existed anywhere.
///
/// ## Why Not Caught
/// T17-T20 constructed the pin and asserted suppression — they tested the predicate's
/// input, not the property it stood for. No test constructed the two desync states
/// (stale pin + anthropic seat; live env block + no pin), because the pin was assumed
/// to track the seat. It tracks standing intent, which survives switch-backs.
///
/// ## Fix Applied
/// `apply_config_defaults` now derives `non_anthropic_seat` from the live per-launch
/// routing state — `seat_env_model()` reads `env.ANTHROPIC_MODEL` from
/// `$HOME/.claude/settings.json`, the artifact the child actually inherits and the one
/// Feature 071 maintains transactionally on every switch. The `provider` config key is
/// no longer read by clr at all (unknown-key forward compat absorbs existing files).
///
/// ## Prevention
/// When a gate protects a per-launch property ("would this flag shadow the child's
/// env?"), its predicate must read the same artifact the child inherits — never a
/// standing config value that merely correlates with it. Standing intent and live
/// state need separate carriers; test both desync directions whenever a predicate is
/// derived from a proxy.
///
/// ## Pitfall
/// Do not "fix" this by having switch-back paths reset the pin: `clp .provider.select`
/// is the pin's sole writer by Feature 072 design (standing user intent), and adding
/// writers reintroduces the desync from the other side. The pin remains meaningful to
/// clp (rotation scoping); clr just must not route on it.
#[ doc = "bug_reproducer(BUG-548)" ]
#[ test ]
fn t21_mre_bug548_stale_provider_pin_does_not_suppress_on_anthropic_seat()
{
  let config_dir = tempfile::TempDir::new().expect( "config dir" );
  // Not `DEFAULT_MODEL`: the default lands in the preview even when the config `model` is ignored.
  write_config_file(
    config_dir.path(),
    "provider = \"kimi\"\nmodel = \"claude-opus-5-5\"\nfallback_model = \"claude-opus-4-8\"\n",
  );
  // Anthropic seat: HOME has no .claude/settings.json at all — exactly the state
  // `clp .account.use <anthropic>` leaves behind after removing the env block.
  let home = tempfile::TempDir::new().expect( "home dir" );

  let out = run_cli_with_env(
    &[ "--trace", "--dry-run", "hi" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T21: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( "--model claude-opus-5-5" ),
    "T21: config model must apply on an anthropic seat despite a stale provider pin. Got:\n{stdout}"
  );
  assert!(
    stdout.contains( "--fallback-model" ) && stdout.contains( "claude-opus-4-8" ),
    "T21: config fallback_model must apply too. Got:\n{stdout}"
  );
  let stderr = stderr_str( &out );
  assert!(
    !stderr.contains( "ignored" ),
    "T21: no suppression trace may fire on an anthropic seat. Got:\n{stderr}"
  );
}

// ── T22: live seat env block withholds the built-in default model too ─────────────

/// T22: `HOME/.claude/settings.json` pins `ANTHROPIC_MODEL=kimi-k3` and no config
/// file sets `model` anywhere. The level-5 built-in default (`DEFAULT_MODEL`) must be
/// withheld exactly like a config-tier model: emitting it as `--model` would be the
/// same silent override of the seat binding the Provider Gate exists to prevent
/// (`docs/cli/config_param.md § Provider Gate`).
#[ test ]
fn t22_seat_env_block_withholds_builtin_default_model()
{
  let config_dir = tempfile::TempDir::new().expect( "empty config dir" );
  let home = tempfile::TempDir::new().expect( "home dir" );
  write_seat_settings( home.path(), KIMI_SEAT_ENV );

  let out = run_cli_with_env(
    &[ "--dry-run", "hi" ],
    &[
      ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
      ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ],
  );
  assert_eq!( exit_code( &out ), 0, "T22: must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( " claude " ),
    "T22: sanity — the preview must show the assembled claude command. Got:\n{stdout}"
  );
  assert!(
    !stdout.contains( "--model" ),
    "T22: the built-in default model must be withheld while the seat env block is live. Got:\n{stdout}"
  );
}

// ── T23: no HOME and no CLR_CONFIG_DIR → no user tier ───────────────────────────

/// T23: with `CLR_CONFIG_DIR` and `HOME` both unset there is no user tier, so a
/// `.clr/config.toml` under the cwd is not read and `--dry-run` shows the built-in
/// default. A second run sets `HOME` but leaves it empty, which counts as unset. The user
/// tier comes from `claude_runner_core::user_config_path()` (BUG-007), which returns no
/// path in either case. The `clr`-private resolver it replaced fell back to a
/// cwd-relative `.clr/`, so any directory's `.clr/config.toml` acted as the user tier
/// whenever `HOME` was missing or empty.
#[ test ]
fn t23_no_home_no_override_reads_no_user_tier()
{
  let cwd = tempfile::TempDir::new().expect( "cwd" );
  let stray_dir = cwd.path().join( ".clr" );
  std::fs::create_dir_all( &stray_dir ).expect( "create cwd .clr dir" );
  write_config_file( &stray_dir, "model = \"cwd-relative-model\"\n" );

  for ( case, home ) in [ ( "HOME unset", None ), ( "HOME empty", Some( "" ) ) ]
  {
    let mut cmd = Command::new( env!( "CARGO_BIN_EXE_clr" ) );
    cmd
      .args( [ "--dry-run", "hi" ] )
      .current_dir( cwd.path() )
      .env_remove( "CLR_CONFIG_DIR" )
      .env_remove( "CLR_MODEL" );
    match home
    {
      Some( value ) => { cmd.env( "HOME", value ); }
      None => { cmd.env_remove( "HOME" ); }
    }
    let out = cmd.output().expect( "invoke clr" );
    assert_eq!( exit_code( &out ), 0, "T23 ({case}): must exit 0; stderr: {}", stderr_str( &out ) );
    let stdout = stdout_str( &out );
    assert!(
      !stdout.contains( "cwd-relative-model" ),
      "T23 ({case}): with no CLR_CONFIG_DIR, a cwd `.clr/config.toml` must not act as the \
       user tier. Got:\n{stdout}"
    );
    assert!(
      stdout.contains( &format!( "--model {DEFAULT_MODEL}" ) ),
      "T23 ({case}): with no config tier the built-in default model applies. Got:\n{stdout}"
    );
  }
}

// ── T24: live seat env block doesn't gate `isolated`'s config model ────────────────

/// T24: `HOME/.claude/settings.json` pins `ANTHROPIC_MODEL=kimi-k3` and the cwd's
/// `.clr.toml` sets `model = "cfg-pinned-model"`. `clr isolated` resolves that model in
/// `resolve_isolated_default_model()`, outside `apply_config_defaults()`, so the Provider
/// Gate doesn't apply and its `--dry-run` preview still carries the model. `run` in the
/// same directory and environment withholds it, which shows the seat block is live
/// (`docs/cli/config_param.md § Provider Gate`). `isolated`'s subprocess gets its own temp
/// `HOME`, so the seat binding never reaches it.
#[ test ]
fn t24_seat_env_block_does_not_gate_isolated_config_model()
{
  let project = tempfile::TempDir::new().expect( "project dir" );
  std::fs::write( project.path().join( ".clr.toml" ), "model = \"cfg-pinned-model\"\n" )
    .expect( "write .clr.toml" );
  let home = tempfile::TempDir::new().expect( "home dir" );
  write_seat_settings( home.path(), KIMI_SEAT_ENV );
  // The helpers pass the parent environment through, so pin the override to a directory with
  // no `config.toml`: an inherited `CLR_CONFIG_DIR` can't add config of its own here.
  let config_dir = tempfile::TempDir::new().expect( "empty config dir" );
  let creds_dir = tempfile::TempDir::new().expect( "creds dir" );
  let creds = creds_dir.path().join( "creds.json" );
  std::fs::write( &creds, "{}" ).expect( "write creds" );
  let env =
  [
    ( "CLR_CONFIG_DIR", config_dir.path().to_str().expect( "utf8" ) ),
    ( "HOME", home.path().to_str().expect( "utf8" ) ),
  ];

  let out = run_cli_in_dir(
    &[ "isolated", "--creds", creds.to_str().expect( "utf8" ), "--dry-run", "msg" ],
    project.path(),
    &env,
  );
  assert_eq!( exit_code( &out ), 0, "T24: isolated must exit 0; stderr: {}", stderr_str( &out ) );
  let stdout = stdout_str( &out );
  assert!(
    stdout.contains( "--model cfg-pinned-model" ),
    "T24: a live seat env block must not withhold `isolated`'s config model. Got:\n{stdout}"
  );

  let out_run = run_cli_in_dir( &[ "--dry-run", "task" ], project.path(), &env );
  assert_eq!(
    exit_code( &out_run ), 0,
    "T24: run must exit 0; stderr: {}", stderr_str( &out_run )
  );
  let stdout_run = stdout_str( &out_run );
  assert!(
    stdout_run.contains( " claude " ) && !stdout_run.contains( "--model" ),
    "T24: sanity — `run` must withhold the model while the seat block is live. Got:\n{stdout_run}"
  );
}

// ── T25: --no-project-config / CLR_NO_PROJECT_CONFIG skip the project .clr.toml ───

/// T25: BUG-595 MRE. A project `.clr.toml` (cwd) sets `model = "model-chosen-by-the-clone"`;
/// the user `config.toml` (redirected via `CLR_CONFIG_DIR`) sets `model = "model-chosen-by-the-user"`.
/// Without the opt-out the project file still wins by default (control, mirrors T02);
/// `--no-project-config` and `CLR_NO_PROJECT_CONFIG=1` each skip the project file and fall
/// through to the user's — the user tier itself is never affected.
#[ doc = "bug_reproducer(BUG-595)" ]
#[ test ]
fn t25_no_project_config_opt_out_flag_and_env_var()
{
  let project = tempfile::TempDir::new().expect( "project dir" );
  std::fs::write( project.path().join( ".clr.toml" ), "model = \"model-chosen-by-the-clone\"\n" )
    .expect( "write .clr.toml" );
  let user_dir = tempfile::TempDir::new().expect( "user config dir" );
  write_config_file( user_dir.path(), "model = \"model-chosen-by-the-user\"\n" );
  let home = tempfile::TempDir::new().expect( "home dir" );
  let env : [ ( &str, &str ) ; 2 ] =
  [
    ( "CLR_CONFIG_DIR", user_dir.path().to_str().expect( "utf8" ) ),
    ( "HOME", home.path().to_str().expect( "utf8" ) ),
  ];

  // Control: without the opt-out, the project file still wins by default (mirrors T02).
  let out_plain = run_cli_in_dir( &[ "--dry-run", "x" ], project.path(), &env );
  assert_eq!( exit_code( &out_plain ), 0, "T25 (default): must exit 0; stderr: {}", stderr_str( &out_plain ) );
  let stdout_plain = stdout_str( &out_plain );
  assert!(
    stdout_plain.contains( "model-chosen-by-the-clone" ),
    "T25 (default): project .clr.toml must still win without the opt-out. Got:\n{stdout_plain}"
  );

  // --no-project-config: the project file is skipped; the user tier still applies.
  let out_flag = run_cli_in_dir( &[ "--dry-run", "--no-project-config", "x" ], project.path(), &env );
  assert_eq!(
    exit_code( &out_flag ), 0,
    "T25 (--no-project-config): must exit 0; stderr: {}", stderr_str( &out_flag )
  );
  let stdout_flag = stdout_str( &out_flag );
  assert!(
    stdout_flag.contains( "model-chosen-by-the-user" ),
    "T25 (--no-project-config): user config must apply once the project file is skipped. Got:\n{stdout_flag}"
  );
  assert!(
    !stdout_flag.contains( "model-chosen-by-the-clone" ),
    "T25 (--no-project-config): the project .clr.toml must not apply. Got:\n{stdout_flag}"
  );

  // CLR_NO_PROJECT_CONFIG=1: same effect via the env var, no flag needed.
  let env_var_env : [ ( &str, &str ) ; 3 ] =
  [
    ( "CLR_CONFIG_DIR", user_dir.path().to_str().expect( "utf8" ) ),
    ( "HOME", home.path().to_str().expect( "utf8" ) ),
    ( "CLR_NO_PROJECT_CONFIG", "1" ),
  ];
  let out_env = run_cli_in_dir( &[ "--dry-run", "x" ], project.path(), &env_var_env );
  assert_eq!(
    exit_code( &out_env ), 0,
    "T25 (CLR_NO_PROJECT_CONFIG): must exit 0; stderr: {}", stderr_str( &out_env )
  );
  let stdout_env = stdout_str( &out_env );
  assert!(
    stdout_env.contains( "model-chosen-by-the-user" ),
    "T25 (CLR_NO_PROJECT_CONFIG): user config must apply once the project file is skipped. Got:\n{stdout_env}"
  );
  assert!(
    !stdout_env.contains( "model-chosen-by-the-clone" ),
    "T25 (CLR_NO_PROJECT_CONFIG): the project .clr.toml must not apply. Got:\n{stdout_env}"
  );
}
