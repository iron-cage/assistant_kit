//! Config-file parameter tier: `~/.clr/config.toml` (or `$CLR_CONFIG_DIR/config.toml`)
//! and project-level `.clr.toml`, applied between `CLR_*` env vars and hardcoded
//! defaults in the 5-level CLI parameter precedence chain (CLI > `--args-file`
//! JSON > `CLR_*` env > this tier > hardcoded default). `model`'s level-5 hardcoded
//! default (`DEFAULT_MODEL`) is applied here too, since it shares the config tier's
//! Provider Gate.

use crate::cli::parse::CliArgs;
use claude_runner_core::{ EffortLevel, DEFAULT_MODEL };
use error_tools::{ Error, Result };
use std::io::IsTerminal;
use std::path::PathBuf;

/// Config-file-supplied defaults for CLI parameters — one field per eligible
/// parameter (`docs/cli/config_param.md`), mirroring `CliArgs` field names and
/// types exactly. `bool` fields (not `Option<bool>`) so an absent key and an
/// explicit `false` are indistinguishable at the struct level; project-vs-user
/// precedence correctness instead comes from merging raw TOML tables before this
/// struct is deserialized (see `load_config`).
///
/// A `provider` key may still appear in config files (written by
/// `clp .provider.select` for clp's own rotation scoping) — it is ignored here
/// like any unknown key; the model-key gate in `apply_config_defaults` reads the
/// live seat state (`seat_env_model`) instead.
// Mirrors CliArgs field-for-field per the doc above — one bool per boolean CLI flag.
#[ allow( clippy::struct_excessive_bools ) ]
#[ derive( Default, serde::Deserialize ) ]
#[ serde( default ) ]
pub( crate ) struct ConfigDefaults
{
  pub( crate ) model                : Option< String >,
  pub( crate ) max_tokens           : Option< u32 >,
  pub( crate ) effort               : Option< String >,
  pub( crate ) no_effort_max        : bool,
  pub( crate ) max_sessions         : Option< u32 >,
  pub( crate ) gate_poll_secs       : Option< u64 >,
  pub( crate ) gate_max_attempts    : Option< u32 >,
  pub( crate ) gate_stale_secs      : Option< u64 >,
  pub( crate ) retry_on_transient   : Option< u8 >,
  pub( crate ) transient_delay      : Option< u32 >,
  pub( crate ) retry_on_account     : Option< u8 >,
  pub( crate ) account_delay        : Option< u32 >,
  pub( crate ) retry_on_auth        : Option< u8 >,
  pub( crate ) auth_delay           : Option< u32 >,
  pub( crate ) retry_on_service     : Option< u8 >,
  pub( crate ) service_delay        : Option< u32 >,
  pub( crate ) retry_on_process     : Option< u8 >,
  pub( crate ) process_delay        : Option< u32 >,
  pub( crate ) retry_on_validation  : Option< u8 >,
  pub( crate ) validation_delay     : Option< u32 >,
  pub( crate ) retry_on_runner      : Option< u8 >,
  pub( crate ) runner_delay         : Option< u32 >,
  pub( crate ) retry_on_unknown     : Option< u8 >,
  pub( crate ) unknown_delay        : Option< u32 >,
  pub( crate ) retry_override       : Option< u8 >,
  pub( crate ) retry_override_delay : Option< u32 >,
  pub( crate ) retry_default        : Option< u8 >,
  pub( crate ) retry_default_delay  : Option< u32 >,
  pub( crate ) timeout              : Option< u32 >,
  pub( crate ) output_style         : Option< String >,
  pub( crate ) summary_fields       : Option< String >,
  pub( crate ) journal              : Option< String >,
  pub( crate ) journal_dir          : Option< String >,
  pub( crate ) quiet                : bool,
  pub( crate ) no_chrome            : bool,
  pub( crate ) no_persist           : bool,
  pub( crate ) no_compact_window    : bool,
  pub( crate ) allowed_tools        : Option< String >,
  pub( crate ) disallowed_tools     : Option< String >,
  pub( crate ) max_budget_usd       : Option< String >,
  pub( crate ) fallback_model       : Option< String >,
}

/// The seat's live `env.ANTHROPIC_MODEL` from `~/.claude/settings.json`, or
/// `None` when the file, the `env` block, or the key is absent/empty/unreadable.
///
/// Fix(BUG-548): the Provider Gate keys on this live routing state, not the
/// standing `provider` pin in `~/.clr/config.toml`.
/// Root cause: the BUG-536 fix suppressed the config-tier model "on a
///   non-anthropic seat" but defined the seat by the config pin — a value only
///   `clp .provider.select` ever writes, which no switch-back path resets. After
///   `clp .account.use <anthropic>` cleared the env block, the stale pin kept
///   suppressing the config model on a fully-anthropic seat (and, symmetrically,
///   a redirect account activated without `.provider.select` got no suppression
///   at all — BUG-536 resurfacing).
/// Pitfall: the property the gate protects is per-launch — "would an emitted
///   `--model` shadow the child's `ANTHROPIC_MODEL`?" — so the predicate must
///   read the artifact the child will actually inherit (`settings.json`'s env
///   block, maintained transactionally by `clp .account.use` per Feature 071),
///   never a standing config value that merely correlates with it.
fn seat_env_model() -> Option< String >
{
  let home = std::env::var( "HOME" ).ok().filter( | h | !h.is_empty() )?;
  let settings = PathBuf::from( home ).join( ".claude" ).join( "settings.json" );
  let env_raw = claude_core::settings_io::get_setting( &settings, "env" ).ok().flatten()?;
  claude_core::settings_io::json_parse_flat_object( &env_raw ).ok()?
    .into_iter()
    .find( | ( k, _, _ ) | k == "ANTHROPIC_MODEL" )
    .map( | ( _, v, _ ) | v )
    .filter( | v | !v.is_empty() )
}

/// Discover the project-level and user-level config file paths.
///
/// Returns `(project_path, user_path)` — each `Some` only if the file actually
/// exists on disk. Project-level is `.clr.toml` in the current directory;
/// user-level is whatever `claude_runner_core::user_config_path()` resolves
/// (`$CLR_CONFIG_DIR/config.toml`, else `$HOME/.clr/config.toml`, else no user tier).
///
/// Fix(BUG-595): `no_project_config` (`--no-project-config` / `CLR_NO_PROJECT_CONFIG`)
/// forces the project path to `None` regardless of whether `.clr.toml` exists on
/// disk — an untrusted cwd (e.g. a reviewed PR's clone) must not be able to inject
/// config defaults with no opt-out. The user tier is never affected.
/// Root cause: this function previously took no input and read cwd's `.clr.toml`
/// unconditionally whenever the file existed — nothing could tell it to skip it.
/// Pitfall: force the project path to `None` outright (never read-then-discard), and
/// never expose this switch itself as a config-file key — a file can't decide whether
/// it is read.
pub( crate ) fn discover_config_paths( no_project_config : bool ) -> ( Option< PathBuf >, Option< PathBuf > )
{
  let project = if no_project_config
  {
    None
  }
  else
  {
    let project = PathBuf::from( ".clr.toml" );
    if project.is_file() { Some( project ) } else { None }
  };

  // Fix(BUG-007): share core's resolver instead of a private `user_config_dir()` copy.
  // Root cause: the private copy honored `CLR_CONFIG_DIR` but `clr isolated`'s lookup in
  //   core did not, and with `HOME` unset or empty the copy fell back to a cwd-relative `.clr/`.
  // Pitfall: `None` means "no user tier" — never substitute a relative `.clr/config.toml`.
  let user = claude_runner_core::user_config_path().filter( | p | p.is_file() );

  ( project, user )
}

/// Read a TOML file into a raw table, naming the file path on failure.
fn read_toml_table( path : &std::path::Path ) -> Result< toml::Table >
{
  let content = std::fs::read_to_string( path )
    .map_err( | e | Error::msg( format!( "failed to read config file {}: {e}", path.display() ) ) )?;
  content.parse::< toml::Table >()
    .map_err( | e | Error::msg( format!( "invalid TOML in config file {}: {e}", path.display() ) ) )
}

/// Load and merge the config-file tier into a single `ConfigDefaults`.
///
/// Project-level values take precedence over user-level values on the same key.
/// Merging happens on the raw `toml::Table`s (before the final typed deserialize)
/// so an absent key in the project file is never confused with an explicit
/// override — required because `bool` fields in `ConfigDefaults` are plain
/// `bool`, not `Option<bool>`. Unknown keys are silently ignored (forward
/// compatibility) — `serde`'s default struct deserialization does not reject
/// them. A missing file is treated as an empty table, not an error; only a
/// present-but-malformed file is an error.
///
/// `no_project_config`: forwarded to [`discover_config_paths`] — see BUG-595 note there.
pub( crate ) fn load_config( no_project_config : bool ) -> Result< ConfigDefaults >
{
  let ( project_path, user_path ) = discover_config_paths( no_project_config );

  let mut merged = toml::Table::new();
  if let Some( path ) = &user_path
  {
    for ( k, v ) in read_toml_table( path )? { merged.insert( k, v ); }
  }
  if let Some( path ) = &project_path
  {
    for ( k, v ) in read_toml_table( path )? { merged.insert( k, v ); }
  }

  let merged_str = toml::to_string( &merged )
    .map_err( | e | Error::msg( format!( "failed to serialize merged config: {e}" ) ) )?;
  toml::from_str::< ConfigDefaults >( &merged_str )
    .map_err( | e | Error::msg( format!( "invalid config file structure: {e}" ) ) )
}

/// Resolve and apply the profile tier (named profiles in `.clr.yaml`/`config.yaml` —
/// `docs/feature/007_yaml_global_config.md`). Fills `model`/`effort` from a named
/// profile: `--profile`/`CLR_PROFILE` (`parsed.profile`) if set, else the
/// mode-specific `default_profile.print`/`default_profile.interactive` pointer —
/// mode decided by the same `is_print_invocation` single source of truth
/// `run_built_command`/`apply_interactive_handoff` use, so this tier can never
/// disagree with the dispatch decision made later for the same invocation. Runs
/// BEFORE the existing flat config-file tier (`load_config`/`apply_config_defaults`,
/// called right after this in `dispatch_run`) so a profile field takes priority
/// per-field while still falling through to the flat `.clr.toml`/`config.toml` tier
/// for anything the profile itself leaves unset.
///
/// `provider` is never read here — a profile may store it (`clp .profile.save`),
/// but nothing in `clr` ever consumes it; see the Provider Gate note in
/// `docs/cli/config_param.md` (BUG-548) for why. Only `model` is seat-gated, via
/// the same `seat_env_model()` check `apply_config_defaults` uses below, so a
/// profile-sourced model is suppressed on a live non-anthropic seat exactly like
/// the flat config-tier model is; `effort` is never gated, matching
/// `apply_config_defaults`'s own unconditional `effort` fill.
///
/// # Errors
///
/// Returns `Err` if a named profile (explicit or default-pointer) does not exist
/// in either tier — the error lists the profiles that do exist — or if a tier's
/// YAML file exists but fails to parse.
pub( crate ) fn apply_profile_defaults( parsed : &mut CliArgs ) -> Result< () >
{
  let name = match parsed.profile.clone()
  {
    Some( n ) => Some( n ),
    None =>
    {
      let is_tty = std::io::stdin().is_terminal();
      let mode = if super::is_print_invocation( parsed, is_tty ) { "print" } else { "interactive" };
      claude_runner_core::read_default_profile_name( mode )
        .map_err( | e | Error::msg( format!( "failed to read default profile: {e}" ) ) )?
    }
  };
  let Some( name ) = name else { return Ok( () ); };

  let names = claude_runner_core::profile_names()
    .map_err( | e | Error::msg( format!( "failed to list profiles: {e}" ) ) )?;
  if !names.iter().any( | n | n == &name )
  {
    let available = if names.is_empty() { "(none defined)".to_string() } else { names.join( ", " ) };
    return Err( Error::msg( format!( "profile '{name}' not found — available: {available}" ) ) );
  }

  let non_anthropic_seat = seat_env_model().is_some();
  if parsed.model.is_none() && !non_anthropic_seat
  {
    parsed.model = claude_runner_core::read_profile_field( &name, "model" )
      .map_err( | e | Error::msg( format!( "failed to read profile '{name}': {e}" ) ) )?;
  }
  if parsed.effort.is_none()
  {
    let effort_str = claude_runner_core::read_profile_field( &name, "effort" )
      .map_err( | e | Error::msg( format!( "failed to read profile '{name}': {e}" ) ) )?;
    if let Some( s ) = effort_str
    {
      if let Ok( e ) = s.parse::< EffortLevel >() { parsed.effort = Some( e ); }
    }
  }
  Ok( () )
}

/// Fill any currently-unset `CliArgs` fields from `config` — the lowest-precedence
/// tier above hardcoded defaults. Mirrors `apply_env_vars`'s and
/// `apply_json_config`'s fill-only-if-unset guard: never overwrites a value
/// already set by a higher tier (CLI flag, `--args-file`, or `CLR_*` env var).
/// `model` falls back to the hardcoded `DEFAULT_MODEL` when `config` has none — both
/// withheld on a non-anthropic seat (Provider Gate, see the comment below).
/// Validates `output_style`/`summary_fields`/`journal` exactly as `apply_env_vars`
/// does, returning `Err` on an unrecognized value — config-file input is no less
/// trusted than an env var, so it must be rejected with the same rigor.
#[ allow( clippy::too_many_lines ) ] // config-field mapping is inherently wide — one branch per field, mirrors apply_env_vars.
pub( crate ) fn apply_config_defaults( parsed : &mut CliArgs, config : &ConfigDefaults ) -> Result< () >
{
  // A seat routed to a non-anthropic provider (redirect account activated via
  // `clp .account.use`) pins its sessions through the `env.ANTHROPIC_MODEL` block in
  // `~/.claude/settings.json` — written on switch-to-redirect, removed on switch-back
  // (Feature 071's transactional contract). A config-tier model would be promoted to an
  // explicit `--model` flag — the strongest model source claude knows — silently
  // overriding that seat binding on every launch; the level-5 built-in `DEFAULT_MODEL`
  // would do exactly the same. While that block is live the config tier's two model
  // keys and the built-in default model are ignored: higher tiers (CLI flag,
  // `--args-file`, `CLR_MODEL`) still win when explicitly set, and `isolated`'s separate
  // `resolve_isolated_default_model()` path (explicit creds, temp HOME strips the env
  // block by construction) is deliberately unaffected.
  let seat_model = seat_env_model();
  let non_anthropic_seat = seat_model.is_some();
  if non_anthropic_seat && parsed.trace
  {
    let pinned = seat_model.as_deref().unwrap_or_default();
    if parsed.model.is_none() && config.model.is_some()
    {
      eprintln!(
        "config model '{}' ignored (seat env pins ANTHROPIC_MODEL={pinned})",
        config.model.as_deref().unwrap_or_default()
      );
    }
    if parsed.fallback_model.is_none() && config.fallback_model.is_some()
    {
      eprintln!(
        "config fallback_model '{}' ignored (seat env pins ANTHROPIC_MODEL={pinned})",
        config.fallback_model.as_deref().unwrap_or_default()
      );
    }
  }
  if parsed.model.is_none() && !non_anthropic_seat
  {
    parsed.model = Some( config.model.clone().unwrap_or_else( || DEFAULT_MODEL.to_string() ) );
  }
  if parsed.max_tokens.is_none() { parsed.max_tokens = config.max_tokens; }
  if parsed.effort.is_none()
  {
    if let Some( s ) = &config.effort
    {
      if let Ok( e ) = s.parse::< EffortLevel >() { parsed.effort = Some( e ); }
    }
  }
  if !parsed.no_effort_max { parsed.no_effort_max = config.no_effort_max; }
  if parsed.max_sessions.is_none() { parsed.max_sessions = config.max_sessions; }
  if parsed.gate_poll_secs.is_none() { parsed.gate_poll_secs = config.gate_poll_secs; }
  if parsed.gate_max_attempts.is_none() { parsed.gate_max_attempts = config.gate_max_attempts; }
  if parsed.gate_stale_secs.is_none() { parsed.gate_stale_secs = config.gate_stale_secs; }
  if parsed.retry_on_transient.is_none() { parsed.retry_on_transient = config.retry_on_transient; }
  if parsed.transient_delay.is_none() { parsed.transient_delay = config.transient_delay; }
  if parsed.retry_on_account.is_none() { parsed.retry_on_account = config.retry_on_account; }
  if parsed.account_delay.is_none() { parsed.account_delay = config.account_delay; }
  if parsed.retry_on_auth.is_none() { parsed.retry_on_auth = config.retry_on_auth; }
  if parsed.auth_delay.is_none() { parsed.auth_delay = config.auth_delay; }
  if parsed.retry_on_service.is_none() { parsed.retry_on_service = config.retry_on_service; }
  if parsed.service_delay.is_none() { parsed.service_delay = config.service_delay; }
  if parsed.retry_on_process.is_none() { parsed.retry_on_process = config.retry_on_process; }
  if parsed.process_delay.is_none() { parsed.process_delay = config.process_delay; }
  if parsed.retry_on_validation.is_none() { parsed.retry_on_validation = config.retry_on_validation; }
  if parsed.validation_delay.is_none() { parsed.validation_delay = config.validation_delay; }
  if parsed.retry_on_runner.is_none() { parsed.retry_on_runner = config.retry_on_runner; }
  if parsed.runner_delay.is_none() { parsed.runner_delay = config.runner_delay; }
  if parsed.retry_on_unknown.is_none() { parsed.retry_on_unknown = config.retry_on_unknown; }
  if parsed.unknown_delay.is_none() { parsed.unknown_delay = config.unknown_delay; }
  if parsed.retry_override.is_none() { parsed.retry_override = config.retry_override; }
  if parsed.retry_override_delay.is_none() { parsed.retry_override_delay = config.retry_override_delay; }
  if parsed.retry_default.is_none() { parsed.retry_default = config.retry_default; }
  if parsed.retry_default_delay.is_none() { parsed.retry_default_delay = config.retry_default_delay; }
  if parsed.timeout.is_none() { parsed.timeout = config.timeout; }
  if parsed.output_style.is_none()
  {
    if let Some( v ) = &config.output_style
    {
      if !matches!( v.as_str(), "summary" | "raw" )
      {
        return Err( Error::msg( format!(
          "config file: invalid output_style '{v}' — expected: summary, raw"
        ) ) );
      }
      parsed.output_style = Some( v.clone() );
    }
  }
  if parsed.summary_fields.is_none()
  {
    if let Some( v ) = &config.summary_fields
    {
      if super::summary::resolve_fields( v ).is_err()
      {
        return Err( Error::msg( format!( "config file: invalid summary_fields '{v}'" ) ) );
      }
      parsed.summary_fields = Some( v.clone() );
    }
  }
  if parsed.journal.is_none()
  {
    if let Some( v ) = &config.journal
    {
      if !matches!( v.as_str(), "full" | "meta" | "off" )
      {
        return Err( Error::msg( format!(
          "config file: invalid journal '{v}' — expected: full, meta, off"
        ) ) );
      }
      parsed.journal = Some( v.clone() );
    }
  }
  if parsed.journal_dir.is_none() { parsed.journal_dir.clone_from( &config.journal_dir ); }
  if !parsed.quiet { parsed.quiet = config.quiet; }
  if !parsed.no_chrome { parsed.no_chrome = config.no_chrome; }
  if !parsed.no_persist { parsed.no_persist = config.no_persist; }
  if !parsed.no_compact_window { parsed.no_compact_window = config.no_compact_window; }
  if parsed.allowed_tools.is_none() { parsed.allowed_tools.clone_from( &config.allowed_tools ); }
  if parsed.disallowed_tools.is_none() { parsed.disallowed_tools.clone_from( &config.disallowed_tools ); }
  if parsed.max_budget_usd.is_none() { parsed.max_budget_usd.clone_from( &config.max_budget_usd ); }
  if parsed.fallback_model.is_none() && !non_anthropic_seat { parsed.fallback_model.clone_from( &config.fallback_model ); }
  Ok( () )
}
