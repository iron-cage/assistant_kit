//! Claude Code Command Builder
//!
//! Provides fluent API for constructing and executing Claude Code CLI commands.
//!
//! ## Execution Modes
//!
//! This module supports two execution modes:
//!
//! - **Non-interactive mode** ([`execute`](ClaudeCommand::execute)): Captures stdout/stderr, suitable for programmatic usage
//! - **Interactive mode** ([`execute_interactive`](ClaudeCommand::execute_interactive)): Allows Claude Code to take over terminal (TTY attached)
//!
//! The distinction is critical: `.output()` captures process output which prevents Claude Code from
//! accessing the terminal for interactive sessions. Interactive mode uses `.status()` to preserve TTY access.
//!
//! ## Construction
//!
//! All fields are `pub(super)` — the only way to build a `ClaudeCommand` is [`new`](ClaudeCommand::new)
//! followed by the chainable `with_*()` methods; there is no public struct-literal construction path.
//!
//! ## Lower-Level Entry Points
//!
//! Beyond `execute()`/`execute_interactive()`, three lower-level methods give callers direct control
//! over the spawned process instead of a captured [`ExecutionOutput`](crate::types::ExecutionOutput).
//! All five methods still resolve through the same private `build_command()` — see the Single
//! Execution Point invariant (`docs/invariant/001_single_execution_point.md`): there is exactly one
//! `Command::new("claude")` call site in the workspace, regardless of which entry point a caller uses.
//!
//! - [`spawn_piped`](ClaudeCommand::spawn_piped): piped-stdio `Child`, for callers that stream output themselves (used by the `clr` CLI's retry loop and credential handling)
//! - [`spawn_tty`](ClaudeCommand::spawn_tty): TTY-inherited `Child`, for callers managing their own interactive passthrough
//! - [`spawn_control_session`](ClaudeCommand::spawn_control_session): a [`ControlSession`](crate::control::ControlSession) over stream-json stdio, for the bidirectional control protocol

use std::io;
use std::path::PathBuf;
use error_tools::{ Result, Error };

mod params_core;
mod params_security;
mod params_extended;

/// Builder for Claude Code CLI commands
///
/// # Example
///
/// ```no_run
/// use claude_runner_core::ClaudeCommand;
///
/// let result = ClaudeCommand::new()
///   .with_working_directory( "/home/user/project" )
///   .with_max_output_tokens( 128_000 )
///   .execute()?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[ allow( clippy::struct_excessive_bools ) ] // four independent flags (continue, skip_permissions, dry_run, unset_claudecode) — enum refactor adds no clarity
#[derive( Debug, Clone )]
pub struct ClaudeCommand {
  pub(super) working_directory: Option<PathBuf>,
  pub(super) max_output_tokens: Option<u32>,
  pub(super) continue_conversation: bool,
  pub(super) message: Option<String>,
  pub(super) args: Vec<String>,

  // Tier 1: Critical parameters with different defaults (fix automation blockers)
  pub(super) bash_default_timeout_ms: Option<u32>,
  pub(super) bash_max_timeout_ms: Option<u32>,
  pub(super) auto_continue: Option<bool>,
  pub(super) telemetry: Option<bool>,
  pub(super) compact_window: Option<u32>,
  pub(super) print_bg_wait_ceiling_ms: Option<u32>,

  // Tier 2: Essential parameters with standard defaults (security-sensitive)
  pub(super) auto_approve_tools: Option<bool>,
  pub(super) action_mode: Option<crate::types::ActionMode>,
  pub(super) log_level: Option<crate::types::LogLevel>,
  pub(super) temperature: Option<f64>,

  // Safety override
  pub(super) skip_permissions: bool,

  // Terminal & IDE flags with non-standard builder defaults
  pub(super) chrome: Option<bool>,

  // Tier 3: Optional parameters with standard defaults
  pub(super) sandbox_mode: Option<bool>,
  pub(super) session_dir: Option<PathBuf>,
  pub(super) top_p: Option<f64>,
  pub(super) top_k: Option<u32>,

  // Execution control
  pub(super) dry_run: bool,

  // Isolation
  pub(super) home_override: Option< PathBuf >,
  pub(super) home_isolation: bool,

  // Stdin piping
  pub(super) stdin_file: Option< PathBuf >,
  pub(super) stdin_content: Option< Vec< u8 > >,

  // Subprocess environment control
  pub(super) unset_claudecode: bool,
}

/// Default auto-compaction window in tokens, applied by [`ClaudeCommand::new`] and shared with
/// the `isolated`/`refresh` CLI paths in `claude_runner::cli::credential` to keep both defaults
/// in lockstep.
pub const DEFAULT_COMPACT_WINDOW: u32 = 400_000;

/// Environment variables that can override or redirect the credential source the `claude`
/// binary uses — direct API keys, bearer/OAuth token overrides, endpoint redirects, cloud
/// provider switches, and the config-dir relocation that would make the subprocess read the
/// parent's real `~/.claude` instead of the isolated `HOME`.
///
/// Removed from the subprocess environment when home isolation is active
/// (see [`ClaudeCommand::with_home_isolation`] and [`ClaudeCommand::removed_vars`]).
const ISOLATION_REMOVED_VARS : &[ &str ] =
&[
  "ANTHROPIC_API_KEY",
  "ANTHROPIC_AUTH_TOKEN",
  "ANTHROPIC_BASE_URL",
  "ANTHROPIC_CUSTOM_HEADERS",
  "CLAUDE_CODE_OAUTH_TOKEN",
  "CLAUDE_CODE_USE_BEDROCK",
  "CLAUDE_CODE_USE_VERTEX",
  "CLAUDE_CONFIG_DIR",
];

/// One token in the invocation's flag/arg sequence.
///
/// Distinguishes the message — which needs shell-quoting for display but is passed to the
/// subprocess unquoted — from every other token, which is used as-is in both display and
/// execution. See [`ClaudeCommand::arg_tokens`].
enum ArgToken {
  Plain( String ),
  Message( String ),
}

impl ClaudeCommand {
  /// Create a new Claude Code command builder
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new();
  /// ```
  #[inline]
  #[must_use]
  pub fn new() -> Self {
    // Fix(issue-token-limit-default): Default token limit changed from 32K to 200K
    // Root cause: Migration from factory pattern didnt preserve correct default value
    // Pitfall: Always verify defaults match specification when refactoring APIs

    // Fix(BUG-429): Default token limit corrected from 200K to 128K
    // Root cause: 200K exceeded every current model's real max-output-token ceiling (128K on
    //             Sonnet 5/Opus 4.8/Fable 5, the current tier — see contract/claude_code/docs/model/)
    //             — context-window size was confused with output-token size at authoring time
    // Pitfall: max_output_tokens must track the model's OUTPUT ceiling, not its CONTEXT window;
    //          the two are unrelated axes and easy to conflate when picking a default value

    // Fix(issue-bash-timeout-default): Bash timeouts increased from 2min/10min to 1hr/2hr
    // Root cause: Standard 2min default causes premature timeout in real automation workflows
    // Pitfall: Always set explicit timeouts matching actual operation duration needs

    // Fix(issue-auto-continue-default): Auto-continue enabled by default (true vs false)
    // Root cause: Standard false blocks all automation with manual prompts
    // Pitfall: Programmatic usage requires automation-friendly defaults

    // Fix(issue-telemetry-default): Telemetry disabled by default (false vs true)
    // Root cause: Automation contexts shouldnt send usage data without explicit consent
    // Pitfall: Respect user privacy in programmatic execution

    // Fix(issue-chrome-default): Chrome enabled by default (Some(true) vs None/omit)
    // Root cause: Browser context is essential for web-aware automation; omitting --chrome
    //             relies on the user's global claude config being set to on, which is not guaranteed
    // Pitfall: Store as field, not push to args in new() — must remain overridable by with_chrome()

    Self {
      working_directory: None,
      max_output_tokens: Some( 128_000 ),
      continue_conversation: false,
      message: None,
      args: Vec::new(),

      // Tier 1: Different defaults (fix automation blockers)
      bash_default_timeout_ms: Some( 3_600_000 ),  // 1 hour (vs 2 min standard)
      bash_max_timeout_ms: Some( 7_200_000 ),      // 2 hours (vs 10 min standard)
      auto_continue: Some( true ),                 // Enable automation (vs false standard)
      telemetry: Some( false ),                    // Disable telemetry (vs true standard)
      compact_window: Some( DEFAULT_COMPACT_WINDOW ), // Limit compaction to 400K (vs model native 200K or 1M)
      print_bg_wait_ceiling_ms: Some( 0 ),             // Disables claude's own ceiling-exceeded sweep (0 fails its `ra>0` guard — not an instant-kill; see contract/claude_code/docs/param/131_print_bg_wait_ceiling_ms.md) — clr owns background-task waiting via run_print_mode()'s watchdog + gate_poll_secs/gate_max_attempts, so a second internal wait layer would be redundant

      skip_permissions: false,
      chrome: Some( true ),  // Enable browser context by default (vs off in raw claude binary)

      // Tier 2 & 3: Standard defaults (security-sensitive, opt-in only)
      auto_approve_tools: None,  // Inherits standard: false
      action_mode: None,         // Inherits standard: Ask
      log_level: None,           // Inherits standard: Info
      temperature: None,         // Inherits standard: 1.0
      sandbox_mode: None,        // Inherits standard: true
      session_dir: None,         // Inherits standard: auto-detect
      top_p: None,               // Inherits standard: None
      top_k: None,               // Inherits standard: None

      dry_run: false,

      home_override: None,
      home_isolation: false,

      stdin_file: None,
      stdin_content: None,
      unset_claudecode: true,
    }
  }

  /// Ordered list of environment variable names to remove from the subprocess environment.
  ///
  /// SINGLE SOURCE OF TRUTH for env-var removals: both [`build_command`](Self::build_command)
  /// (real execution — removes each via `Command::env_remove`) and [`describe`](Self::describe)
  /// (trace/dry-run display — renders each as a `-u NAME` token in the `env` prefix) iterate
  /// this same list. A new removal is added here exactly once and automatically appears in both
  /// real execution and display — there is no second call site to update, so the two cannot
  /// structurally diverge.
  ///
  /// # Fixed removals
  ///
  /// - `CLAUDE_CODE_CHILD_SESSION` — always stripped: `clr` is always a top-level launcher,
  ///   never a subordinate child of another Claude Code process. Propagating the marker into
  ///   the subprocess it spawns causes a spurious "inherited `CLAUDE_CODE_CHILD_SESSION` marker"
  ///   transcript-saving warning inside the new Claude Code session.
  ///
  /// # Conditional removals
  ///
  /// - `CLAUDECODE` — stripped unless `unset_claudecode` is false (set via `--keep-claudecode`).
  /// - [`ISOLATION_REMOVED_VARS`] (credential/endpoint overrides: `ANTHROPIC_API_KEY`,
  ///   `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CONFIG_DIR`, …) — stripped when home isolation is
  ///   active, so the subprocess authenticates ONLY with the isolated `HOME`'s credentials file.
  #[inline]
  fn removed_vars( &self ) -> Vec< &'static str >
  {
    let mut vars = Vec::new();
    if self.unset_claudecode
    {
      vars.push( "CLAUDECODE" );
    }
    vars.push( "CLAUDE_CODE_CHILD_SESSION" );
    // Fix(audit-isolated-env-leak)
    // Root cause: the isolated subprocess inherited ANTHROPIC_API_KEY / CLAUDE_CODE_OAUTH_TOKEN /
    //   CLAUDE_CONFIG_DIR etc. from the parent — any of them makes claude authenticate as the
    //   parent's identity (or read the parent's real config dir), silently bypassing the
    //   isolated HOME's credentials file the caller supplied.
    // Pitfall: removals must flow through this method — the single source of truth — so real
    //   execution (env_remove) and the `env -u` display prefix can never diverge.
    if self.home_isolation
    {
      vars.extend_from_slice( ISOLATION_REMOVED_VARS );
    }
    vars
  }

  /// Ordered list of `(env var name, value)` pairs this command will set on the subprocess.
  ///
  /// SINGLE SOURCE OF TRUTH for environment variables: both [`build_command`](Self::build_command)
  /// (real execution — applies each pair via `Command::env`) and [`describe_env`](Self::describe_env)
  /// (trace/dry-run display — formats each pair as a text line) iterate this same list. A new
  /// env-var-producing field is added here exactly once and automatically appears in both real
  /// execution and display — there is no second call site to remember to update, so the two can
  /// never diverge.
  #[inline]
  fn env_pairs( &self ) -> Vec< ( &'static str, String ) > {
    let mut pairs = Vec::new();

    if let Some( tokens ) = self.max_output_tokens {
      pairs.push( ( "CLAUDE_CODE_MAX_OUTPUT_TOKENS", tokens.to_string() ) );
    }
    if let Some( window ) = self.compact_window {
      pairs.push( ( "CLAUDE_CODE_AUTO_COMPACT_WINDOW", window.to_string() ) );
    }
    if let Some( timeout ) = self.bash_default_timeout_ms {
      pairs.push( ( "CLAUDE_CODE_BASH_TIMEOUT", timeout.to_string() ) );
    }
    if let Some( max_timeout ) = self.bash_max_timeout_ms {
      pairs.push( ( "CLAUDE_CODE_BASH_MAX_TIMEOUT", max_timeout.to_string() ) );
    }
    if let Some( ceiling ) = self.print_bg_wait_ceiling_ms {
      pairs.push( ( "CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS", ceiling.to_string() ) );
    }
    if let Some( auto_continue ) = self.auto_continue {
      pairs.push( ( "CLAUDE_CODE_AUTO_CONTINUE", auto_continue.to_string() ) );
    }
    if let Some( telemetry ) = self.telemetry {
      pairs.push( ( "CLAUDE_CODE_TELEMETRY", telemetry.to_string() ) );
    }
    if let Some( approve ) = self.auto_approve_tools {
      pairs.push( ( "CLAUDE_CODE_AUTO_APPROVE_TOOLS", approve.to_string() ) );
    }
    if let Some( mode ) = self.action_mode {
      pairs.push( ( "CLAUDE_CODE_ACTION_MODE", mode.as_str().to_string() ) );
    }
    if let Some( level ) = self.log_level {
      pairs.push( ( "CLAUDE_CODE_LOG_LEVEL", level.as_str().to_string() ) );
    }
    if let Some( temp ) = self.temperature {
      pairs.push( ( "CLAUDE_CODE_TEMPERATURE", temp.to_string() ) );
    }
    if let Some( sandbox ) = self.sandbox_mode {
      pairs.push( ( "CLAUDE_CODE_SANDBOX_MODE", sandbox.to_string() ) );
    }
    if let Some( ref dir ) = self.session_dir {
      pairs.push( ( "CLAUDE_CODE_SESSION_DIR", dir.display().to_string() ) );
    }
    if let Some( top_p ) = self.top_p {
      pairs.push( ( "CLAUDE_CODE_TOP_P", top_p.to_string() ) );
    }
    if let Some( top_k ) = self.top_k {
      pairs.push( ( "CLAUDE_CODE_TOP_K", top_k.to_string() ) );
    }
    if let Some( ref home ) = self.home_override {
      pairs.push( ( "HOME", home.display().to_string() ) );
    }

    pairs
  }

  /// Ordered list of CLI argument tokens — after the `claude`/`env -u CLAUDECODE claude` prefix,
  /// before any stdin-redirect notation — that this command will pass to the subprocess.
  ///
  /// SINGLE SOURCE OF TRUTH for typed-field CLI flags: both [`build_command`](Self::build_command)
  /// (real execution — applies each token via `Command::arg`) and [`describe`](Self::describe)
  /// (trace/dry-run display — renders each token as text, shell-quoting the message) iterate this
  /// same list. A new typed-field flag is added here exactly once and automatically appears in
  /// both real execution and display — there is no second call site to remember to update, so the
  /// two can never diverge. Flags pushed via `self.args` are already covered here too; only
  /// `self.message` needs the `ArgToken::Message` distinction, since it is quoted for display but
  /// passed to the subprocess unquoted.
  #[inline]
  fn arg_tokens( &self ) -> Vec< ArgToken > {
    let mut tokens = Vec::new();

    if self.skip_permissions {
      tokens.push( ArgToken::Plain( "--dangerously-skip-permissions".to_string() ) );
    }

    match self.chrome {
      Some( true )  => tokens.push( ArgToken::Plain( "--chrome".to_string() ) ),
      Some( false ) => tokens.push( ArgToken::Plain( "--no-chrome".to_string() ) ),
      None          => {}
    }

    for arg in &self.args {
      tokens.push( ArgToken::Plain( arg.clone() ) );
    }

    if self.continue_conversation {
      tokens.push( ArgToken::Plain( "-c".to_string() ) );
    }

    if let Some( ref msg ) = self.message {
      tokens.push( ArgToken::Message( msg.clone() ) );
    }

    tokens
  }

  /// Describe only the invocation line (no `cd` prefix)
  ///
  /// Unlike `describe()`, this always returns a single line (without the leading `cd /dir` line).
  /// When `unset_claudecode` is active (the default), the line starts with
  /// `env -u CLAUDECODE -u CLAUDE_CODE_CHILD_SESSION claude ...`;
  /// when disabled via `with_unset_claudecode(false)`, it starts with
  /// `env -u CLAUDE_CODE_CHILD_SESSION claude ...` — `CLAUDE_CODE_CHILD_SESSION` is always
  /// stripped regardless of `unset_claudecode`; see [`removed_vars`](Self::removed_vars).
  ///
  /// # Critical: Implementation Must Use `describe().lines().last()`
  ///
  /// Do NOT reconstruct the command from parts — that would diverge from the
  /// actual command built by `build_command()`. The only correct implementation
  /// is to delegate to `describe()` and extract the last line.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// // Default: CLAUDECODE is removed — invocation line starts with "env -u CLAUDECODE"
  /// let compact = ClaudeCommand::new()
  ///   .with_working_directory( "/tmp" )
  ///   .with_skip_permissions( true )
  ///   .describe_compact();
  ///
  /// assert!( compact.starts_with( "env -u CLAUDECODE" ) );
  /// assert!( !compact.contains( "cd " ) );
  /// ```
  #[inline]
  #[must_use]
  pub fn describe_compact( &self ) -> String {
    // Fix(issue-describe-compact-double-cd): Always extract last line from describe()
    // Root cause: describe() emits "cd /dir\nclaude ..." when working_directory is set
    // Pitfall: Rebuilding from parts diverges from build_command(); always delegate to describe()
    self.describe()
      .lines()
      .last()
      .unwrap_or( "claude" )
      .to_string()
  }

  /// Describe the command line that would be executed
  ///
  /// Returns a human-readable representation of the command. If a working
  /// directory is set, the first line is `cd /path/to/dir`. The last line
  /// is the `claude` invocation with all flags and arguments.
  ///
  /// # Output Flag Order
  ///
  /// The command-line flag order in the output is fixed by the implementation,
  /// **not** by the order in which `with_*` builder methods are called. The order is:
  ///
  /// 0. `env` removal prefix, built from [`removed_vars()`](Self::removed_vars):
  ///    always includes `-u CLAUDE_CODE_CHILD_SESSION`; includes `-u CLAUDECODE` when
  ///    `unset_claudecode` is true (the default). Omitted entirely only when
  ///    `removed_vars()` returns an empty list (not possible with current defaults).
  /// 1. `--dangerously-skip-permissions` (if `skip_permissions` is true)
  /// 2. `--chrome` or `--no-chrome` (from `chrome` field; default `Some(true)` = `--chrome`)
  /// 3. custom args (in insertion order via `with_arg`)
  /// 4. `-c` (if `continue_conversation` is true)
  /// 5. `"<message>"` (if message is set)
  ///
  /// This matters when writing tests that assert the exact output string (e.g. `assert_eq!`).
  /// Use `contains` assertions for individual flags when order is not the subject of the test.
  ///
  /// # Single Source Of Truth With `build_command()`
  ///
  /// `describe()` renders [`arg_tokens()`](Self::arg_tokens) for display; `build_command()`
  /// applies the same list via `Command::arg`. Every typed-field CLI flag is enumerated exactly
  /// once, in `arg_tokens()` — adding a new one automatically appears in both real execution and
  /// display, so the two cannot structurally diverge. Only the `env -u CLAUDECODE` prefix, the
  /// leading `cd` line, and the message's shell-quoting are handled locally in `describe()`
  /// (execution-only concerns like `env_remove` or display-only concerns like quoting for paste
  /// safety, neither of which has a `build_command()` counterpart to drift from).
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let desc = ClaudeCommand::new()
  ///   .with_working_directory( "/tmp" )
  ///   .with_skip_permissions( true )
  ///   .with_message( "hello" )
  ///   .describe();
  ///
  /// assert!( desc.contains( "cd /tmp" ) );
  /// assert!( desc.contains( "--dangerously-skip-permissions" ) );
  /// ```
  #[inline]
  #[must_use]
  pub fn describe( &self ) -> String {
    let mut lines = Vec::new();

    if let Some( ref dir ) = self.working_directory {
      lines.push( format!( "cd {}", dir.display() ) );
    }

    // Fix(BUG-246 + child-session-strip): build the `env -u …` removal prefix from
    //   removed_vars() — the shared single source of truth for both build_command() and
    //   describe(). Adding a new removal to removed_vars() automatically propagates here
    //   and into real execution with no second call site to update.
    // Root cause (BUG-246): describe() started with "claude" unconditionally; env_remove()
    //   calls in build_command() were OS-level calls invisible in the displayed string.
    let removed = self.removed_vars();
    let mut parts = if removed.is_empty()
    {
      vec![ "claude".to_string() ]
    }
    else
    {
      let mut p = vec![ "env".to_string() ];
      for var in &removed
      {
        p.push( "-u".to_string() );
        p.push( ( *var ).to_string() );
      }
      p.push( "claude".to_string() );
      p
    };

    for token in self.arg_tokens() {
      match token {
        ArgToken::Plain( s ) => parts.push( s ),
        ArgToken::Message( msg ) => {
          // Fix(issue-describe-backslash-escape): Escape `\` before `"` to prevent malformed shell output
          // Root cause: Only `"` was escaped, not `\`. Messages containing `\"` produced `\\"` in output
          // which shell parses as a closing double-quote, breaking the command representation.
          // Pitfall: Always escape `\` first, then `"`, when quoting for double-quoted shell strings.
          let escaped = msg.replace( '\\', "\\\\" ).replace( '"', "\\\"" );
          parts.push( format!( "\"{escaped}\"" ) );
        }
      }
    }

    // stdin redirect notation appended to the invocation line (display-only: stdin_file is wired
    // onto the spawned Command by execute()/execute_interactive()/spawn_piped()/spawn_tty(),
    // not by build_command() itself, so there is no arg_tokens()-style shared list for it).
    if let Some( ref path ) = self.stdin_file
    {
      parts.push( format!( "< {}", path.display() ) );
    }
    else if let Some( ref content ) = self.stdin_content
    {
      // Fix(regression from BUG-424): detect_stdin_json() documents returning Some(Raw(bytes))
      //   "whenever stdin is actually read" — including a genuinely empty pipe (0 bytes). That
      //   contract is correct for forwarding, but describe() is display-only: an empty pipe carries
      //   nothing to show, so omit the annotation entirely rather than rendering "0 bytes".
      if !content.is_empty()
      {
        parts.push( format!( "< <piped stdin, {} bytes>", content.len() ) );
      }
    }

    lines.push( parts.join( " " ) );
    lines.join( "\n" )
  }

  /// Describe environment variables that would be set
  ///
  /// Returns one `export NAME=VALUE` line per configured environment variable, sourced from
  /// [`env_pairs()`](Self::env_pairs) — the same list `build_command()` applies to the real
  /// subprocess. Only includes variables that have been explicitly set (via defaults or builder
  /// methods). Omits `None` values.
  ///
  /// # Why `export`, Not Bare `NAME=VALUE`
  ///
  /// A bare `NAME=VALUE` line only scopes to a command written on the *same* shell input line —
  /// pasted on its own line, it silently sets nothing but a local shell variable that never
  /// reaches the subsequent `claude` invocation. `export` persists for the rest of the shell
  /// session, so this output — and [`describe_full()`](Self::describe_full), which combines it
  /// with the invocation line — remains copy-paste-safe regardless of blank lines or line
  /// ordering between the env block and the command.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let env = ClaudeCommand::new().describe_env();
  ///
  /// assert!( env.contains( "export CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000" ) );
  /// assert!( env.contains( "export CLAUDE_CODE_BASH_TIMEOUT=3600000" ) );
  /// ```
  #[inline]
  #[must_use]
  pub fn describe_env( &self ) -> String {
    self.env_pairs()
      .into_iter()
      .map( | ( key, value ) | format!( "export {key}={value}" ) )
      .collect::< Vec< _ > >()
      .join( "\n" )
  }

  /// Full copy-paste-safe preview block: env-var exports, a blank line, then the invocation line(s).
  ///
  /// SINGLE SOURCE OF TRUTH for preview formatting. Every call site that shows a user a preview of
  /// what will run — `--dry-run`, `--trace`, and the `isolated`/`refresh` credential preview in
  /// `claude_runner::cli::credential` — calls this method rather than combining
  /// [`describe_env()`](Self::describe_env) and [`describe()`](Self::describe) itself. Combining
  /// them ad-hoc at each call site is what previously let the blank-line/export formatting drift
  /// between `--dry-run` and `--trace`; routing every call site through one method makes that
  /// drift structurally impossible.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let full = ClaudeCommand::new().with_message( "hi" ).describe_full();
  /// let mut lines = full.lines();
  ///
  /// assert!( lines.next().unwrap().starts_with( "export CLAUDE_CODE_MAX_OUTPUT_TOKENS=" ) );
  /// assert!( full.contains( "\n\nenv -u CLAUDECODE" ), "blank line must separate env block from invocation" );
  /// ```
  #[inline]
  #[must_use]
  pub fn describe_full( &self ) -> String {
    let env = self.describe_env();
    let command = self.describe();
    if env.is_empty() { command } else { format!( "{env}\n\n{command}" ) }
  }

  /// Execute the Claude Code command and capture output (non-interactive mode)
  ///
  /// This is the SINGLE execution point for non-interactive Claude Code process invocations.
  /// For interactive sessions, use [`execute_interactive`](Self::execute_interactive).
  ///
  /// Blocks without a deadline: `Command::output()` waits until the subprocess exits and
  /// closes its pipes. Callers needing a timeout must use [`spawn_piped`](Self::spawn_piped)
  /// and impose their own deadline with `try_wait` polling plus `kill()` — exactly what
  /// `run_isolated()` does; this method deliberately carries no timeout parameter.
  ///
  /// Returns [`ExecutionOutput`](crate::ExecutionOutput) with stdout, stderr, and exit code.
  ///
  /// # Errors
  ///
  /// Returns error if Claude Code binary not found in PATH or process fails to spawn.
  ///
  /// # Example
  ///
  /// ```no_run
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let result = ClaudeCommand::new()
  ///   .with_max_output_tokens( 128_000 )
  ///   .execute()?;
  /// println!( "{}", result.stdout );
  /// # Ok::<(), Box<dyn std::error::Error>>(())
  /// ```
  // core::io::ErrorKind requires the unstable `core_io` feature (rust-lang/rust#154046) — not usable on stable.
  #[ allow( clippy::std_instead_of_core ) ]
  #[inline]
  pub fn execute( &self ) -> Result< crate::types::ExecutionOutput > {
    if self.dry_run {
      return Ok( crate::types::ExecutionOutput {
        stdout: self.describe_compact(),
        stderr: String::new(),
        exit_code: 0,
      } );
    }

    let mut cmd = self.build_command();

    if let Some( ref path ) = self.stdin_file
    {
      let file = std::fs::File::open( path )
        .map_err( | e | Error::msg( format!( "cannot open stdin file '{}': {e}", path.display() ) ) )?;
      cmd.stdin( std::process::Stdio::from( file ) );
    }
    else if let Some( ref content ) = self.stdin_content
    {
      let file = materialize_stdin_content( content )
        .map_err( | e | Error::msg( format!( "cannot prepare piped stdin content: {e}" ) ) )?;
      cmd.stdin( std::process::Stdio::from( file ) );
    }

    // Fix(BUG-241): map NotFound to an actionable install hint.
    // Root cause: Command::output() on a missing binary returns io::ErrorKind::NotFound
    //   with a raw OS error string ("No such file or directory (os error 2)") — giving
    //   the caller no actionable information about what to install or where.
    // Pitfall: always check e.kind() before formatting the error; NotFound is a distinct
    //   user-fixable condition and must produce a separate message from other spawn failures.
    let output = cmd.output()
      .map_err( |e|
      {
        if e.kind() == io::ErrorKind::NotFound
        {
          Error::msg( "claude binary not found in PATH — install with: npm i -g @anthropic-ai/claude-code" )
        }
        else
        {
          Error::msg( format!( "Failed to execute Claude Code: {e}" ) )
        }
      } )?;

    let stdout = String::from_utf8_lossy( &output.stdout ).to_string();
    let stderr = String::from_utf8_lossy( &output.stderr ).to_string();
    // Fix(BUG-242): use signal_exit_code() so SIGTERM (→143) and SIGKILL (→137) are
    //   preserved instead of collapsed to -1.
    // Root cause: unwrap_or(-1) returns -1 for any signal-killed subprocess on Unix;
    //   callers cannot distinguish a signal kill from any other non-exit condition.
    // Pitfall: code() returns None only for signal kills on Unix — never for a normal exit;
    //   the #[cfg(unix)] branch in signal_exit_code fires exactly in those cases.
    let exit_code = crate::signal_exit_code( &output.status );

    Ok( crate::types::ExecutionOutput { stdout, stderr, exit_code } )
  }

  /// Execute the Claude Code command in interactive mode (TTY attached)
  ///
  /// This method allows Claude Code to take over the terminal for interactive sessions.
  /// Unlike [`execute`](Self::execute), this doesnt capture output and instead lets
  /// Claude Code directly interact with the user's terminal.
  ///
  /// # Errors
  ///
  /// Returns error if Claude Code binary not found in PATH or process fails to spawn.
  ///
  /// # Example
  ///
  /// ```no_run
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let exit_status = ClaudeCommand::new()
  ///   .with_max_output_tokens( 128_000 )
  ///   .execute_interactive()?;
  /// # Ok::<(), Box<dyn std::error::Error>>(())
  /// ```
  // core::io::ErrorKind requires the unstable `core_io` feature (rust-lang/rust#154046) — not usable on stable.
  #[ allow( clippy::std_instead_of_core ) ]
  #[inline]
  pub fn execute_interactive( &self ) -> Result< std::process::ExitStatus > {
    if self.dry_run {
      #[cfg( unix )]
      {
        use std::os::unix::process::ExitStatusExt;
        return Ok( std::process::ExitStatus::from_raw( 0 ) );
      }
      #[cfg( not( unix ) )]
      {
        // On non-Unix, run a no-op command to obtain a success ExitStatus
        let status = std::process::Command::new( "cmd" )
          .args( [ "/C", "exit", "0" ] )
          .status()
          .map_err( |e| Error::msg( format!( "Failed to create dry-run status: {e}" ) ) )?;
        return Ok( status );
      }
    }

    let mut cmd = self.build_command();

    if let Some( ref path ) = self.stdin_file
    {
      let file = std::fs::File::open( path )
        .map_err( | e | Error::msg( format!( "cannot open stdin file '{}': {e}", path.display() ) ) )?;
      cmd.stdin( std::process::Stdio::from( file ) );
    }
    else if let Some( ref content ) = self.stdin_content
    {
      let file = materialize_stdin_content( content )
        .map_err( | e | Error::msg( format!( "cannot prepare piped stdin content: {e}" ) ) )?;
      cmd.stdin( std::process::Stdio::from( file ) );
    }

    // Fix(BUG-241): map NotFound to install hint (mirrors the fix in execute()).
    // Root cause: same as execute() — Command::status() on a missing binary emits
    //   a raw OS error string with no install guidance.
    // Pitfall: both execute() and execute_interactive() must carry this fix; missing
    //   one leaves interactive mode with an unhelpful message.
    let status = cmd.status()
      .map_err( |e|
      {
        if e.kind() == io::ErrorKind::NotFound
        {
          Error::msg( "claude binary not found in PATH — install with: npm i -g @anthropic-ai/claude-code" )
        }
        else
        {
          Error::msg( format!( "Failed to execute Claude Code: {e}" ) )
        }
      } )?;

    Ok( status )
  }

  /// Build the Command instance with all configured parameters
  ///
  /// SINGLE EXECUTION POINT: This is the ONLY location where `Command::new("claude")` appears
  ///
  /// Env vars and typed-field CLI flags come from [`env_pairs()`](Self::env_pairs) and
  /// [`arg_tokens()`](Self::arg_tokens) — the same two lists `describe_env()` and `describe()`
  /// render for display. A new typed-field parameter is added to one of those two methods and
  /// automatically applies here too; there is no separate list to duplicate in this method, so
  /// dry-run/trace cannot structurally diverge from what actually executes.
  #[inline]
  fn build_command( &self ) -> std::process::Command {
    use std::process::Command;

    // SINGLE EXECUTION POINT: This is the ONLY location where `Command::new("claude")` appears
    let mut cmd = Command::new( "claude" );

    // Set working directory if provided
    if let Some( ref dir ) = self.working_directory {
      cmd.current_dir( dir );
    }

    for ( key, value ) in self.env_pairs() {
      cmd.env( key, value );
    }

    for var in self.removed_vars()
    {
      cmd.env_remove( var );
    }

    for token in self.arg_tokens() {
      match token {
        ArgToken::Plain( s ) | ArgToken::Message( s ) => { cmd.arg( s ); }
      }
    }

    cmd
  }
}

/// Materialize in-memory stdin content as an anonymous temp file positioned at offset 0,
/// so it can be handed to `Stdio::from` exactly like `stdin_file` is.
// Fix(BUG-424): give piped (non-`--file`) stdin content a real file descriptor to attach to.
// Root cause: no code path existed to hand a `Vec<u8>` to a child's stdin without an on-disk
//   path (`stdin_file`) or a live pipe; a tempfile is the minimal bridge, and it sidesteps the
//   parent-writes/child-reads pipe deadlock a `Stdio::piped()` + threaded write would risk.
// Pitfall: must seek back to `SeekFrom::Start(0)` after writing — the cursor is left at EOF
//   post-write, and a child reading from EOF sees empty stdin, not the content.
#[ inline ]
fn materialize_stdin_content( content : &[ u8 ] ) -> std::io::Result< std::fs::File >
{
  use std::io::{ Seek, SeekFrom, Write };
  let mut file = tempfile::tempfile()?;
  file.write_all( content )?;
  file.seek( SeekFrom::Start( 0 ) )?;
  Ok( file )
}

/// Query installed Claude Code version.
///
/// Runs `claude --version` and returns trimmed stdout.
/// Returns `None` if binary not found or produces no output.
///
/// # Examples
///
/// ```no_run
/// if let Some( version ) = claude_runner_core::claude_version()
/// {
///   println!( "Claude Code version: {version}" );
/// }
/// ```
#[ inline ]
#[ must_use ]
pub fn claude_version() -> Option< String >
{
  // Route through ClaudeCommand::execute() → build_command() to preserve the
  // single-execution-point invariant (Command::new("claude") must appear exactly once).
  // Fix(issue-claude-version-chrome): with_chrome(None) omits the --chrome flag;
  // Root cause: ClaudeCommand::new() defaults chrome=Some(true) for automation use,
  //             but version queries must not pass browser-context flags.
  // Pitfall: Always override automation defaults for system-query functions.
  let output = ClaudeCommand::new()
    .with_chrome( None )
    .with_args( [ "--version" ] )
    .execute()
    .ok()?;
  let s = output.stdout.trim().to_string();
  if s.is_empty() { None } else { Some( s ) }
}

impl Default for ClaudeCommand {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

// ============================================================================
// Subprocess spawning
// ============================================================================

impl ClaudeCommand {
  /// Spawn the Claude Code process with piped stdout/stderr and return the `Child` handle.
  ///
  /// Unlike [`execute`](Self::execute), this method does **not** wait for the subprocess
  /// to finish. The caller owns the `Child` and is responsible for calling
  /// [`Child::wait`](std::process::Child::wait) or
  /// [`Child::wait_with_output`](std::process::Child::wait_with_output).
  ///
  /// Used by `run_isolated()` to enable timeout-with-kill-and-partial-output handling.
  ///
  /// # Errors
  ///
  /// Returns `io::Error` on spawn failure. Check `e.kind() == ErrorKind::NotFound` to
  /// detect a missing `claude` binary.
  ///
  /// # Example
  ///
  /// ```no_run
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let mut child = ClaudeCommand::new()
  ///   .with_message( "hello" )
  ///   .spawn_piped()?;
  /// let output = child.wait_with_output()?;
  /// # Ok::<(), std::io::Error>(())
  /// ```
  #[ inline ]
  pub fn spawn_piped( &self ) -> std::io::Result< std::process::Child >
  {
    use std::process::Stdio;
    let mut cmd = self.build_command();
    if let Some( ref path ) = self.stdin_file
    {
      let file = std::fs::File::open( path )?;
      cmd.stdin( Stdio::from( file ) );
    }
    else if let Some( ref content ) = self.stdin_content
    {
      cmd.stdin( Stdio::from( materialize_stdin_content( content )? ) );
    }
    else
    {
      cmd.stdin( Stdio::null() );
    }
    cmd.stdout( Stdio::piped() );
    cmd.stderr( Stdio::piped() );
    cmd.spawn()
  }

  /// Spawn the Claude Code process with inherited TTY stdio and return the `Child` handle.
  ///
  /// Unlike [`spawn_piped`](Self::spawn_piped), stdout and stderr are inherited from the
  /// parent process so Claude can use the terminal for interactive output. stdin is
  /// either the provided `--file` content or inherited from the parent TTY.
  ///
  /// The caller owns the `Child` and is responsible for calling
  /// [`Child::wait`](std::process::Child::wait) after killing or waiting for the process.
  ///
  /// Used by `run_interactive` in `claude_runner` when `--timeout > 0` to enable
  /// watchdog-kill while preserving the full TTY experience.
  ///
  /// # Errors
  ///
  /// Returns `io::Error` on spawn failure. Check `e.kind() == ErrorKind::NotFound` to
  /// detect a missing `claude` binary.
  #[ inline ]
  pub fn spawn_tty( &self ) -> std::io::Result< std::process::Child >
  {
    use std::process::Stdio;
    let mut cmd = self.build_command();
    if let Some( ref path ) = self.stdin_file
    {
      let file = std::fs::File::open( path )?;
      cmd.stdin( Stdio::from( file ) );
    }
    else if let Some( ref content ) = self.stdin_content
    {
      cmd.stdin( Stdio::from( materialize_stdin_content( content )? ) );
    }
    // stdout and stderr inherit from parent (TTY passthrough) — no redirection needed.
    cmd.spawn()
  }

  /// Spawn the Claude Code process with TTY passthrough for stdin/stdout but a piped
  /// stderr, returning the `Child` with stderr available for the caller to read/tee.
  ///
  /// Fix(BUG-648): `run_interactive()` (`claude_runner`) had no way to detect claude's own
  /// resume-rejection ("No conversation found to continue") the way `run_print_mode()`'s
  /// BUG-428 fallback does, because [`spawn_tty`](Self::spawn_tty) inherits stderr directly
  /// with no interception point. Piping ONLY stderr (stdin/stdout stay fully inherited,
  /// preserving the real interactive TTY rendering and keystroke input byte-for-byte) lets
  /// the caller tee it: forward each line to the real stderr live while also inspecting it
  /// for the rejection marker, enabling the same one-shot retry-without-`-c` fallback BUG-428
  /// already established for print mode.
  ///
  /// On a real terminal this is not enough: interactive claude prints that rejection to
  /// stdout, so there `spawn_pty()` (feature `pty`) replaces this method (BUG-674). It
  /// remains the spawn for an interactive run whose stdin or stdout is not a terminal, or
  /// whose stdin is redirected — cases a pty relay cannot front.
  ///
  /// # Errors
  ///
  /// Returns `io::Error` on spawn failure. Check `e.kind() == ErrorKind::NotFound` to
  /// detect a missing `claude` binary.
  #[ inline ]
  pub fn spawn_tty_stderr_piped( &self ) -> std::io::Result< std::process::Child >
  {
    use std::process::Stdio;
    let mut cmd = self.build_command();
    if let Some( ref path ) = self.stdin_file
    {
      let file = std::fs::File::open( path )?;
      cmd.stdin( Stdio::from( file ) );
    }
    else if let Some( ref content ) = self.stdin_content
    {
      cmd.stdin( Stdio::from( materialize_stdin_content( content )? ) );
    }
    // stdin/stdout inherit from parent (TTY passthrough); stderr is piped for the caller
    // to tee — see this method's own doc comment.
    cmd.stderr( Stdio::piped() );
    cmd.spawn()
  }

  /// Spawn the Claude Code process on a fresh pseudo-terminal of `size`, for a caller that
  /// relays bytes between it and the operator's real terminal.
  ///
  /// The child's stdin, stdout, and stderr are all the pty slave, so it sees a genuine
  /// terminal on every stream — as under [`spawn_tty`](Self::spawn_tty) — while the caller,
  /// holding the master, sees every byte it prints on any of them. The command is
  /// [`build_command`](Self::build_command)'s, attached verbatim
  /// ([`claude_pty_core::PtySession::spawn_command`]): the same arguments, the same inherited
  /// environment with the same removals, and no pty-side scrub on top.
  ///
  /// A stdin redirect does not apply — the pty is stdin. Check
  /// [`has_stdin_redirect`](Self::has_stdin_redirect) first and use
  /// [`spawn_tty`](Self::spawn_tty) when it is set.
  ///
  /// Fix(BUG-674): interactive claude prints its resume rejection ("No conversation found to
  /// continue") to stdout, which [`spawn_tty_stderr_piped`](Self::spawn_tty_stderr_piped)
  /// leaves inherited, so the BUG-648 fallback built on it never fired on a real terminal.
  /// Root cause: on stdio alone, seeing stdout means piping it, and a piped stdout is a
  /// non-terminal stdout to claude, which changes how it runs; a pty is the only intercept
  /// point that still looks like a terminal to the child.
  /// Pitfall: the environment must stay `build_command()`'s — `PtySession::spawn` would scrub
  /// every `CLAUDE_*` variable (silently dropping the operator's `CLAUDE_CONFIG_DIR`, and with
  /// it their account) and force `TERM`, though the relay's output lands on the operator's
  /// own terminal.
  ///
  /// # Errors
  ///
  /// Returns the underlying `io::Error` unwrapped when `claude` cannot be started — so
  /// `kind() == ErrorKind::NotFound` still identifies a missing binary — or a wrapped
  /// [`claude_pty_core::Error`] when the pty itself cannot be allocated.
  #[ cfg( feature = "pty" ) ]
  #[ inline ]
  pub fn spawn_pty( &self, size : claude_pty_core::WinSize ) -> std::io::Result< claude_pty_core::PtySession >
  {
    claude_pty_core::PtySession::spawn_command( self.build_command(), size ).map_err( | e | match e
    {
      claude_pty_core::Error::Spawn( source ) => source,
      other => io::Error::other( other ),
    } )
  }

  /// Spawn the Claude Code process with a live, held-open bidirectional control channel.
  ///
  /// Unlike [`spawn_piped`](Self::spawn_piped) (write-once/read-at-exit) and
  /// [`spawn_tty`](Self::spawn_tty) (TTY passthrough), this method keeps stdin open for the
  /// lifetime of the returned [`crate::control::ControlSession`], enabling the Agent SDK's
  /// `stream-json` control protocol: mid-session `interrupt`, `setPermissionMode`, and the
  /// other 23 `Query` control methods (task 415).
  ///
  /// # Required configuration
  ///
  /// The control protocol only exists when Claude Code is talking `stream-json` both
  /// directions. Confirmed empirically against a real SDK session (see
  /// `tests/fixtures/sdk_control_capture/argv.json` — task 415 Phase 0): the caller must
  /// configure, before calling this method:
  /// - [`with_input_format`](Self::with_input_format)`( InputFormat::StreamJson )`
  /// - [`with_output_format`](Self::with_output_format)`( OutputFormat::StreamJson )`
  /// - [`with_verbose`](Self::with_verbose)`( true )`
  ///
  /// This method validates their presence and returns a clear error rather than spawning a
  /// process that silently can't speak the control protocol.
  ///
  /// # Errors
  ///
  /// Returns an error if the required flags above are missing, or if the subprocess fails
  /// to spawn (missing `claude` binary, etc.).
  ///
  /// # Example
  ///
  /// ```no_run
  /// use claude_runner_core::{ ClaudeCommand, InputFormat, OutputFormat };
  ///
  /// let session = ClaudeCommand::new()
  ///   .with_input_format( InputFormat::StreamJson )
  ///   .with_output_format( OutputFormat::StreamJson )
  ///   .with_verbose( true )
  ///   .spawn_control_session()?;
  /// session.stream_input( "hello" )?;
  /// # Ok::<(), Box<dyn std::error::Error>>(())
  /// ```
  // core::io::ErrorKind requires the unstable `core_io` feature (rust-lang/rust#154046) — not usable on stable.
  #[ allow( clippy::std_instead_of_core ) ]
  #[ inline ]
  pub fn spawn_control_session( &self ) -> Result< crate::control::ControlSession >
  {
    let has_flag_pair = | flag: &str, value: &str |
    {
      self.args.windows( 2 ).any( | w | w[ 0 ] == flag && w[ 1 ] == value )
    };

    if !has_flag_pair( "--input-format", crate::types::InputFormat::StreamJson.as_str() )
    {
      return Err( Error::msg(
        "spawn_control_session() requires with_input_format( InputFormat::StreamJson ) — \
         the control protocol only works over streaming stdin (see tests/fixtures/sdk_control_capture/)"
      ) );
    }
    if !has_flag_pair( "--output-format", crate::types::OutputFormat::StreamJson.as_str() )
    {
      return Err( Error::msg(
        "spawn_control_session() requires with_output_format( OutputFormat::StreamJson ) — \
         control responses are only emitted in stream-json output mode"
      ) );
    }
    if !self.args.iter().any( | a | a == "--verbose" )
    {
      return Err( Error::msg(
        "spawn_control_session() requires with_verbose( true ) — matches the exact flag \
         combination confirmed working against a real subprocess in Phase 0's capture"
      ) );
    }

    use std::process::Stdio;
    let mut cmd = self.build_command();
    cmd.stdin( Stdio::piped() );
    cmd.stdout( Stdio::piped() );
    cmd.stderr( Stdio::piped() );

    let child = cmd.spawn().map_err( | e |
    {
      if e.kind() == std::io::ErrorKind::NotFound
      {
        Error::msg( "claude binary not found in PATH — install with: npm i -g @anthropic-ai/claude-code" )
      }
      else
      {
        Error::msg( format!( "Failed to spawn control session: {e}" ) )
      }
    } )?;

    crate::control::ControlSession::from_child( child )
  }
}

// ============================================================================
// Testing Support
// ============================================================================
//
// Note: Uses #[doc(hidden)] instead of #[cfg(test)] because integration tests
// in tests/ directory need access to this method. Integration tests compile
// against the public API and cannot see #[cfg(test)] items from the library.

impl ClaudeCommand {
  /// Test helper: Expose built Command for inspection
  ///
  /// **FOR TESTING ONLY** - This method allows integration tests to inspect
  /// the constructed Command without executing it.
  ///
  /// # Why Public?
  ///
  /// Integration tests (in `tests/` directory) need this to verify command
  /// construction. Cannot use `#[cfg(test)]` because integration tests compile
  /// against the public API.
  ///
  /// # Do Not Use in Production
  ///
  /// This method is marked `#[doc(hidden)]` to prevent it from appearing in
  /// public documentation. It should only be used by tests in this crate.
  #[ doc( hidden ) ]
  #[ inline ]
  #[ must_use ]
  pub fn build_command_for_test( &self ) -> std::process::Command {
    self.build_command()
  }
}
