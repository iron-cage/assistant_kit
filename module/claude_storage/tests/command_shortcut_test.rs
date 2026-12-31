//! Command Shortcuts: one-word pure aliases of canonical `.subject.verb` commands.
//!
//! ## Source
//!
//! - Task 633 (`clg` `.subject.verb` command names) — Test Matrix T01-T04, T07
//! - `docs/cli/command/readme.md` — the registry's Shortcut column
//!
//! ## Coverage
//!
//! - T01: every shortcut matches its canonical command — stdout, stderr, and exit code byte-for-byte
//! - T02: `.tail.help` renders `.session.tail`'s help
//! - T03: `.tail help` (separate and joined argv) renders `.session.tail`'s help
//! - T04: `.tail` in the REPL prints what `.session.tail` prints in the same REPL session
//! - T07: every shortcut declared in `unilang.commands.yaml` obeys the shortcut invariants

mod common;

/// The accepted shortcut mapping, as `( shortcut, canonical command )`, sorted by shortcut.
const EXPECTED_SHORTCUTS : &[ ( &str, &str ) ] =
&[
  ( ".cost",     ".usage.price" ),
  ( ".count",    ".storage.count" ),
  ( ".projects", ".project.list" ),
  ( ".rollup",   ".usage.aggregate" ),
  ( ".search",   ".session.search" ),
  ( ".show",     ".project.show" ),
  ( ".status",   ".storage.show" ),
  ( ".tail",     ".session.tail" ),
];

/// Tokens that request help and therefore can never be a shortcut.
const HELP_TOKENS : &[ &str ] = &[ ".", ".help", "help", "-h", "--help" ];

/// Every `( shortcut, canonical )` pair declared in `unilang.commands.yaml`, sorted by shortcut.
fn declared_shortcuts() -> Vec< ( String, String ) >
{
  let mut pairs : Vec< ( String, String ) > = common::yaml_commands()
    .into_iter()
    .flat_map( | ( name, aliases ) | aliases.into_iter().map( move | alias | ( alias, name.clone() ) ) )
    .collect();
  pairs.sort();
  pairs
}

/// T01: every shortcut is a pure alias of its canonical command.
///
/// ## Purpose
/// A shortcut must never behave differently from the command it names: same
/// stdout, same stderr, same exit code, byte for byte.
///
/// ## Coverage
/// The YAML declares exactly the 8 accepted shortcuts; each one, run with the
/// same params on the same fixture as its canonical command, matches it in
/// full (not by substring), and the canonical run itself succeeds, so the
/// comparison is between real output rather than two identical errors.
///
/// ## Related Requirements
/// Task 633 — T01, AF1
#[ test ]
fn t01_every_shortcut_matches_canonical_output()
{
  let expected : Vec< ( String, String ) > = EXPECTED_SHORTCUTS.iter()
    .map( | ( s, c ) | ( ( *s ).to_string(), ( *c ).to_string() ) )
    .collect();
  let declared = declared_shortcuts();
  assert_eq!( declared, expected, "unilang.commands.yaml must declare exactly the accepted shortcuts" );

  let home = tempfile::TempDir::new().unwrap();
  let cwd  = tempfile::TempDir::new().unwrap();
  common::write_pinned_session( home.path(), cwd.path() );

  for ( shortcut, canonical ) in &declared
  {
    let params : &[ &str ] = if shortcut == ".search" { &[ "query::entry" ] } else { &[] };
    let via_shortcut  = common::clg_in( home.path(), cwd.path(), &[ &[ shortcut.as_str() ], params ].concat() );
    let via_canonical = common::clg_in( home.path(), cwd.path(), &[ &[ canonical.as_str() ], params ].concat() );

    common::assert_exit( &via_canonical, 0 );
    assert_eq!( via_shortcut.status.code(), via_canonical.status.code(), "{shortcut} vs {canonical}: exit codes differ" );
    assert_eq!( common::stdout( &via_shortcut ), common::stdout( &via_canonical ), "{shortcut} vs {canonical}: stdout differs" );
    assert_eq!( common::stderr( &via_shortcut ), common::stderr( &via_canonical ), "{shortcut} vs {canonical}: stderr differs" );
  }
}

/// T02: a shortcut's dot-help form renders its canonical command's help.
///
/// ## Purpose
/// The shortcut rewrite runs before help interception, so `.tail.help`
/// resolves to `.session.tail.help` instead of looking up a `.tail` command.
///
/// ## Coverage
/// Exit 0; the usage line names `.session.tail`; output is byte-identical to
/// `.session.tail.help`.
///
/// ## Related Requirements
/// Task 633 — T02
#[ test ]
fn t02_shortcut_dot_help_renders_canonical_help()
{
  let home = tempfile::TempDir::new().unwrap();
  let via_shortcut  = common::clg_in( home.path(), home.path(), &[ ".tail.help" ] );
  let via_canonical = common::clg_in( home.path(), home.path(), &[ ".session.tail.help" ] );

  common::assert_exit( &via_shortcut, 0 );
  common::assert_exit( &via_canonical, 0 );
  let text = common::stdout( &via_shortcut );
  assert!( text.contains( "Usage: clg .session.tail" ), ".tail.help must render .session.tail's help:\n{text}" );
  assert_eq!( text, common::stdout( &via_canonical ), ".tail.help must match .session.tail.help byte-for-byte" );
}

/// T03: a shortcut's space-help form renders its canonical command's help.
///
/// ## Purpose
/// `<shortcut> help` must resolve like `<canonical> help`, whether the two
/// tokens arrive as separate argv elements or joined in one.
///
/// ## Coverage
/// `clg .tail help` and `clg ".tail help"` both exit 0 and are byte-identical
/// to `clg .session.tail.help`.
///
/// ## Related Requirements
/// Task 633 — T03
#[ test ]
fn t03_shortcut_space_help_renders_canonical_help()
{
  let home = tempfile::TempDir::new().unwrap();
  let expected = common::stdout( &common::clg_in( home.path(), home.path(), &[ ".session.tail.help" ] ) );
  assert!( expected.contains( "Usage: clg .session.tail" ), ".session.tail.help must render its help:\n{expected}" );

  for args in [ &[ ".tail", "help" ][ .. ], &[ ".tail help" ][ .. ] ]
  {
    let out = common::clg_in( home.path(), home.path(), args );
    common::assert_exit( &out, 0 );
    assert_eq!( common::stdout( &out ), expected, "{args:?} must match .session.tail.help byte-for-byte" );
  }
}

/// T04: a shortcut entered in the REPL runs its canonical command.
///
/// ## Purpose
/// The REPL applies the same shortcut rewrite as one-shot mode.
///
/// ## Coverage
/// One REPL session runs `.tail` then `.session.tail`. With the banner and the
/// closing `> Goodbye!` stripped, stdout is `> ` + A + `> ` + B, so the two
/// outputs match exactly when it splits into two identical halves. Each half
/// carries the fixture's newest entry, and stderr is empty.
///
/// ## Related Requirements
/// Task 633 — T04
#[ test ]
fn t04_shortcut_in_repl_matches_canonical()
{
  let home = tempfile::TempDir::new().unwrap();
  let cwd  = tempfile::TempDir::new().unwrap();
  common::write_pinned_session( home.path(), cwd.path() );

  let out = common::repl_run( &mut common::clg_isolated( home.path(), cwd.path() ), ".tail\n.session.tail\nexit\n" );

  common::assert_exit( &out, 0 );
  assert!( common::stderr( &out ).is_empty(), "REPL must not report an error:\n{}", common::stderr( &out ) );
  let text = common::stdout( &out );
  let body = text
    .strip_prefix( "Claude Code Storage CLI\nType 'help' for available commands, 'exit' to quit.\n\n" )
    .and_then( | rest | rest.strip_suffix( "> Goodbye!\n" ) )
    .unwrap_or_else( || panic!( "unexpected REPL framing:\n{text}" ) );
  let mid = body.len() / 2;
  assert!( body.len() % 2 == 0 && body.is_char_boundary( mid ), ".tail and .session.tail REPL outputs differ:\n{body}" );
  let ( first, second ) = body.split_at( mid );
  assert_eq!( first, second, ".tail and .session.tail REPL outputs differ" );
  assert!( first.starts_with( "> " ) && first.contains( "entry 5" ), "REPL .tail must print the session tail:\n{first}" );
}

/// T07: every shortcut declaration obeys the shortcut invariants.
///
/// ## Purpose
/// A shortcut is one segment, unique, and strictly shorter than its canonical
/// name, and it never equals a command name, a subject token, or a help
/// token, any of which would shadow something already reachable.
///
/// ## Coverage
/// Parses `unilang.commands.yaml` directly. At least one shortcut must be
/// declared, so an empty declaration list fails instead of passing vacuously.
///
/// ## Related Requirements
/// Task 633 — T07
#[ test ]
fn t07_shortcut_declarations_obey_invariants()
{
  let commands = common::yaml_commands();
  let names : Vec< &str > = commands.iter().map( | ( name, _ ) | name.as_str() ).collect();
  let subjects : Vec< String > = names.iter()
    .map( | name | format!( ".{}", name.trim_start_matches( '.' ).split( '.' ).next().unwrap_or( "" ) ) )
    .collect();
  let shortcuts = declared_shortcuts();
  assert!( !shortcuts.is_empty(), "unilang.commands.yaml declares no shortcuts" );

  let mut seen : Vec< &str > = Vec::new();
  for ( shortcut, canonical ) in &shortcuts
  {
    let segment = shortcut.strip_prefix( '.' ).unwrap_or_else( || panic!( "{shortcut}: must start with '.'" ) );
    assert!( !segment.is_empty() && !segment.contains( '.' ), "{shortcut}: must be exactly one segment" );
    assert!( !seen.contains( &shortcut.as_str() ), "{shortcut}: declared more than once" );
    assert!( !names.contains( &shortcut.as_str() ), "{shortcut}: equals a command name" );
    assert!( !subjects.contains( shortcut ), "{shortcut}: equals a subject token, hiding that namespace's help" );
    assert!( !HELP_TOKENS.contains( &shortcut.as_str() ), "{shortcut}: equals a help token" );
    assert!( shortcut.len() < canonical.len(), "{shortcut}: must be shorter than {canonical}" );
    seen.push( shortcut );
  }
}
