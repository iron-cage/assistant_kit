//! `assistant` — agent-agnostic super-app aggregating all coding agent CLI tools.
//!
//! Aggregates commands from all Layer 2 crates:
//! - [`claude_assets`]: asset management (list, install, uninstall, kinds)
//! - [`claude_version`]: version management, settings, processes, status
//! - [`claude_profile`]: account management, credentials, token, usage, paths
//! - [`claude_runner`]: `.claude` AI-assistance command (YAML-based)
//! - [`claude_storage`]: storage exploration commands (YAML-based)
//!
//! # Feature Gate
//!
//! All modules require the `enabled` feature. Without it the crate compiles to an empty
//! shell, which is the intended behaviour for library crates in this workspace.

#![ cfg_attr( not( feature = "enabled" ), allow( unused ) ) ]
#![ warn( missing_docs ) ]
#![ warn( missing_debug_implementations ) ]

#[ cfg( feature = "enabled" ) ]
mod generated
{
  // Body is build.rs output included verbatim — it carries no docs and emits long unseparated
  // PHF hash literals. Scoped to this module so the file-wide attrs the workspace forbids
  // (dep/l1_imp.rulebook.md § Strict Workspace Lint Inheritance) are not needed.
  #![ allow( missing_docs ) ]
  #![ allow( clippy::unreadable_literal ) ]
  // Fix(BUG-614): clippy 1.100.1's `used_underscore_items` flags every
  // generated `_<NAME>` static — unilang's generate_static_registry_source()
  // prefixes names with `_` by its own published-crate convention; this
  // workspace has no control over that naming and no local fork to patch.
  // Pitfall: don't try to rename individual generated statics via a build.rs
  // string-patch like the existing show_version_in_help workaround above —
  // the names are PHF-map keys internally cross-referenced elsewhere in the
  // same generated source, so a partial rename risks silently breaking a
  // lookup rather than just a lint.
  #![ allow( clippy::used_underscore_items ) ]
  include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );
}
#[ cfg( feature = "enabled" ) ]
use generated::AGGREGATED_COMMANDS;

#[ cfg( feature = "enabled" ) ]
mod cli
{
  use super::AGGREGATED_COMMANDS;
  use claude_version::adapter::{ argv_to_unilang_tokens, HelpMode };
  use unilang::data::{ CommandDefinition, ErrorCode, ErrorData, OutputData };
  use unilang::interpreter::{ ExecutionContext, Interpreter };
  use unilang::parser::{ Parser, UnilangParserOptions };
  use unilang::phf;
  use unilang::registry::CommandRegistry;
  use unilang::semantic::{ SemanticAnalyzer, VerifiedCommand };

  /// Map a unilang error to the appropriate exit code.
  pub( super ) fn exit_code_for( e : &unilang::error::Error ) -> i32
  {
    if let unilang::error::Error::Execution( ref data ) = e
    {
      match data.code
      {
        ErrorCode::InternalError | ErrorCode::CommandNotImplemented => 2,
        _ => 1,
      }
    }
    else
    {
      1
    }
  }

  /// Stub for `.claude` and `.claude.help` — subprocess routing is out of scope for `ast`.
  // Always-Ok stub, but the Result return is fixed by unilang's CommandRoutine signature.
  #[ allow( clippy::unnecessary_wraps ) ]
  fn claude_stub_routine( _cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
  {
    Ok( OutputData::new( "For Claude Code execution, use clr directly.\n".to_string(), "text" ) )
  }

  /// Register static YAML-sourced commands (runner, storage, journal) into the registry.
  ///
  /// Skips duplicates silently — a name an earlier `register_commands()` call
  /// already claimed keeps that first registration (see `build_registry()`).
  /// A storage YAML command is routed only when keyed here, and all 16 are.
  /// `clg`'s one-word shortcuts stay out of `ast`: only `clg`'s own argv rewrite
  /// resolves them.
  fn register_static_commands( registry : &mut CommandRegistry )
  {
    type RoutineFn = fn( VerifiedCommand, ExecutionContext ) -> Result< OutputData, ErrorData >;

    let routines : phf::Map< &'static str, RoutineFn > = phf::phf_map!
    {
      ".claude"              => claude_stub_routine,
      ".claude.help"         => claude_stub_routine,
      ".storage.show"        => claude_storage::cli::status_routine,
      ".storage.count"       => claude_storage::cli::count_routine,
      ".project.list"        => claude_storage::cli::projects_routine,
      ".project.show"        => claude_storage::cli::project_show_routine,
      ".session.show"        => claude_storage::cli::session_show_routine,
      ".session.search"      => claude_storage::cli::search_routine,
      ".session.export"      => claude_storage::cli::export_routine,
      ".session.tail"        => claude_storage::cli::tail_routine,
      ".session.locate"      => claude_storage::cli::session_path_routine,
      // Fix(BUG-001): keys must match the YAML command names exactly — the loop
      // below looks up AGGREGATED_COMMANDS' YAML-sourced names in this map.
      // Root cause: keys were ".path"/".exists" while claude_storage's YAML names
      // them ".project.path"/".project.exists"; the lookup missed, so both
      // routines were compiled but never registered (dead commands listed in help).
      // Pitfall: claude_storage::register_commands() is a no-op — YAML aggregation
      // + this map is the ONLY path storage commands reach the registry through;
      // a key/name mismatch here silently drops the command with no error.
      ".project.locate"      => claude_storage::cli::project_path_routine,
      ".project.exists"      => claude_storage::cli::project_exists_routine,
      ".session_dir.locate"  => claude_storage::cli::session_dir_routine,
      ".session_dir.ensure"  => claude_storage::cli::session_ensure_routine,
      ".usage.list"          => claude_storage::cli::usage_routine,
      ".usage.aggregate"     => claude_storage::cli::rollup_routine,
      ".usage.price"         => claude_storage::cli::cost_routine,
      ".journal.list"        => claude_journal_viewer::routines::list_routine,
      ".journal.tail"        => claude_journal_viewer::routines::tail_routine,
      ".journal.stats"       => claude_journal_viewer::routines::stats_routine,
      ".journal.search"      => claude_journal_viewer::routines::search_routine,
      ".journal.serve"       => claude_journal_viewer::routines::serve_routine,
      ".journal.prune"       => claude_journal_viewer::routines::prune_routine,
      ".journal.status"      => claude_journal_viewer::routines::status_routine,
      ".journal.export"      => claude_journal_viewer::routines::export_routine,
    };

    for ( name, static_cmd ) in AGGREGATED_COMMANDS.entries()
    {
      if let Some( &routine ) = routines.get( *name )
      {
        let cmd : CommandDefinition = ( *static_cmd ).into();
        // Silently skip duplicates — the earlier registration wins
        let _ = registry.register_with_routine( &cmd, Box::new( routine ) );
      }
    }
  }

  pub( super ) fn build_registry() -> CommandRegistry
  {
    let mut registry = CommandRegistry::new();
    // Registration order determines first-wins precedence for overlapping command names.
    // After plan-005: account commands live exclusively in claude_profile; no overlap with claude_version.
    claude_assets::register_commands( &mut registry );
    claude_version::register_commands( &mut registry );
    claude_profile::register_commands( &mut registry );
    claude_runner::register_commands( &mut registry );
    claude_storage::register_commands( &mut registry );
    claude_journal_viewer::register_commands( &mut registry );
    register_static_commands( &mut registry );
    registry
  }

  // 54 commands across 9 groups — data construction cannot be split further.
  #[ allow( clippy::too_many_lines ) ]
  fn print_usage( binary : &str )
  {
    use cli_fmt::help::*;

    let mut data    = CliHelpData::default();
    data.binary     = binary.to_string();
    data.tagline    = "Claude Code super-app: manage versions, accounts, assets, storage, and processes.".to_string();
    data.groups     = vec!
      [
        CommandGroup
        {
          name    : "Asset Management".to_string(),
          entries : vec!
          [
            CommandEntry { name : ".list".to_string(),      desc : "List available and installed Claude Code artifacts".to_string() },
            CommandEntry { name : ".install".to_string(),   desc : "Install a named artifact via symlink into .claude/<kind>/".to_string() },
            CommandEntry { name : ".uninstall".to_string(), desc : "Remove an installed artifact symlink from .claude/<kind>/".to_string() },
            CommandEntry { name : ".kinds".to_string(),     desc : "Show all artifact kinds with source and target path mappings".to_string() },
          ],
        },
        CommandGroup
        {
          name    : "Version Management".to_string(),
          entries : vec!
          [
            CommandEntry { name : ".version.show".to_string(),    desc : "Show current Claude Code version".to_string() },
            CommandEntry { name : ".version.install".to_string(), desc : "Install a specific Claude Code version".to_string() },
            CommandEntry { name : ".version.guard".to_string(),   desc : "Guard minimum version requirement".to_string() },
            CommandEntry { name : ".version.list".to_string(),    desc : "List version aliases or release history (mode::)".to_string() },
          ],
        },
        CommandGroup
        {
          name    : "Settings & Config".to_string(),
          entries : vec!
          [
            CommandEntry { name : ".settings.show".to_string(), desc : "Display current settings".to_string() },
            CommandEntry { name : ".settings.get".to_string(),  desc : "Get a specific setting value".to_string() },
            CommandEntry { name : ".settings.set".to_string(),  desc : "Set a specific setting value".to_string() },
            CommandEntry { name : ".config".to_string(),        desc : "Show configuration paths and state".to_string() },
          ],
        },
        CommandGroup
        {
          name    : "Process Lifecycle".to_string(),
          entries : vec!
          [
            CommandEntry { name : ".status".to_string(),         desc : "Show overall system status".to_string() },
            CommandEntry { name : ".ps".to_string(),      desc : "List running Claude processes".to_string() },
            CommandEntry { name : ".ps.kill".to_string(), desc : "Kill running Claude processes".to_string() },
          ],
        },
        CommandGroup
        {
          name    : "Account Management".to_string(),
          entries : vec!
          [
            CommandEntry { name : ".credentials.status".to_string(), desc : "Show credential status".to_string() },
            CommandEntry { name : ".accounts".to_string(),           desc : "List all configured accounts".to_string() },
            CommandEntry { name : ".account.limits".to_string(),     desc : "Show account rate limits".to_string() },
            CommandEntry { name : ".account.save".to_string(),       desc : "Save account credentials".to_string() },
            CommandEntry { name : ".account.use".to_string(),        desc : "Switch active account".to_string() },
            CommandEntry { name : ".account.delete".to_string(),     desc : "Remove an account".to_string() },
            CommandEntry { name : ".account.relogin".to_string(),    desc : "Re-authenticate an account".to_string() },
            CommandEntry { name : ".account.renewal".to_string(),    desc : "Show account renewal info".to_string() },
            CommandEntry { name : ".account.inspect".to_string(),    desc : "Inspect account details".to_string() },
          ],
        },
        CommandGroup
        {
          name    : "Token & Model".to_string(),
          entries : vec!
          [
            CommandEntry
            {
              name : ".model".to_string(),
              desc : "Show or set active model".to_string(),
            },
            CommandEntry
            {
              name : ".token.status".to_string(),
              desc : "Show token/usage status".to_string(),
            },
            CommandEntry
            {
              name : ".paths".to_string(),
              desc : "Show profile filesystem paths".to_string(),
            },
            CommandEntry
            {
              name : ".usage".to_string(),
              desc : "Show live rate-limit quota for all saved accounts".to_string(),
            },
          ],
        },
        CommandGroup
        {
          name    : "Storage Query".to_string(),
          entries : vec!
          [
            CommandEntry
            {
              name : ".storage.show".to_string(),
              desc : "Show storage summary (projects, sessions, entries)".to_string(),
            },
            CommandEntry
            {
              name : ".storage.count".to_string(),
              desc : "Count sessions or entries matching criteria".to_string(),
            },
            CommandEntry
            {
              name : ".project.list".to_string(),
              desc : "List all known projects with session counts".to_string(),
            },
            CommandEntry
            {
              name : ".project.show".to_string(),
              desc : "Show a project's summary and its latest session's tail".to_string(),
            },
            CommandEntry
            {
              name : ".project.locate".to_string(),
              desc : "Print the filesystem path of a project directory".to_string(),
            },
            CommandEntry
            {
              name : ".project.exists".to_string(),
              desc : "Check whether a project has any sessions".to_string(),
            },
            CommandEntry
            {
              name : ".session.show".to_string(),
              desc : "Display entries from a specific session".to_string(),
            },
            CommandEntry
            {
              name : ".session.tail".to_string(),
              desc : "Print last N conversation turns for current directory".to_string(),
            },
            CommandEntry
            {
              name : ".session.search".to_string(),
              desc : "Search conversation content across sessions".to_string(),
            },
            CommandEntry
            {
              name : ".session.export".to_string(),
              desc : "Export session data in various formats".to_string(),
            },
            CommandEntry
            {
              name : ".session.locate".to_string(),
              desc : "Print a session .jsonl file path (latest, session:: UUID, or fork topic::)"
                     .to_string(),
            },
            CommandEntry
            {
              name : ".session_dir.locate".to_string(),
              desc : "Print the filesystem path of a session directory".to_string(),
            },
            CommandEntry
            {
              name : ".session_dir.ensure".to_string(),
              desc : "Ensure a session directory exists (create if missing)".to_string(),
            },
            CommandEntry
            {
              name : ".usage.list".to_string(),
              desc : "Per-session usage table — turns, tokens, cache, duration, dir".to_string(),
            },
            CommandEntry
            {
              name : ".usage.aggregate".to_string(),
              desc : "Grouped/filtered/sorted/projected token-usage table".to_string(),
            },
            CommandEntry
            {
              name : ".usage.price".to_string(),
              desc : "Per-conversation cost table with agent sessions folded in".to_string(),
            },
          ],
        },
        CommandGroup
        {
          name    : "Journal Viewing".to_string(),
          entries : vec!
          [
            CommandEntry { name : ".journal.list".to_string(),   desc : "List CLR journal events (table or JSON)".to_string() },
            CommandEntry { name : ".journal.tail".to_string(),   desc : "Follow CLR journal events in real-time (use clj .tail)".to_string() },
            CommandEntry { name : ".journal.stats".to_string(),  desc : "Show CLR journal aggregate statistics".to_string() },
            CommandEntry { name : ".journal.search".to_string(), desc : "Search CLR journal events by pattern".to_string() },
            CommandEntry { name : ".journal.serve".to_string(),  desc : "Start web viewer for CLR journal (use clj .serve)".to_string() },
            CommandEntry { name : ".journal.prune".to_string(),  desc : "Delete old CLR journal files".to_string() },
            CommandEntry { name : ".journal.status".to_string(), desc : "Show CLR journal health: file count, size, dates".to_string() },
            CommandEntry { name : ".journal.export".to_string(), desc : "Export CLR journal events to a file".to_string() },
          ],
        },
        CommandGroup
        {
          name    : "System".to_string(),
          entries : vec!
          [
            CommandEntry { name : ".claude".to_string(),      desc : "Show Claude Code runtime info".to_string() },
            CommandEntry { name : ".claude.help".to_string(), desc : "Show Claude Code built-in help".to_string() },
          ],
        },
      ];
    data.options = vec!
      [
        OptionEntry { name : "kind::KIND".to_string(),   desc : "Artifact kind filter".to_string() },
        OptionEntry { name : "name::NAME".to_string(),   desc : "Artifact or account name".to_string() },
        OptionEntry { name : "format::FMT".to_string(),  desc : "Output format (text, json)".to_string() },
        OptionEntry { name : "session::ID".to_string(),  desc : "Target session identifier".to_string() },
        OptionEntry { name : "project::ID".to_string(),  desc : "Target project identifier".to_string() },
        OptionEntry { name : "limit::N".to_string(),     desc : "Maximum entries to return".to_string() },
        OptionEntry { name : "query::TEXT".to_string(),  desc : "Search query string".to_string() },
      ];
    data.examples = vec!
      [
        ExampleEntry { invocation : format!( "{binary} .status" ),                                    desc : None },
        ExampleEntry { invocation : format!( "{binary} .version.show" ),                              desc : None },
        ExampleEntry { invocation : format!( "{binary} .accounts" ),                                  desc : None },
        ExampleEntry { invocation : format!( "{binary} .list kind::rule" ),                           desc : None },
        ExampleEntry { invocation : format!( "{binary} .session.search query::\"error handling\"" ),  desc : None },
      ];
    print!( "{}", CliHelpTemplate::new( CliHelpStyle::default(), data ).render() );
  }

  pub( super ) fn run( argv : &[ String ] )
  {
    let binary = std::env::args()
    .next()
    .as_deref()
    .and_then( | p | std::path::Path::new( p ).file_name() )
    .and_then( | n | n.to_str() )
    .unwrap_or( "ast" )
    .to_owned();

    let ( tokens, help_mode ) = match argv_to_unilang_tokens( argv )
    {
      Ok( r )  => r,
      Err( e ) =>
      {
        eprintln!( "Error: {e}" );
        std::process::exit( 1 );
      }
    };

    match help_mode
    {
      HelpMode::Global =>
      {
        print_usage( &binary );
        std::process::exit( 0 );
      }
      HelpMode::Command( name ) =>
      {
        let registry = build_registry();
        claude_version::print_command_help( &name, &registry );
        std::process::exit( 0 );
      }
      HelpMode::None => {}
    }

    let registry = build_registry();

    let parser = Parser::new( UnilangParserOptions::default() );
    let instruction = match parser.parse_from_argv( &tokens )
    {
      Ok( i )  => i,
      Err( e ) =>
      {
        eprintln!( "Error: {e}" );
        std::process::exit( 1 );
      }
    };

    let instructions = [ instruction ];
    let analyzer     = SemanticAnalyzer::new( &instructions, &registry );
    let commands = match analyzer.analyze()
    {
      Ok( cmds ) => cmds,
      Err( e )   =>
      {
        eprintln!( "Error: {e}" );
        std::process::exit( exit_code_for( &e ) );
      }
    };

    let interpreter = Interpreter::new( &commands, &registry );
    let mut context = ExecutionContext::default();
    match interpreter.run( &mut context )
    {
      Ok( outputs ) =>
      {
        for out in outputs
        {
          print!( "{}", out.content );
        }
      }
      Err( e ) =>
      {
        eprintln!( "Error: {e}" );
        std::process::exit( exit_code_for( &e ) );
      }
    }
  }
}

#[ cfg( feature = "enabled" ) ]
/// Run the `ast`/`assistant` CLI.
///
/// Entry point shared by the `ast` and `assistant` binary targets.
#[ inline ]
pub fn run_cli()
{
  let argv : Vec< String > = std::env::args().skip( 1 ).collect();
  cli::run( &argv );
}
