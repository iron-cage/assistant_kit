//! `clr context` — ordered, weighted, redacted inventory of what a session holds
//! in context right now (task 564/565).
//!
//! # Not `clr query getContextUsage`
//!
//! `getContextUsage` asks the *live* `claude` subprocess, over the control-protocol
//! socket `clr query` holds open, for its own internal accounting of context usage —
//! it only works while that exact process is still running, and it answers with
//! whatever shape that process's control protocol returns. This command never talks
//! to a live process at all: it re-reads the session's transcript file from disk, so
//! it works on a session that ended hours ago exactly as well as one still running,
//! and it always returns the same shape (`ContextReport`) however the harness's own
//! wire protocol has evolved underneath it.
//!
//! # Not the daemon's `context::summary()`
//!
//! `claude_daemon_core::context::summary()` also re-reads the transcript, but folds it
//! into *current state*: the deferred-tools roster as it stands now, the token budget
//! remaining now, which skills are available now. One row per session, overwritten by
//! every later line. This command folds the *history* instead: one row per line ever
//! written, in wire order, each carrying its own size and weight — the structural
//! difference between "what does this session have loaded" and "what did loading it
//! cost, and when". Neither is a cheaper way to compute the other, so this command
//! calls directly into task 564's `fold_transcript` rather than through the daemon.
//!
//! See `docs/cli/command/19_context.md` for the full three-way comparison table, and
//! `claude_context_report_core/docs/feature/002_cli_contract.md` for the authoritative
//! flag surface this module implements exactly.

use core::fmt::Write as _;
use std::io::IsTerminal;
use std::path::PathBuf;

use claude_context_report_core::
{
  fold_transcript, Bands, ContextReport, FoldOptions, RedactionLevel,
};
use claude_runner_core::ps_table::{ render_headed_table, render_md_table };
use data_fmt::{ Heading, RowBuilder };

/// Exit produced a report.
const EXIT_OK : i32 = 0;
/// Exit: session has no transcript yet — a poller's normal retry case.
const EXIT_NO_TRANSCRIPT : i32 = 1;
/// Exit: transcript exists but could not be read or folded.
const EXIT_UNREADABLE : i32 = 2;
/// Exit: arguments invalid — unknown table/format/redact/bands value, unresolvable `--dir`.
const EXIT_BAD_ARGS : i32 = 3;

/// Which of the four tables (`blocks|paths|layers|corrections`) `--table` selected.
/// `all` (the default, when `--table` is never passed) sets every field.
///
/// 4 independent toggles, not a disguised state machine (any subset may be true
/// at once), so clippy's "refactor into an enum" suggestion does not fit here.
#[ derive( Debug, Clone, Copy, Default ) ]
#[ allow( clippy::struct_excessive_bools ) ]
struct TableSelection
{
  blocks : bool,
  paths : bool,
  layers : bool,
  corrections : bool,
}

impl TableSelection
{
  /// Every table selected — the `--table all` value and the zero-flags default.
  fn all() -> Self
  {
    Self { blocks : true, paths : true, layers : true, corrections : true }
  }
}

/// `--format`: `md` (default off a terminal) | `text` (default on a terminal) | `json`.
#[ derive( Debug, Clone, Copy, PartialEq, Eq ) ]
enum ReportFormat { Text, Md, Json }

impl ReportFormat
{
  fn parse( text : &str ) -> Option< Self >
  {
    match text
    {
      "text" => Some( Self::Text ),
      "md" => Some( Self::Md ),
      "json" => Some( Self::Json ),
      _ => None,
    }
  }
}

/// Parsed `clr context` arguments.
struct ContextArgs
{
  dir : PathBuf,
  session : Option< String >,
  tables : TableSelection,
  format : ReportFormat,
  redact : RedactionLevel,
  bands : Bands,
}

/// `clr context [--session <ID>] [--dir <PATH>] [--table NAME] [--format md|text|json]`
/// `            [--redact strict|paths|off] [--bands <SPEC>]` — see
/// `docs/feature/002_cli_contract.md` for the full contract this implements.
pub( crate ) fn dispatch_context( tokens : &[ String ] ) -> !
{
  let args = parse_args( tokens );

  let Some( storage ) = claude_storage_core::to_storage_path_for( &args.dir ) else
  {
    eprintln!( "Error: {} will not encode to a storage path", args.dir.display() );
    std::process::exit( EXIT_BAD_ARGS )
  };

  let session = match args.session
  {
    Some( session ) => session,
    None => if let Some( id ) = claude_storage_core::most_recent_session_in_dir( &storage )
    {
      id.as_str().to_string()
    }
    else
    {
      eprintln!( "Error: no session found under {} — run one first, or pass --session", args.dir.display() );
      std::process::exit( EXIT_NO_TRANSCRIPT )
    },
  };

  let Some( transcript ) = claude_storage_core::transcript_path( &args.dir, &session ) else
  {
    eprintln!( "Error: {} will not encode to a storage path", args.dir.display() );
    std::process::exit( EXIT_BAD_ARGS )
  };

  if !transcript.exists()
  {
    eprintln!( "Error: no transcript for session {session} under {}", args.dir.display() );
    eprintln!( "Run `clr sessions` to see what the daemon is hosting, or check --dir." );
    std::process::exit( EXIT_NO_TRANSCRIPT )
  }

  let options = FoldOptions { bands : args.bands, redaction : args.redact, repo_root : Some( args.dir.clone() ) };

  let report = match fold_transcript( &transcript, &options )
  {
    Ok( report ) => report,
    Err( error ) =>
    {
      eprintln!( "Error: {error}" );
      std::process::exit( EXIT_UNREADABLE )
    },
  };

  match args.format
  {
    ReportFormat::Json => println!( "{}", render_json( &report, args.tables ) ),
    ReportFormat::Md => print!( "{}", render_md( &report, args.tables ) ),
    ReportFormat::Text => print!( "{}", render_text( &report, args.tables ) ),
  }

  std::process::exit( EXIT_OK )
}

/// Pick out the flags, and reject anything that is not one.
fn parse_args( tokens : &[ String ] ) -> ContextArgs
{
  let mut dir : Option< PathBuf > = None;
  let mut session : Option< String > = None;
  let mut tables : Option< TableSelection > = None;
  let mut format : Option< ReportFormat > = None;
  let mut redact : Option< RedactionLevel > = None;
  let mut bands = Bands::default();

  let mut rest = tokens.iter().skip( 1 );
  while let Some( token ) = rest.next()
  {
    match token.as_str()
    {
      "help" | "-h" | "--help" => print_context_help(),
      "--dir" => dir = Some( PathBuf::from( expect_value( rest.next(), "--dir" ) ) ),
      "--session" => session = Some( expect_value( rest.next(), "--session" ).clone() ),
      "--table" =>
      {
        let value = expect_value( rest.next(), "--table" );
        let selection = tables.get_or_insert_with( TableSelection::default );
        match value.as_str()
        {
          "blocks" => selection.blocks = true,
          "paths" => selection.paths = true,
          "layers" => selection.layers = true,
          "corrections" => selection.corrections = true,
          "all" => *selection = TableSelection::all(),
          other =>
          {
            eprintln!( "Error: --table wants blocks|paths|layers|corrections|all, got {other:?}" );
            std::process::exit( EXIT_BAD_ARGS )
          },
        }
      },
      "--format" =>
      {
        let value = expect_value( rest.next(), "--format" );
        let Some( parsed ) = ReportFormat::parse( value ) else
        {
          eprintln!( "Error: --format wants md|text|json, got {value:?}" );
          std::process::exit( EXIT_BAD_ARGS )
        };
        format = Some( parsed );
      },
      "--redact" =>
      {
        let value = expect_value( rest.next(), "--redact" );
        let Some( level ) = RedactionLevel::parse( value ) else
        {
          eprintln!( "Error: --redact wants strict|paths|off, got {value:?}" );
          std::process::exit( EXIT_BAD_ARGS )
        };
        redact = Some( level );
      },
      "--bands" =>
      {
        let value = expect_value( rest.next(), "--bands" );
        let Some( parsed ) = Bands::parse( value ) else
        {
          eprintln!( "Error: --bands wants 4 comma-separated byte thresholds, got {value:?}" );
          std::process::exit( EXIT_BAD_ARGS )
        };
        bands = parsed;
      },
      other =>
      {
        eprintln!( "Error: unknown option {other:?} for 'clr context'" );
        eprintln!( "Run `clr context help` for usage." );
        std::process::exit( EXIT_BAD_ARGS )
      },
    }
  }

  // Both --format and --redact are terminal-sensitive: a terminal is a private sink
  // (raw paths, styled text), a pipe/file is a sharing sink (tokenised paths, plain
  // Markdown) — docs/feature/002_cli_contract.md § Command Surface's own rationale.
  let is_tty_out = std::io::stdout().is_terminal();

  ContextArgs
  {
    dir : dir.unwrap_or_else( || std::env::current_dir().unwrap_or_else( | _ | PathBuf::from( "." ) ) ),
    session,
    tables : tables.unwrap_or_else( TableSelection::all ),
    format : format.unwrap_or( if is_tty_out { ReportFormat::Text } else { ReportFormat::Md } ),
    redact : redact.unwrap_or( if is_tty_out { RedactionLevel::Off } else { RedactionLevel::Strict } ),
    bands,
  }
}

/// The value after a flag, or a complaint that there was not one.
fn expect_value< 'token >( value : Option< &'token String >, flag : &str ) -> &'token String
{
  value.unwrap_or_else( ||
  {
    eprintln!( "Error: {flag} needs a value" );
    std::process::exit( EXIT_BAD_ARGS )
  } )
}

/// Row data for the block table — shared by the `text` and `md` renderers so the
/// column set is defined exactly once.
fn blocks_rows( report : &ContextReport ) -> RowBuilder
{
  let mut rows = RowBuilder::new( vec!
  [
    "#".to_string(), "SRC".to_string(), "FORCE".to_string(), "WEIGHT".to_string(),
    "BYTES".to_string(), "LABEL".to_string(), "CARRIES".to_string(),
  ] );
  for block in &report.blocks
  {
    rows = rows.add_row( vec!
    [
      block.position.to_string().into(), block.src.as_str().into(), block.force.as_str().into(),
      block.weight.glyphs().into(), block.bytes.to_string().into(), block.label.clone().into(),
      block.carries.clone().into(),
    ] );
  }
  rows
}

/// Row data for the path table — shared by the `text` and `md` renderers.
fn paths_rows( report : &ContextReport ) -> RowBuilder
{
  let mut rows = RowBuilder::new( vec!
  [ "ROW".to_string(), "KIND".to_string(), "STATE".to_string(), "PATH".to_string() ] );
  for path in &report.paths
  {
    rows = rows.add_row( vec!
    [
      path.row.to_string().into(), path.kind.as_str().into(),
      format!( "{} {}", path.state.glyph(), path.state.as_str() ).into(), path.path.clone().into(),
    ] );
  }
  rows
}

/// Row data for the layer table — shared by the `text` and `md` renderers.
fn layers_rows( report : &ContextReport ) -> RowBuilder
{
  let mut rows = RowBuilder::new( vec!
  [
    "LAYER".to_string(), "ROWS".to_string(), "BYTES".to_string(), "SHARE".to_string(), "WEIGHT".to_string(),
  ] );
  for layer in &report.layers
  {
    let ranges = layer.ranges().iter().map( | ( a, b ) | if a == b { a.to_string() } else { format!( "{a}-{b}" ) } )
      .collect::< Vec< _ > >().join( "," );
    rows = rows.add_row( vec!
    [
      layer.layer.as_str().into(), ranges.into(), layer.bytes.to_string().into(),
      format!( "{:.1}%", layer.share_percent ).into(), layer.weight.glyphs().into(),
    ] );
  }
  rows
}

/// Row data for the corrections table — shared by the `text` and `md` renderers.
fn corrections_rows( report : &ContextReport ) -> RowBuilder
{
  let mut rows = RowBuilder::new( vec!
  [ "#".to_string(), "ROW".to_string(), "CLAIMED".to_string(), "OBSERVED".to_string(), "IMPACT".to_string() ] );
  for correction in &report.corrections
  {
    rows = rows.add_row( vec!
    [
      correction.index.to_string().into(), correction.row.to_string().into(),
      correction.claim.clone().into(), correction.reality.clone().into(), correction.impact.clone().into(),
    ] );
  }
  rows
}

/// The full multi-table report, laid out the way `clr sessions` lays out its table.
/// Only the tables `tables` selects are printed; `all` (the default) prints every one.
fn render_text( report : &ContextReport, tables : TableSelection ) -> String
{
  let mut out = String::new();

  let _ = writeln!(
    out,
    "Context Report · session {} · {}",
    report.session_id,
    report.version.as_deref().unwrap_or( "unknown version" ),
  );
  let _ = writeln!(
    out,
    "Legend: bands={:?} redaction={} unit={}\n",
    report.legend.bands.thresholds(), report.legend.redaction.as_str(), report.legend.unit,
  );

  if tables.blocks
  {
    let blocks_heading = Heading::new( "Blocks" ).with_field( format!( "{} rows", report.blocks.len() ) )
      .with_field( format!( "{} bytes total", report.total_bytes ) );
    out.push_str( &render_headed_table( blocks_rows( report ), blocks_heading ) );
    out.push( '\n' );
  }

  if tables.paths
  {
    if report.paths.is_empty()
    {
      out.push_str( "No paths named in this session.\n\n" );
    }
    else
    {
      let paths_heading = Heading::new( "Paths" ).with_field( format!( "{} rows", report.paths.len() ) );
      out.push_str( &render_headed_table( paths_rows( report ), paths_heading ) );
      out.push( '\n' );
    }
  }

  if tables.layers
  {
    out.push_str( &render_headed_table( layers_rows( report ), Heading::new( "Layers" ) ) );
    out.push( '\n' );
  }

  if !report.unmodelled.is_empty()
  {
    out.push_str( "\nUNMODELLED (this build's schema is behind the session's harness version):\n" );
    for ( kind, count ) in &report.unmodelled
    {
      let _ = writeln!( out, "  {kind}: {count}" );
    }
  }

  if tables.corrections && !report.corrections.is_empty()
  {
    let _ = writeln!( out, "\nCORRECTIONS ({} contradiction(s) detected):", report.corrections.len() );
    for correction in &report.corrections
    {
      let _ = writeln!(
        out,
        "  #{} row {}: claimed {:?}, observed {:?} — {}",
        correction.index, correction.row, correction.claim, correction.reality, correction.impact,
      );
    }
  }

  out
}

/// The same selection of tables as [`render_text`], as GitHub-flavoured Markdown —
/// `## Heading` lines plus one pipe-table per selected table, suitable for pasting
/// into an issue or review. No ANSI styling, no box-drawing rules: every table line
/// begins with `|`, which is what the CLI contract's row-count verification relies on.
fn render_md( report : &ContextReport, tables : TableSelection ) -> String
{
  let mut out = String::new();

  let _ = writeln!( out, "# Context Report — session {}", report.session_id );
  let _ = writeln!(
    out,
    "\n_{} · bands {:?} · redaction {} · unit {}_\n",
    report.version.as_deref().unwrap_or( "unknown version" ),
    report.legend.bands.thresholds(), report.legend.redaction.as_str(), report.legend.unit,
  );

  if tables.blocks
  {
    let _ = writeln!( out, "## Blocks ({} rows, {} bytes total)\n", report.blocks.len(), report.total_bytes );
    out.push_str( &render_md_table( blocks_rows( report ) ) );
    out.push( '\n' );
  }

  if tables.paths
  {
    if report.paths.is_empty()
    {
      out.push_str( "## Paths\n\nNo paths named in this session.\n\n" );
    }
    else
    {
      let _ = writeln!( out, "## Paths ({} rows)\n", report.paths.len() );
      out.push_str( &render_md_table( paths_rows( report ) ) );
      out.push( '\n' );
    }
  }

  if tables.layers
  {
    out.push_str( "## Layers\n\n" );
    out.push_str( &render_md_table( layers_rows( report ) ) );
    out.push( '\n' );
  }

  if !report.unmodelled.is_empty()
  {
    out.push_str( "\n## Unmodelled\n\nThis build's schema is behind the session's harness version:\n\n" );
    for ( kind, count ) in &report.unmodelled
    {
      let _ = writeln!( out, "- {kind}: {count}" );
    }
  }

  if tables.corrections && !report.corrections.is_empty()
  {
    let _ = writeln!( out, "\n## Corrections ({} contradiction(s) detected)\n", report.corrections.len() );
    out.push_str( &render_md_table( corrections_rows( report ) ) );
    out.push( '\n' );
  }

  out
}

/// Field-by-field JSON projection of the report.
///
/// Built by hand rather than derived: `claude_context_report_core` stays serde-free
/// to preserve its own minimal-dependency guarantee, the same reasoning
/// `claude_daemon_core::context::summary()` documents for not deriving `Serialize`
/// on `claude_storage_core`'s types either. Rendering is the consuming crate's job.
/// Only the tables `tables` selects get a key in the output object at all — a
/// `--table blocks` invocation omits `paths`/`layers`/`corrections` entirely rather
/// than emitting them as empty arrays, so a consumer can tell "excluded by --table"
/// apart from "legitimately empty" (report metadata — `session_id`, `legend`,
/// `unmodelled`, the byte/line/token counters — is never table-gated).
fn render_json( report : &ContextReport, tables : TableSelection ) -> String
{
  let mut value = serde_json::json!
  ( {
    "session_id" : report.session_id,
    "version" : report.version,
    "legend" :
    {
      "bands" : report.legend.bands.thresholds(),
      "redaction" : report.legend.redaction.as_str(),
      "unit" : report.legend.unit,
    },
    "unmodelled" : report.unmodelled,
    "total_bytes" : report.total_bytes,
    "lines_read" : report.lines_read,
    "tokens_remaining" : report.tokens_remaining,
  } );
  let object = value.as_object_mut().expect( "json!() object literal is always an object" );

  if tables.blocks
  {
    let blocks : Vec< serde_json::Value > = report.blocks.iter().map( | block | serde_json::json!
    ( {
      "position" : block.position,
      "label" : block.label,
      "src" : block.src.as_str(),
      "carries" : block.carries,
      "bytes" : block.bytes,
      "weight" : block.weight.position(),
      "force" : block.force.as_str(),
    } ) ).collect();
    object.insert( "blocks".to_string(), serde_json::Value::Array( blocks ) );
  }

  if tables.paths
  {
    let paths : Vec< serde_json::Value > = report.paths.iter().map( | path | serde_json::json!
    ( {
      "row" : path.row,
      "kind" : path.kind.as_str(),
      "path" : path.path,
      "state" : path.state.as_str(),
    } ) ).collect();
    object.insert( "paths".to_string(), serde_json::Value::Array( paths ) );
  }

  if tables.layers
  {
    let layers : Vec< serde_json::Value > = report.layers.iter().map( | layer | serde_json::json!
    ( {
      "layer" : layer.layer.as_str(),
      "rows" : layer.rows,
      "bytes" : layer.bytes,
      "weight" : layer.weight.position(),
      "share_percent" : layer.share_percent,
    } ) ).collect();
    object.insert( "layers".to_string(), serde_json::Value::Array( layers ) );
  }

  if tables.corrections
  {
    let corrections : Vec< serde_json::Value > = report.corrections.iter().map( | correction | serde_json::json!
    ( {
      "index" : correction.index,
      "claim" : correction.claim,
      "row" : correction.row,
      "reality" : correction.reality,
      "impact" : correction.impact,
    } ) ).collect();
    object.insert( "corrections".to_string(), serde_json::Value::Array( corrections ) );
  }

  serde_json::to_string_pretty( &value ).unwrap_or_else( | _ | value.to_string() )
}

/// Usage text for `clr context`.
fn print_context_help() -> !
{
  println!( "clr context — ordered, weighted, redacted inventory of a session's context" );
  println!();
  println!( "USAGE" );
  println!( "  clr context [--session <ID>] [--dir <PATH>] [--table NAME] [--format FMT]" );
  println!( "              [--redact LEVEL] [--bands <SPEC>]" );
  println!( "  clr context help" );
  println!();
  println!( "OPTIONS" );
  println!( "  --session <ID>       The session to report on (see `clr sessions`)." );
  println!( "                       Default: the most recently active session under --dir." );
  println!( "  --dir <PATH>         Working directory whose session is reported (default: here)." );
  println!( "  --table <NAME>       blocks | paths | layers | corrections | all (default). Repeatable." );
  println!( "  --format <FMT>       md | text | json — default: text on a terminal, md otherwise." );
  println!( "  --redact <LEVEL>     strict | paths | off — default: off on a terminal, strict otherwise." );
  println!( "  --bands <SPEC>       Four comma-separated byte thresholds (sorted automatically" );
  println!( "                       if not given in ascending order), e.g. 1000,5000,20000,100000." );
  println!( "                       Default: the renderer's own bands." );
  println!();
  println!( "NOTES" );
  println!( "  Reads the session's own transcript file — works on an ended session exactly" );
  println!( "  as well as a live one. Not `clr query getContextUsage` (a live control-" );
  println!( "  protocol query) and not the daemon's own context summary (current-state" );
  println!( "  snapshot, not a row-per-event history) — see docs/cli/command/19_context.md." );
  println!();
  println!( "  --format and --redact are both terminal-sensitive, for the same reason: a" );
  println!( "  terminal is a private sink (raw paths, styled text), a pipe or file is a" );
  println!( "  sharing sink (tokenised paths, plain Markdown) — the safe case is automatic." );
  println!();
  println!( "  Credentials and secrets are scrubbed at every --redact level; the level only" );
  println!( "  changes how much of a *path* is shown." );
  println!();
  println!( "EXIT CODES" );
  println!( "  0 report produced · 1 no transcript yet · 2 transcript unreadable · 3 arguments invalid" );
  std::process::exit( EXIT_OK )
}
