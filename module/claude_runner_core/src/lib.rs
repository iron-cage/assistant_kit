#![ cfg_attr( doc, doc = include_str!( concat!( env!( "CARGO_MANIFEST_DIR" ), "/", "readme.md" ) ) ) ]

//! Claude Code CLI Launcher
//!
//! General-purpose library for executing Claude Code CLI commands
//! programmatically with full parameter control.
//!
//! # Quick Start
//!
//! ```no_run
//! use claude_runner_core::ClaudeCommand;
//!
//! let cmd = ClaudeCommand::new()
//!   .with_working_directory( "/tmp/work" )
//!   .with_max_output_tokens( 128_000 );
//!
//! let output = cmd.execute()?;
//! println!( "{}", output.stdout );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Architecture
//!
//! - **Single execution point:** All commands go through `execute()`
//! - **Builder pattern:** Configuration via chainable `with_*()` methods
//! - **Private fields:** Can't construct with struct literals
//! - **No session logic:** Pure execution, no state management
//!
//! # Migration: Old Way Impossible
//!
//! This crate enforces the new builder pattern at compile time. Old patterns
//! from the deprecated API are impossible:
//!
//! ## Old Pattern 1: Factory Method (Doesn't Exist)
//!
//! ```compile_fail
//! use claude_runner_core::ClaudeCommand;
//!
//! // ERROR: generate() method doesn't exist
//! let cmd = ClaudeCommand::generate("/tmp", "msg", 1000, Strategy::Fresh);
//! ```
//!
//! ## Old Pattern 2: Direct Construction (Fields Private)
//!
//! ```compile_fail
//! use claude_runner_core::ClaudeCommand;
//! use std::path::PathBuf;
//!
//! // ERROR: fields are private
//! let cmd = ClaudeCommand {
//!   working_directory: Some(PathBuf::from("/tmp")),
//!   max_output_tokens: Some(128_000),
//!   continue_conversation: false,
//!   message: None,
//!   args: vec![],
//! };
//! ```
//!
//! ## New Pattern: Builder Only
//!
//! ```no_run
//! use claude_runner_core::ClaudeCommand;
//!
//! // the ONLY way to construct ClaudeCommand
//! let output = ClaudeCommand::new()
//!   .with_working_directory( "/tmp" )
//!   .with_max_output_tokens( 128_000 )
//!   .execute()?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! See `docs/` for complete documentation — `docs/feature/` for behavior,
//! `docs/api/` for the signature contract, `docs/invariant/` for what must hold.

mod command;
mod config_path;
mod control;
pub mod fanout;
mod exit_code;
mod isolated;
mod profile;
mod types;
pub mod process;
#[ cfg( feature = "ps_table" ) ]
pub mod ps_table;
pub mod session_dir;

pub use crate::command::{ ClaudeCommand, claude_version, DEFAULT_COMPACT_WINDOW };
pub use crate::config_path::{
  user_config_path, user_config_path_from,
  user_yaml_path, user_yaml_path_from, project_yaml_path, project_yaml_path_from,
};
pub use crate::control::ControlSession;
pub use crate::exit_code::signal_exit_code;
pub use crate::fanout::{ run_bounded, FanoutOutcome, SPAWN_FAILED_EXIT_CODE };
pub use crate::isolated::{ IsolatedModel, IsolatedRunResult, RunnerError, DEFAULT_MODEL, ISOLATED_CLAUDE_MD, REFRESH_DEFAULT_MODEL };
pub use crate::profile::{
  ProfileScope, scope_target_path,
  read_profile_field, read_default_profile_name, profile_names, profile_names_in_scope,
  write_profile_field, remove_profile_field, remove_profile, write_default_profile,
};
pub use crate::types::{
  AccountInfo, ActionMode, ContextUsageResult, EffortLevel, ErrorKind, ExecutionOutput,
  InitializeResult, InputFormat, LogLevel, McpPermissionOverrideMode, McpServerStatusEntry,
  OutputFormat, PermissionMode, ReadFileEncoding, ReadFileResult, ReloadPluginsResult,
  ReloadSkillsResult, RewindFilesResult, SetMcpPermissionModeOverrideResult, SetMcpServersResult,
  ThinkingDisplay,
};
pub use crate::session_dir::{ SessionManager, Strategy };

/// Re-export of [`crate::isolated::run_isolated`].
///
/// # Warning
///
/// Do NOT call `run_isolated()` directly for credential refresh.
/// Use `claude_profile_core::account::refresh_account_token()` instead.
/// See invariant 008: `claude_profile/docs/invariant/008_single_token_refresh_entry.md`.
#[ cfg( feature = "enabled" ) ]
pub use crate::isolated::run_isolated;

/// Re-export of [`crate::isolated::run_isolated_ext`].
///
/// Extended variant that accepts `compact_window: Option<u32>` — use when you need to
/// suppress `CLAUDE_CODE_AUTO_COMPACT_WINDOW` (`None`) or override the 400K default.
///
/// # Warning
///
/// Do NOT call this directly for credential refresh. See [`run_isolated`] warning.
#[ cfg( feature = "enabled" ) ]
pub use crate::isolated::run_isolated_ext;

/// Re-export of [`crate::isolated::resolve_isolated_default_model`].
///
/// Resolves `IsolatedModel::Default`'s model preference across both tiers:
/// project `.clr.toml` → the user `config.toml` located by [`user_config_path`]
/// (`$CLR_CONFIG_DIR/config.toml`, else `~/.clr/config.toml`).
/// Returns `None` if nothing is set at either tier, or if no user tier is located,
/// in which case the project file isn't read either. Used by `run_isolated_ext()`'s
/// `IsolatedModel::Default` match arm and by `clr isolated`'s entry in `claude_runner`.
#[ cfg( feature = "enabled" ) ]
pub use crate::isolated::resolve_isolated_default_model;
