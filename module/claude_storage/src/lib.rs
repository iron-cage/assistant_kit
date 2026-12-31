#![ cfg_attr( doc, doc = include_str!( concat!( env!( "CARGO_MANIFEST_DIR" ), "/", "readme.md" ) ) ) ]

//! # `claude_storage` - CLI Tool for Claude Code Storage
//!
//! Command-line interface for exploring and analyzing Claude Code's filesystem-based storage.
//!
//! ## Overview
//!
//! This crate provides a CLI tool for querying Claude Code's conversation storage at `~/.claude/`.
//! It wraps the `claude_storage_core` library with an interactive REPL and one-shot command interface.
//!
//! **Extraction context**: This is the CLI-focused crate after extracting core library functionality
//! to `claude_storage_core` (2025-11-29). All storage access logic now lives in the core library;
//! this crate provides the command-line interface.
//!
//! ## Usage
//!
//! ### REPL mode (interactive):
//! ```bash
//! cargo run --features cli
//! > .storage.show
//! > .project.list
//! > exit
//! ```
//!
//! ### One-shot mode (scripting):
//! ```bash
//! cargo run --features cli -- .storage.show
//! cargo run --features cli -- .storage.count target::projects
//! ```
//!
//! ## CLI Commands
//!
//! Every command is `.subject.verb` across five subjects: `storage`, `project`,
//! `session`, `session_dir`, and `usage`. `clg .` lists them all grouped by subject,
//! and `clg .<subject>` lists one subject's commands. Frequently typed commands also
//! answer to a one-word shortcut (`.status` runs `.storage.show`). The full registry
//! is `docs/cli/command/readme.md`.
//!
//! ## Library API
//!
//! For programmatic access to Claude Code storage, use the `claude_storage_core` crate directly:
//!
//! ```rust,no_run
//! use claude_storage_core::{ Storage, ProjectId };
//!
//! fn main() -> claude_storage_core::Result< () >
//! {
//!   let storage = Storage::new()?;
//!   for project in storage.list_projects()?
//!   {
//!     println!( "Project: {:?}", project.id() );
//!   }
//!   Ok( () )
//! }
//! ```

#![ doc( html_root_url = "https://docs.rs/claude_storage/latest/claude_storage/" ) ]

// Re-export core library types for convenience
pub use claude_storage_core::
{
  encode_path,
  decode_path,
  Error,
  Result,
  Entry,
  EntryType,
  MessageContent,
  UserMessage,
  AssistantMessage,
  ContentBlock,
  ThinkingMetadata,
  Session,
  Project,
  ProjectId,
  Storage,
  JsonValue,
  parse_json,
  SessionStats,
  GlobalStats,
  ProjectStats,
  stats,
};

/// Absolute path to this crate's command definitions YAML.
///
/// Use in `build.rs` for compile-time aggregation or at runtime for dynamic registration.
pub const COMMANDS_YAML : &str = concat!( env!( "CARGO_MANIFEST_DIR" ), "/unilang.commands.yaml" );

#[ cfg( feature = "cli" ) ]
pub mod cli;

#[ cfg( feature = "cli" ) ]
pub mod cli_main;

#[ cfg( feature = "cli" ) ]
pub use cli::parse_project_parameter;

#[ cfg( feature = "cli" ) ]
/// Register `claude_storage` commands into an existing registry.
///
/// Commands are defined in [`COMMANDS_YAML`] for compile-time aggregation
/// (used by `assistant/build.rs`). This function is provided for API consistency with
/// other Layer 2 crates; the body is intentionally empty because runtime registration of
/// `claude_storage` commands is handled by the build-time YAML aggregation path in `assistant`.
#[ inline ]
pub fn register_commands( _registry : &mut unilang::registry::CommandRegistry ) {}
