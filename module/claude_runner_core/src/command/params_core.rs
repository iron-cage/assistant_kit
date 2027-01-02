//! Tier 1 critical parameters for `ClaudeCommand` builder.
//!
//! Contains `with_*` methods for parameters that have different defaults
//! from the standard Claude Code CLI (automation-blocker fixes).

use super::ClaudeCommand;
use std::path::PathBuf;

impl ClaudeCommand {
  /// Set working directory for Claude Code execution
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_working_directory("/home/user/project");
  /// ```
  #[inline]
  #[must_use]
  pub fn with_working_directory<P: Into<PathBuf>>( mut self, dir: P ) -> Self {
    self.working_directory = Some( dir.into() );
    self
  }

  /// Set maximum output tokens (default: 128,000)
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_max_output_tokens(128_000);
  /// ```
  #[inline]
  #[must_use]
  pub fn with_max_output_tokens( mut self, tokens: u32 ) -> Self {
    self.max_output_tokens = Some( tokens );
    self
  }

  /// Enable conversation continuation
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_continue_conversation(true);
  /// ```
  #[inline]
  #[must_use]
  pub fn with_continue_conversation( mut self, continue_: bool ) -> Self {
    self.continue_conversation = continue_;
    self
  }

  /// Set message to send to Claude
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_message("Explain this code");
  /// ```
  #[inline]
  #[must_use]
  pub fn with_message<S: Into<String>>( mut self, message: S ) -> Self {
    self.message = Some( message.into() );
    self
  }

  /// Add a single argument to the command
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_arg("--dangerously-skip-permissions");
  /// ```
  #[inline]
  #[must_use]
  pub fn with_arg<S: Into<String>>( mut self, arg: S ) -> Self {
    self.args.push( arg.into() );
    self
  }

  /// Override the `HOME` environment variable for process isolation
  ///
  /// Sets `HOME=<path>` on the spawned process, directing it to use a different
  /// home directory. Used by `run_isolated()` to prevent credential contamination.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_home( std::path::Path::new( "/tmp/isolated_home" ) );
  /// ```
  #[ inline ]
  #[ must_use ]
  pub fn with_home( mut self, path : &std::path::Path ) -> Self
  {
    self.home_override = Some( path.to_owned() );
    self
  }

  /// Configure the command for home-isolated subprocess invocations.
  ///
  /// Suppresses `--chrome` injection — chrome is not needed for credential-only
  /// subprocesses and adds unnecessary overhead (AC-41) — and strips credential/endpoint
  /// override env vars (`ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CONFIG_DIR`, …)
  /// from the subprocess environment, so the subprocess authenticates only with the isolated
  /// `HOME`'s credentials file. See `ISOLATION_REMOVED_VARS` in `command/mod.rs`.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_home( std::path::Path::new( "/tmp/isolated" ) )
  ///   .with_home_isolation();
  /// assert!( cmd.describe().contains( "-u ANTHROPIC_API_KEY" ) );
  /// ```
  #[ inline ]
  #[ must_use ]
  pub fn with_home_isolation( self ) -> Self
  {
    let mut cmd = self.with_chrome( None );
    cmd.home_isolation = true;
    cmd
  }

  /// Add multiple arguments to the command
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_args(vec!["--dangerously-skip-permissions", "-c"]);
  /// ```
  #[inline]
  #[must_use]
  pub fn with_args<I, S>( mut self, args: I ) -> Self
  where
    I: IntoIterator<Item = S>,
    S: Into<String>,
  {
    self.args.extend( args.into_iter().map( Into::into ) );
    self
  }

  /// Set default bash command timeout in milliseconds
  ///
  /// Default: 3,600,000 ms (1 hour). Standard default: 120,000 ms (2 minutes).
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_bash_timeout_ms(3_600_000);  // 1 hour
  /// ```
  #[inline]
  #[must_use]
  pub fn with_bash_timeout_ms( mut self, timeout_ms: u32 ) -> Self {
    self.bash_default_timeout_ms = Some( timeout_ms );
    self
  }

  /// Set maximum bash command timeout in milliseconds
  ///
  /// Default: 7,200,000 ms (2 hours). Standard default: 600,000 ms (10 minutes).
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_bash_max_timeout_ms(7_200_000);  // 2 hours
  /// ```
  #[inline]
  #[must_use]
  pub fn with_bash_max_timeout_ms( mut self, timeout_ms: u32 ) -> Self {
    self.bash_max_timeout_ms = Some( timeout_ms );
    self
  }

  /// Enable or disable auto-continue mode
  ///
  /// Default: true. Standard default: false.
  /// When true, enables programmatic automation without manual prompts.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_auto_continue(true);
  /// ```
  #[inline]
  #[must_use]
  pub fn with_auto_continue( mut self, auto_continue: bool ) -> Self {
    self.auto_continue = Some( auto_continue );
    self
  }

  /// Set a file whose content is piped to the subprocess stdin
  ///
  /// When set, `execute()` and `execute_interactive()` open the file and
  /// attach it to the subprocess's standard input via `Stdio::from(file)`.
  /// The file is opened at execution time — not at builder time — so dry-run
  /// mode does not check file existence.
  ///
  /// # Example
  ///
  /// ```no_run
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_stdin_file( std::path::PathBuf::from( "/tmp/input.txt" ) );
  /// ```
  #[ inline ]
  #[ must_use ]
  pub fn with_stdin_file( mut self, path : std::path::PathBuf ) -> Self
  {
    self.stdin_file = Some( path );
    self
  }

  /// Set raw bytes to be piped to the subprocess stdin
  ///
  /// When set (and `stdin_file` is absent), each spawn method materializes the
  /// content into an anonymous temp file and attaches it to the subprocess's
  /// standard input via `Stdio::from(file)`. `stdin_file` always takes priority
  /// over `stdin_content` when both are set.
  ///
  /// # Example
  ///
  /// ```no_run
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_stdin_content( b"piped content".to_vec() );
  /// ```
  #[ inline ]
  #[ must_use ]
  pub fn with_stdin_content( mut self, content : Vec< u8 > ) -> Self
  {
    self.stdin_content = Some( content );
    self
  }

  /// Whether a stdin redirect is configured — via [`with_stdin_file`](Self::with_stdin_file)
  /// or [`with_stdin_content`](Self::with_stdin_content), even empty content.
  ///
  /// A redirect makes the subprocess's stdin a file rather than a terminal, which
  /// `spawn_pty()` (feature `pty`) cannot honor: there, the pty *is* stdin. Callers choosing
  /// between a pty relay and [`spawn_tty`](Self::spawn_tty) branch on this.
  #[ inline ]
  #[ must_use ]
  pub fn has_stdin_redirect( &self ) -> bool
  {
    self.stdin_file.is_some() || self.stdin_content.is_some()
  }

  /// Control whether `CLAUDECODE` is removed from the subprocess environment
  ///
  /// Default: `true` (removes `CLAUDECODE`). Set to `false` to preserve
  /// the variable in the subprocess, e.g. when the subprocess needs to
  /// detect it is running inside a Claude Code session.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_unset_claudecode( false );
  /// ```
  #[ inline ]
  #[ must_use ]
  pub fn with_unset_claudecode( mut self, unset : bool ) -> Self
  {
    self.unset_claudecode = unset;
    self
  }

  /// Enable or disable telemetry
  ///
  /// Default: false. Standard default: true.
  /// Disables usage data collection in automation contexts.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_telemetry(false);
  /// ```
  #[inline]
  #[must_use]
  pub fn with_telemetry( mut self, telemetry: bool ) -> Self {
    self.telemetry = Some( telemetry );
    self
  }

  /// Set auto-compaction window in tokens (default: `Some(400_000)`)
  ///
  /// Controls `CLAUDE_CODE_AUTO_COMPACT_WINDOW`. The default `Some(400_000)` prevents
  /// accidental use of extended 1M windows in automation contexts.
  /// Pass `None` to suppress the env var entirely (defers to model native window).
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_compact_window( None );  // use model native window (up to 1M for extended)
  /// ```
  #[inline]
  #[must_use]
  pub fn with_compact_window( mut self, tokens: Option<u32> ) -> Self {
    self.compact_window = tokens;
    self
  }

  /// Set print-mode background-task wait ceiling in milliseconds
  ///
  /// Default: `0`. Standard `claude` default: 600,000 ms (10 minutes).
  ///
  /// Controls `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS`. This is a ceiling on the
  /// forced-sweep path, not a wait duration: `0` disables that ceiling entirely,
  /// so `claude`'s own process waits *indefinitely* for outstanding background
  /// Agent/Workflow dispatches to finish rather than force-sweeping them after a
  /// bound — the opposite of "exit immediately." Plain background Bash tasks are
  /// unaffected (they use a separate, fixed ~5s grace period). `clr` defaults this
  /// to `0` because it bounds total print-mode runtime itself, at the wrapper
  /// level, via its own outer deadline+kill watchdog (`run_print_mode()`'s
  /// `DEFAULT_PRINT_TIMEOUT_SECS`) — leaving the binary's own ceiling active would
  /// just race a second, redundant bound against that outer watchdog.
  ///
  /// # Example
  ///
  /// ```
  /// use claude_runner_core::ClaudeCommand;
  ///
  /// let cmd = ClaudeCommand::new()
  ///   .with_print_bg_wait_ceiling_ms(600_000);  // opt back into the binary's own 10-minute wait
  /// ```
  #[inline]
  #[must_use]
  pub fn with_print_bg_wait_ceiling_ms( mut self, ceiling_ms: u32 ) -> Self {
    // Fix(BUG-430): this doc comment previously described 0 as "exit immediately, no wait"
    // Root cause: standalone docs (072_/007_/131_print_bg_wait_ceiling_ms.md) were corrected in
    //             an earlier, untracked session, but the correction never propagated back to
    //             this source-level comment
    // Pitfall: a "default: X (meaning Y)" comment is a factual claim about runtime behavior, not
    //          just a value label — verify double-negative/inverted-guard semantics against the
    //          actual decompiled mechanism, not against what the previous comment said
    self.print_bg_wait_ceiling_ms = Some( ceiling_ms );
    self
  }
}
