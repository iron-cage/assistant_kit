//! Binary entry point logic shared by the `claude_storage` and `clg` targets.
//!
//! This module exists to give each `[[bin]]` target a unique source file
//! (eliminating the Cargo "same file in multiple targets" warning) while
//! keeping the REPL and one-shot pipeline in a single compiled location.
// BUG-662 — how a failed routine's exit code reaches the one-shot exit

use core::fmt::Write as _;
use std::{ collections::HashMap, env, io::{ self, Write }, process };
use crate::cli;
use unilang::prelude::*;
use unilang::phf;

// Include compile-time generated static commands (produced by build.rs).
// Lint suppression is scoped to the generated module — file-wide attrs are forbidden
// by dep/l1_imp.rulebook.md § Strict Workspace Lint Inheritance.
mod generated
{
  #![ allow( missing_docs ) ]
  #![ allow( clippy::unreadable_literal ) ]
  // unilang's codegen names every static command definition with a leading underscore
  // (e.g. `_COST_CMD`) and then references it from the aggregated lookup table — the
  // exact mismatch this lint flags. The naming comes from `unilang::multi_yaml`'s
  // `generate_static_registry_source()` (external crate, not vendored here), so it
  // can't be changed from this repo; suppressing it here, scoped to just the
  // generated module, is this project's established pattern for codegen lint noise
  // (see the two `allow`s above).
  #![ allow( clippy::used_underscore_items ) ]
  include!( concat!( env!( "OUT_DIR" ), "/static_commands.rs" ) );
}
use generated::AGGREGATED_COMMANDS;

/// Every command subject with its help heading, in display order.
///
/// The one declaration of the subjects: `print_usage()` groups the listing by
/// it, and namespace help (`clg .session`) recognizes a Subject Token by it.
/// Which commands belong to a subject is read from the registry, never listed here.
const SUBJECTS : &[ ( &str, &str ) ] =
&[
  ( "storage",     "Storage" ),
  ( "project",     "Project" ),
  ( "session",     "Session" ),
  ( "session_dir", "Session directory" ),
  ( "usage",       "Usage" ),
];

/// Build a `CommandRegistry` wired to all `claude_storage` routines.
fn build_command_registry() -> CommandRegistry
{
  // Every `<command>_routine` fn across `src/cli/` must share this exact signature to be
  // assignable to the `phf::Map` below — that's why each one carries
  // `#[allow(clippy::needless_pass_by_value)]` even when its body only borrows `cmd`/`_ctx`:
  // the by-value params are this dispatch table's contract, not a per-routine choice.
  type RoutineFn = fn( VerifiedCommand, ExecutionContext ) -> Result< OutputData, ErrorData >;

  let routines : phf::Map< &'static str, RoutineFn > = phf::phf_map!
  {
    ".storage.show"       => cli::status_routine,
    ".storage.count"      => cli::count_routine,
    ".project.list"       => cli::projects_routine,
    ".project.show"       => cli::project_show_routine,
    ".project.locate"     => cli::project_path_routine,
    ".project.exists"     => cli::project_exists_routine,
    ".session.show"       => cli::session_show_routine,
    ".session.tail"       => cli::tail_routine,
    ".session.search"     => cli::search_routine,
    ".session.export"     => cli::export_routine,
    ".session.locate"     => cli::session_path_routine,
    ".session_dir.locate" => cli::session_dir_routine,
    ".session_dir.ensure" => cli::session_ensure_routine,
    ".usage.list"         => cli::usage_routine,
    ".usage.aggregate"    => cli::rollup_routine,
    ".usage.price"        => cli::cost_routine,
  };

  let mut registry = CommandRegistry::new();

  for ( name, static_cmd ) in AGGREGATED_COMMANDS.entries()
  {
    if let Some( &routine ) = routines.get( *name )
    {
      let cmd : CommandDefinition = ( *static_cmd ).into();
      if let Err( e ) = registry.register_with_routine( &cmd, Box::new( routine ) )
      {
        eprintln!( "WARNING: Failed to register routine for {name}: {e}" );
      }
    }
  }

  registry
}

/// The registered commands under `subject`, sorted by name.
///
/// Matches whole segments, so `session` never picks up `.session_dir.*`, and
/// skips unilang's auto-generated `<command>.help` entries.
fn subject_commands( registry : &CommandRegistry, subject : &str ) -> Vec< CommandDefinition >
{
  let prefix = format!( ".{subject}." );
  let mut commands : Vec< CommandDefinition > = registry.commands().into_values()
    .filter( | cmd | cmd.name().as_str().strip_prefix( prefix.as_str() ).is_some_and( | verb | !verb.contains( '.' ) ) )
    .collect();
  commands.sort_by( | a, b | a.name().as_str().cmp( b.name().as_str() ) );
  commands
}

/// A command's declared shortcuts as `" (.tail)"`, or `""` when it has none.
fn shortcut_label( cmd : &CommandDefinition ) -> String
{
  if cmd.aliases().is_empty() { return String::new(); }
  format!( " ({})", cmd.aliases().join( ", " ) )
}

/// Render grouped help output via `cli_fmt::CliHelpTemplate`.
///
/// One group per subject in `SUBJECTS`, each listing that subject's commands
/// with their shortcut on the same row, then shared parameters and examples.
///
/// Fix(help-listing-drift)
/// Root cause: the groups were a hand-maintained copy of the command list also
/// declared in `unilang.commands.yaml` and wired in `build_command_registry()`.
/// `.tail`, `.usage`, and `.rollup` were added to both of those but never to the
/// copy, so they worked perfectly yet stayed invisible in `clg .`.
/// Pitfall: the rows now come from the registry, so a new command shows up by
/// itself — unless its subject is missing from `SUBJECTS`, which lists it
/// nowhere. `tests/help_command_coverage_test.rs` asserts every command declared
/// in `unilang.commands.yaml` appears in `clg .` output, so that fails loudly.
fn print_usage( binary : &str, registry : &CommandRegistry )
{
  use cli_fmt::help::*;

  let groups : Vec< ( &str, Vec< CommandDefinition > ) > = SUBJECTS.iter()
    .map( | ( subject, heading ) | ( *heading, subject_commands( registry, subject ) ) )
    .collect();
  // Pad every canonical name to the longest one so the shortcut column lines up.
  let width = groups.iter().flat_map( | ( _, cmds ) | cmds.iter() ).map( | cmd | cmd.name().as_str().len() ).max().unwrap_or( 0 );

  let mut data    = CliHelpData::default();
  data.binary     = binary.to_string();
  data.tagline    = "Claude Code storage explorer: query conversations, sessions, and projects.".to_string();
  data.groups     = groups.into_iter().map( | ( heading, cmds ) | CommandGroup
  {
    name    : heading.to_string(),
    entries : cmds.iter().map( | cmd | CommandEntry
    {
      name : format!( "{:<width$}{}", cmd.name().as_str(), shortcut_label( cmd ) ).trim_end().to_string(),
      desc : cmd.hint().to_string(),
    } ).collect(),
  } ).collect();
  data.options    = vec!
  [
    OptionEntry { name : "project::ID".to_string(),     desc : "Filter by project identifier".to_string() },
    OptionEntry { name : "session::ID".to_string(),     desc : "Target a specific session".to_string() },
    OptionEntry { name : "scope::VALUE".to_string(),    desc : "Scope filter (relevant|local|under|global|around)".to_string() },
    OptionEntry { name : "format::FMT".to_string(),     desc : "Output format (text, json, markdown)".to_string() },
    OptionEntry { name : "limit::N".to_string(),        desc : "Maximum entries to return".to_string() },
    OptionEntry { name : "query::TEXT".to_string(),     desc : "Search query string".to_string() },
  ];
  data.examples   = vec!
  [
    ExampleEntry { invocation : format!( "{binary} .storage.show" ),                            desc : None },
    ExampleEntry { invocation : format!( "{binary} .project.list limit::10" ),                  desc : None },
    ExampleEntry { invocation : format!( "{binary} .session.search query::\"error handling\"" ), desc : None },
    ExampleEntry { invocation : format!( "{binary} .session" ),                                 desc : Some( "List one subject's commands".to_string() ) },
    ExampleEntry { invocation : format!( "{binary} --repl" ),                                   desc : Some( "Enter interactive REPL mode".to_string() ) },
  ];
  print!( "{}", CliHelpTemplate::new( CliHelpStyle::default(), data ).render() );
}

/// Returns `true` when `token` requests the full grouped command listing.
///
/// Covers every alias unilang and this binary recognize as a global-help
/// trigger: bare argv (handled separately), `.`, `.help`, `--help`, `-h`, `help`.
fn is_global_help_token( token : &str ) -> bool
{
  matches!( token, "." | ".help" | "--help" | "-h" | "help" )
}

/// Render single-command detail help via `cli_fmt::CliHelpTemplate`.
///
/// unilang's own auto-generated `<command>.help` routine (`format_command_help()`
/// inside the `unilang` crate) prints a plain-text dump with no `cli_fmt` styling.
/// This renders the same content — description, arguments, examples — through
/// the same styled renderer `print_usage` uses for the grouped listing, so every
/// help-producing entry point stays visually consistent.
fn print_command_help( binary : &str, cmd : &CommandDefinition )
{
  use cli_fmt::help::*;

  let name = cmd.name().as_str();

  let mut data     = CliHelpData::default();
  data.binary      = binary.to_string();
  data.tagline     = cmd.description().to_string();
  data.usage_lines = vec![ format!( "Usage: {binary} {name}" ) ];
  data.arguments   = cmd.arguments().iter().map( | arg |
  {
    let suffix = match ( arg.attributes.optional, &arg.attributes.default )
    {
      ( true, Some( default ) ) => format!( "optional, default: {default}" ),
      ( true, None )            => "optional".to_string(),
      ( false, _ )              => "required".to_string(),
    };
    OptionEntry
    {
      name : format!( "{}::{}", arg.name, arg.kind ),
      desc : format!( "{} ({suffix})", arg.description ),
    }
  } ).collect();
  data.examples    = cmd.examples().iter().map( | example |
    ExampleEntry { invocation : format!( "{binary} {example}" ), desc : None }
  ).collect();

  print!( "{}", CliHelpTemplate::new( CliHelpStyle::default(), data ).render() );
}

/// Detects a `<command>.help` token and, when `<command>` is registered,
/// renders its detail via `print_command_help` instead of letting unilang's
/// own auto-generated `<command>.help` routine execute and print its
/// plain-text form.
///
/// Returns `true` when `token` was handled; the caller should skip normal
/// dispatch in that case.
fn try_command_help( binary : &str, registry : &CommandRegistry, token : &str ) -> bool
{
  let Some( base ) = token.strip_suffix( ".help" ) else { return false };
  let Some( cmd ) = registry.command( base ) else { return false };
  print_command_help( binary, &cmd );
  true
}

/// Detects the space-separated `<command> help` two-token form and, when
/// `<command>` is registered, renders its detail via `print_command_help` —
/// the same rendering `try_command_help` uses for the dot-suffix form.
///
/// A sibling to `is_global_help_token()` and `try_command_help()`, mirroring
/// the pattern established in commit `4230527e`. When namespace help became
/// the 4th help-interception form, the per-command interceptors were put in
/// one ordered chain, `try_help_forms()`, rather than repeating a
/// hand-rolled `if` block at each call site. `is_global_help_token()` stays
/// outside that chain because global help is checked before the shortcut
/// rewrite, not after it.
///
/// Returns `true` when `tokens` was handled; the caller should skip normal
/// dispatch in that case.
///
/// `help` is a reserved second token for every registered command,
/// unconditionally — including a command like `.session.search` whose first
/// positional argument is an unconstrained string where "help" could
/// otherwise be a literal value (AGG-01, resolved as an accepted trade-off
/// matching npm/git/kubectl's own reserved-word convention: `.session.search help`
/// renders help rather than searching; `.session.search query::help`, the
/// named-parameter form, is unaffected and still searches). See
/// `t09_session_search_help_one_shot_reserved_word_tradeoff` /
/// `t10_session_search_query_help_named_param_unaffected`.
///
/// Fix(BUG-005)
/// Root cause: unilang binds a trailing bare token positionally when it
/// isn't recognized as a flag or as one of the existing dot-suffix/global
/// help special cases, so `<command> help` (space-separated) fell through to
/// ordinary argument parsing instead of being recognized as a help request.
/// Pitfall: this match is intentionally exact two-token equality on trimmed
/// content (`tokens.len() == 2 && tokens[ 1 ].trim() == "help"`) — do not
/// loosen it to a prefix/contains check (would swallow `.project.list helpme`) or
/// make it case-insensitive (would swallow `.project.list HELP`, currently a
/// distinct parse-error path); both are locked in as regression boundaries
/// by `t06_project_list_help_uppercase_unchanged`/`t07_project_list_helpme_content_near_miss_unchanged`.
///
/// Fix(BUG-005 gap 2, MAAV Tier 5 Round 3 G1)
/// Root cause: the `args.len() == 3` call site (two separate argv elements)
/// passed its tokens through unnormalized, unlike the REPL path
/// (`input.trim()` then `split_whitespace()`) and the `args.len() == 2`
/// fallback (`split_whitespace()`) — `clg ".list " "help"` or
/// `clg ".list" "help "` (leading/trailing whitespace baked into one argv
/// element) both reproduced the original BUG-005 symptom, confirmed live
/// against the compiled binary.
/// Pitfall: fix whitespace tolerance inside this shared matcher, not per
/// call site — every current and future caller gets the same tolerance
/// uniformly, rather than relying on each call site happening to
/// pre-normalize its own tokens correctly (2 of 3 did, by accident of using
/// `split_whitespace()` for an unrelated reason; the 3rd didn't).
fn try_command_help_space_form( binary : &str, registry : &CommandRegistry, tokens : &[ &str ] ) -> bool
{
  if tokens.len() != 2 || tokens[ 1 ].trim() != "help" { return false; }
  let Some( cmd ) = registry.command( tokens[ 0 ].trim() ) else { return false };
  print_command_help( binary, &cmd );
  true
}

/// Maps each Command Shortcut to its canonical command, read from the
/// registry's own `aliases` — the YAML `aliases:` list is the one place a
/// shortcut is declared, so this map can't drift from it.
///
/// unilang compiles a command's `aliases` into its definition but never
/// resolves them (`CommandRegistry::command()` is an exact-name lookup), which
/// is why the rewrite happens here, before dispatch.
fn shortcut_map( registry : &CommandRegistry ) -> HashMap< String, String >
{
  let mut shortcuts = HashMap::new();
  for ( name, definition ) in registry.commands()
  {
    for alias in definition.aliases()
    {
      shortcuts.insert( alias.clone(), name.clone() );
    }
  }
  shortcuts
}

/// Rewrites a shortcut token to its canonical command: `.tail` → `.session.tail`,
/// `.tail.help` → `.session.tail.help`. Exact match only — a token that merely
/// starts with a shortcut (`.tails`) comes back unchanged.
fn resolve_shortcut( token : &str, shortcuts : &HashMap< String, String > ) -> String
{
  if let Some( canonical ) = shortcuts.get( token )
  {
    return canonical.clone();
  }
  match token.strip_suffix( ".help" ).and_then( | stem | shortcuts.get( stem ) )
  {
    Some( canonical ) => format!( "{canonical}.help" ),
    None => token.to_string(),
  }
}

/// Rewrites the first whitespace-delimited token of `input` through
/// `resolve_shortcut`, keeping everything around it verbatim, so `.tail last::2`,
/// `.tail help`, and a joined `" .tail help"` argv element all resolve.
///
/// Runs before every dispatch step except global help, in one-shot mode and the
/// REPL alike (`l2_imp_universal.rulebook.md § CI025`), so every later step sees
/// only canonical names and a shortcut can never behave differently from its command.
fn rewrite_shortcut( input : &str, shortcuts : &HashMap< String, String > ) -> String
{
  let start = input.len() - input.trim_start().len();
  let end = input[ start.. ].find( char::is_whitespace ).map_or( input.len(), | offset | start + offset );
  format!( "{}{}{}", &input[ ..start ], resolve_shortcut( &input[ start..end ], shortcuts ), &input[ end.. ] )
}

/// Detects a lone Subject Token (`.session`) and prints that namespace's help:
/// each of the subject's commands with its shortcut and required parameters,
/// then a `.help` hint, in the `l2_imp_universal.rulebook.md § CI025` layout.
///
/// A subject is a discoverable entry point, not an unknown command, so the
/// caller treats a handled token as success. Matching is segment-wise:
/// `.session` lists `.session.*` but never `.session_dir.*`, and `.session.dir`
/// is no subject at all.
///
/// Returns `true` when `tokens` was handled.
fn try_namespace_help( binary : &str, registry : &CommandRegistry, tokens : &[ &str ] ) -> bool
{
  let [ token ] = tokens else { return false };
  let Some( ( subject, _ ) ) = SUBJECTS.iter().find( | ( subject, _ ) | token.strip_prefix( '.' ) == Some( *subject ) ) else { return false };

  let commands = subject_commands( registry, subject );
  let mut out = format!( "{binary} .{subject} \u{2014} available commands:\n" );
  for cmd in &commands
  {
    let mut usage = format!( "{}{}", cmd.name().as_str(), shortcut_label( cmd ) );
    for arg in cmd.arguments().iter().filter( | arg | !arg.attributes.optional )
    {
      let _ = write!( usage, " {}::{}", arg.name, arg.kind );
    }
    if cmd.arguments().iter().any( | arg | arg.attributes.optional ) { usage.push_str( " [params]" ); }
    let _ = write!( out, "\n  {usage}\n    {}\n", cmd.hint() );
  }
  if let Some( first ) = commands.first()
  {
    let _ = write!( out, "\nAppend .help for details (e.g. {binary} {}.help)\n", first.name().as_str() );
  }
  print!( "{out}" );
  true
}

/// Dispatch one REPL line in `l2_imp_universal.rulebook.md § CI025` precedence,
/// the same order `execute_oneshot` follows: global help, shortcut rewrite,
/// `<command>.help`, `<command> help`, a Subject Token's namespace help, then
/// execution. Every help form renders via `cli_fmt` (or the namespace layout)
/// instead of unilang's plain-text formatters.
fn repl_dispatch( binary : &str, pipeline : &Pipeline, shortcuts : &HashMap< String, String >, input : &str )
{
  if is_global_help_token( input )
  {
    print_usage( binary, pipeline.registry() );
    return;
  }

  let line = rewrite_shortcut( input, shortcuts );
  if try_help_forms( binary, pipeline.registry(), &line )
  {
    return;
  }

  let result = pipeline.process_command_simple( &line );
  if result.success
  {
    if let Some( output ) = result.outputs.first()
    {
      println!( "{}", output.content );
    }
  }
  else if let Some( error ) = result.error
  {
    eprintln!( "Error: {error}" );
  }
}

/// Run REPL (Read-Eval-Print Loop) mode, handing each line to `repl_dispatch`.
fn run_repl( registry : CommandRegistry, binary : &str )
{
  println!( "Claude Code Storage CLI" );
  println!( "Type 'help' for available commands, 'exit' to quit.\n" );

  let shortcuts = shortcut_map( &registry );
  let pipeline = Pipeline::new( registry );
  let mut command_buffer = String::new();

  loop
  {
    print!( "> " );
    if let Err( e ) = io::stdout().flush()
    {
      eprintln!( "Error writing to stdout: {e}" );
      break;
    }

    command_buffer.clear();
    // Fix(task-482)
    // Root cause: EOF is signaled in-band as `Ok(0)` — the previous
    // `if let Err` form treated it as empty input and `continue`d, and
    // reads at EOF return instantly, so the loop became a CPU-pegging
    // busy-spin escapable only by SIGINT/SIGKILL.
    // Pitfall: `read_line` never reports EOF through `Err`; every REPL
    // input loop needs an explicit `Ok(0)` exit arm.
    match io::stdin().read_line( &mut command_buffer )
    {
      Ok( 0 ) =>
      {
        // EOF (empty-line Ctrl+D or exhausted pipe): close the
        // unterminated `> ` prompt line, then exit like `exit` does.
        println!();
        println!( "Goodbye!" );
        break;
      }
      Ok( _ ) => {}
      Err( e ) =>
      {
        eprintln!( "Error reading input: {e}" );
        continue;
      }
    }

    let input = command_buffer.trim();

    if input.is_empty() { continue; }

    if input == "exit" || input == "quit" || input == "q"
    {
      println!( "Goodbye!" );
      break;
    }

    repl_dispatch( binary, &pipeline, &shortcuts, input );
  }
}

/// Extract the user-visible message from a unilang pipeline error string.
///
/// The pipeline wraps handler `ErrorData` with multi-level prefixes:
///   `"Execution error: Execution Error: {message}\n"` (execution path)
///   `"Semantic analysis error: Execution Error: {message}\n"` (analysis path)
///
/// In one-shot scripting mode callers should see only `{message}` — the text
/// the handler authored — without framework noise. Spec-defined commands like
/// `.project.exists` rely on exact stderr content (e.g. `"no sessions"`) for shell
/// conditional use; the wrapping would break `stderr == "no sessions"` checks.
///
/// Parse errors are NOT stripped because the context they carry (`"Parse error:
/// Syntax(...) at StrSpan {...}"`) is the full useful message.
///
/// Pitfall: `ErrorData::Display` uses `writeln!` so the message already ends with
/// `\n` inside the error string. `trim()` is required to remove that trailing
/// newline before printing; otherwise `eprintln!` adds a second `\n`.
fn extract_user_message( error : &str ) -> String
{
  let trimmed = error.trim_end();
  for prefix in &[
    "Execution error: Execution Error: ",
    "Semantic analysis error: Execution Error: ",
  ]
  {
    if let Some( rest ) = trimmed.strip_prefix( prefix )
    {
      return rest.trim().to_string();
    }
  }
  trimmed.to_string()
}

/// The per-command help interceptors, in `l2_imp_universal.rulebook.md § CI025`
/// order, applied to one command line — a REPL line, or a single argv element —
/// after the shortcut rewrite: `<command>.help`, then `<command> help`, then a
/// lone Subject Token's namespace help.
///
/// Returns `true` when `line` was handled; the caller skips normal dispatch.
fn try_help_forms( binary : &str, registry : &CommandRegistry, line : &str ) -> bool
{
  let tokens : Vec< &str > = line.split_whitespace().collect();
  try_command_help( binary, registry, line )
    || try_command_help_space_form( binary, registry, &tokens )
    || try_namespace_help( binary, registry, &tokens )
}

/// One-shot help interception after the shortcut rewrite: a single argv
/// element goes through `try_help_forms()`; two argv elements can only be the
/// `<command> help` form.
///
/// Returns `true` when `args` was handled; the caller exits 0.
fn try_oneshot_help( binary : &str, registry : &CommandRegistry, args : &[ String ] ) -> bool
{
  match args
  {
    // Fix(BUG-005 gap 1, MAAV Tier 5 Round 1 G1)
    // Root cause: a single quoted argv element (e.g. `clg ".list help"`,
    // args.len() == 2) carries both tokens joined by whitespace inside
    // args[ 1 ]; the dot-suffix check above doesn't match it, and the
    // separate-argv branch below is never reached (args.len() == 2, not 3).
    // Pitfall: tokenize the same way run_repl() tokenizes its input line
    // (split_whitespace) — don't assume args.len() == 2 only ever means
    // "one bare token".
    [ _, single ] => try_help_forms( binary, registry, single ),
    [ _, command, second ] => try_command_help_space_form( binary, registry, &[ command.as_str(), second.as_str() ] ),
    _ => false,
  }
}

/// Join argv into the REPL-style command line the pipeline parses.
///
/// Fix(issue-030): Quote parameter values that contain spaces before joining argv into
/// a REPL-style command line string.
///
/// Root cause: `args[1..].join(" ")` destroys arg boundaries — a space inside a single
/// argv element (e.g., `query::session management`) is indistinguishable from the space
/// between two separate args after joining. The REPL parser then splits on all spaces,
/// causing `management` to become an unknown positional token.
///
/// Pitfall: Any `name::value` parameter where the value contains a space will silently
/// lose the second word unless the value is quoted before joining. Always quote `::` values
/// that contain spaces; the REPL parser strips the surrounding `"..."` during parsing.
fn join_argv( args : &[ String ] ) -> String
{
  args
    .iter()
    .map( | arg |
    {
      if let Some( sep ) = arg.find( "::" )
      {
        let key   = &arg[ ..sep + 2 ];
        let value = &arg[ sep + 2.. ];
        if value.contains( ' ' )
        {
          return format!( "{}\"{}\"", key, value.replace( '"', "\\\"" ) );
        }
      }
      arg.clone()
    } )
    .collect::< Vec< _ > >()
    .join( " " )
}

/// Run one-shot command mode.
///
/// # Output contract
///
/// This function calls `println!("{}", output.content)`, which appends `\n`.
/// Handlers must therefore return `OutputData` whose `content` does NOT end
/// with `\n`; otherwise the binary emits a blank trailing line (`\n\n`).
/// This bites tests using exact `assert_eq!(stdout, "…\n")` checks and
/// any shell caller that splits on newlines.
///
/// Errors are printed via `extract_user_message` which strips the pipeline
/// wrapping (`"Execution error: Execution Error: "`) so handlers receive
/// clean user-visible messages on stderr (e.g. `"no sessions"` not
/// `"Error: Execution error: Execution Error: no sessions"`). A failure exits
/// 1, or 2 when its routine returned an `exit_2_error`.
///
/// The first token is rewritten through the shortcut map, then help forms are
/// intercepted before the pipeline is built — see `try_oneshot_help`.
fn execute_oneshot( registry : CommandRegistry, mut args : Vec< String >, binary : &str ) -> !
{
  // Global help was already handled by `run()`; the shortcut rewrite comes next,
  // ahead of every other step (`l2_imp_universal.rulebook.md § CI025`).
  args[ 1 ] = rewrite_shortcut( &args[ 1 ], &shortcut_map( &registry ) );
  if try_oneshot_help( binary, &registry, &args )
  {
    process::exit( 0 );
  }

  let pipeline    = Pipeline::new( registry );
  let result      = pipeline.process_command_simple( &join_argv( &args[ 1.. ] ) );

  if result.success
  {
    if let Some( output ) = result.outputs.first()
    {
      println!( "{}", output.content );
    }
    process::exit( 0 );
  }

  if let Some( error ) = result.error
  {
    eprintln!( "{}", extract_user_message( &error ) );
  }
  // Fix(BUG-662)
  // Root cause: nine routines picked exit code 2 by exiting the process
  // themselves, which in the REPL ended the session; they now record the code
  // through `exit_2_error` and return their error like any other routine.
  // Pitfall: unilang passes a failed routine's error on as text only, so the
  // code is read from `cli::exit_code`, never parsed out of the message.
  process::exit( cli::failure_exit_code() );
}

/// Run the `claude_storage` CLI.
///
/// Three invocation modes:
/// - Help: empty argv, `.`, `.help`, `--help`, `-h`, `help` → grouped help via `cli_fmt`
/// - REPL: `--repl` → interactive read-eval-print loop
/// - One-shot: any other args → execute command and exit
///
/// In both one-shot and REPL mode, a Command Shortcut (`.tail`) runs its
/// canonical command, `<command>.help` renders that command's detail via
/// `cli_fmt`, and a lone Subject Token (`.session`) prints namespace help — see
/// `rewrite_shortcut`, `try_command_help`, and `try_namespace_help`.
///
/// Entry point shared by the `claude_storage` and `clg` binary targets.
#[ inline ]
pub fn run()
{
  let args : Vec< String > = env::args().collect();

  let binary = args.first()
  .and_then( | p | std::path::Path::new( p ).file_name() )
  .and_then( | n | n.to_str() )
  .unwrap_or( "clg" )
  .to_owned();

  // Built before global help too: the grouped listing is read from it.
  let registry = build_command_registry();

  if args.len() == 1 || is_global_help_token( &args[ 1 ] )
  {
    print_usage( &binary, &registry );
    process::exit( 0 );
  }

  if args[ 1 ] == "--repl"
  {
    run_repl( registry, &binary );
    return;
  }

  execute_oneshot( registry, args, &binary );
}
