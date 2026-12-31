//! Canonical `.subject.verb` command names: dispatch, namespace help, and the grouped listing.
//!
//! ## Source
//!
//! - Task 633 (`clg` `.subject.verb` command names) — Test Matrix T05, T06, T08-T13
//! - `docs/cli/command/readme.md` — the 16-command registry
//!
//! ## Coverage
//!
//! - T05: each bare subject token prints namespace help listing only its own commands
//! - T06: bare `.usage` (formerly a command) is namespace help
//! - T08: removed non-shortcut names are unknown commands
//! - T09: `.session.show session_id::ID` renders the session detail
//! - T10: `.session.show` requires `session_id::`
//! - T11: `.project.show` and `.session.show` reject each other's parameters
//! - T12: `clg .` lists every command under its subject heading, shortcut on its row
//! - T13: all 16 canonical names dispatch to a routine

mod common;

/// The 16 canonical command names, sorted.
const CANONICAL : &[ &str ] =
&[
  ".project.exists",
  ".project.list",
  ".project.locate",
  ".project.show",
  ".session.export",
  ".session.locate",
  ".session.search",
  ".session.show",
  ".session.tail",
  ".session_dir.ensure",
  ".session_dir.locate",
  ".storage.count",
  ".storage.show",
  ".usage.aggregate",
  ".usage.list",
  ".usage.price",
];

/// Every subject with its `clg .` group heading, in display order.
const SUBJECTS : &[ ( &str, &str ) ] =
&[
  ( "storage",     "Storage" ),
  ( "project",     "Project" ),
  ( "session",     "Session" ),
  ( "session_dir", "Session directory" ),
  ( "usage",       "Usage" ),
];

/// First segment of a `.subject.verb` name: `.session_dir.locate` → `session_dir`.
fn subject_of( name : &str ) -> &str
{
  name.trim_start_matches( '.' ).split( '.' ).next().unwrap_or( "" )
}

/// T05: a bare subject token prints that namespace's help and nothing else.
///
/// ## Purpose
/// `.session` is a discoverable entry point (exit 0), not an unknown command,
/// and its help must never leak another namespace's commands.
///
/// ## Coverage
/// For each of the 5 subjects: exit 0; every command the YAML declares under
/// that subject appears, and no command of any other subject does. Matching
/// is segment-wise, so `.session` help can't list `.session_dir.*`.
///
/// ## Related Requirements
/// Task 633 — T05, AF2
#[ test ]
fn t05_subject_token_prints_only_its_namespace()
{
  let home = tempfile::TempDir::new().unwrap();
  let commands = common::yaml_commands();

  for ( subject, _ ) in SUBJECTS
  {
    let token = format!( ".{subject}" );
    let out = common::clg_in( home.path(), home.path(), &[ &token ] );
    common::assert_exit( &out, 0 );
    let text = common::stdout( &out );

    let mut own = 0;
    for ( name, _ ) in &commands
    {
      if subject_of( name ) == *subject
      {
        own += 1;
        assert!( text.contains( name.as_str() ), "{token} namespace help must list {name}:\n{text}" );
      }
      else
      {
        assert!( !text.contains( name.as_str() ), "{token} namespace help must not list {name}:\n{text}" );
      }
    }
    assert!( own > 0, "unilang.commands.yaml declares no {token}.* command" );
  }
}

/// T06: bare `.usage` is namespace help, not the old usage table.
///
/// ## Purpose
/// `.usage` was a command before it became the `usage` subject; it must now
/// print namespace help rather than run anything.
///
/// ## Coverage
/// Exit 0; lists `.usage.list`, `.usage.aggregate`, and `.usage.price`.
///
/// ## Related Requirements
/// Task 633 — T06
#[ test ]
fn t06_bare_usage_is_namespace_help()
{
  let home = tempfile::TempDir::new().unwrap();
  let out = common::clg_in( home.path(), home.path(), &[ ".usage" ] );

  common::assert_exit( &out, 0 );
  let text = common::stdout( &out );
  for name in [ ".usage.list", ".usage.aggregate", ".usage.price" ]
  {
    assert!( text.contains( name ), ".usage namespace help must list {name}:\n{text}" );
  }
}

/// T08: removed non-shortcut names are unknown commands.
///
/// ## Purpose
/// Renamed commands get no compatibility alias, and the deprecated `.list` is
/// gone. `.session.dir` in particular must fail rather than print help: its
/// first segment `session` is a subject, but `dir` is no verb of it.
///
/// ## Coverage
/// Each removed name exits 1 with the unknown-command error naming it.
///
/// ## Related Requirements
/// Task 633 — T08, C8
#[ test ]
fn t08_removed_names_are_unknown_commands()
{
  let home = tempfile::TempDir::new().unwrap();

  for old in [ ".project.path", ".session.path", ".session.dir", ".session.ensure", ".export", ".list" ]
  {
    let out = common::clg_in( home.path(), home.path(), &[ old ] );
    common::assert_exit( &out, 1 );
    let err = common::stderr( &out );
    assert!( err.contains( &format!( "The command '{old}' was not found" ) ), "{old}: expected the unknown-command error, got: {err}" );
  }
}

/// T09: `.session.show` renders the session detail `.show session_id::` used to.
///
/// ## Purpose
/// The session-detail branch of the old `.show` moves to `.session.show`
/// unchanged.
///
/// ## Coverage
/// Exit 0; the session header, the key:val attribute block, and every entry's
/// content are all present.
///
/// ## Related Requirements
/// Task 633 — T09
#[ test ]
fn t09_session_show_renders_session_detail()
{
  let home = tempfile::TempDir::new().unwrap();
  let cwd  = tempfile::TempDir::new().unwrap();
  common::write_pinned_session( home.path(), cwd.path() );

  let out = common::clg_in( home.path(), cwd.path(), &[ ".session.show", "session_id::-default_topic" ] );

  common::assert_exit( &out, 0 );
  let text = common::stdout( &out );
  for line in [ "Session: -default_topic · 6 entries", "Agent Session: false", "Total Entries: 6", "User Entries: 3", "Assistant Entries: 3" ]
  {
    assert!( text.contains( line ), ".session.show must render {line:?}:\n{text}" );
  }
  for i in 0..6
  {
    assert!( text.contains( &format!( "entry {i}" ) ), ".session.show must render entry {i}:\n{text}" );
  }
}

/// T10: `.session.show` requires `session_id::`.
///
/// ## Purpose
/// With no session to show, the command must fail on the missing argument
/// instead of falling back to a project overview the way the old `.show` did.
///
/// ## Coverage
/// Exit 1 with the missing-argument error for `session_id`.
///
/// ## Related Requirements
/// Task 633 — T10, C4
#[ test ]
fn t10_session_show_requires_session_id()
{
  let home = tempfile::TempDir::new().unwrap();
  let out = common::clg_in( home.path(), home.path(), &[ ".session.show" ] );

  common::assert_exit( &out, 1 );
  let err = common::stderr( &out );
  assert!( err.contains( "The required argument 'session_id' is missing" ), "expected the missing session_id error, got: {err}" );
}

/// T11: the split commands reject each other's parameters.
///
/// ## Purpose
/// `.show`'s parameters are partitioned: session-only ones belong to
/// `.session.show`, project-overview-only ones to `.project.show`.
///
/// ## Coverage
/// `.project.show` rejects `session_id::`, `scope::`, `path::`,
/// `show_metadata::`, `show_stat::`, and `show_tokens::`; `.session.show`
/// rejects `last::` and `detail::`. Each exits 1 with the unknown-parameter
/// error naming the parameter.
///
/// ## Related Requirements
/// Task 633 — T11, C4
#[ test ]
fn t11_split_show_commands_reject_each_others_params()
{
  let home = tempfile::TempDir::new().unwrap();
  let cases : &[ ( &[ &str ], &str ) ] =
  &[
    ( &[ ".project.show", "session_id::x" ],                     "session_id" ),
    ( &[ ".project.show", "scope::under" ],                      "scope" ),
    ( &[ ".project.show", "path::/tmp" ],                        "path" ),
    ( &[ ".project.show", "show_metadata::1" ],                  "show_metadata" ),
    ( &[ ".project.show", "show_stat::1" ],                      "show_stat" ),
    ( &[ ".project.show", "show_tokens::1" ],                    "show_tokens" ),
    ( &[ ".session.show", "session_id::x", "last::5" ],          "last" ),
    ( &[ ".session.show", "session_id::x", "detail::sessions" ], "detail" ),
  ];

  for ( args, name ) in cases
  {
    let out = common::clg_in( home.path(), home.path(), args );
    common::assert_exit( &out, 1 );
    let err = common::stderr( &out );
    assert!( err.contains( &format!( "Unknown parameter '{name}'" ) ), "{args:?}: expected the unknown-parameter error, got: {err}" );
  }
}

/// T12: `clg .` groups every command under its subject heading.
///
/// ## Purpose
/// The top-level listing is organized by subject, and a shortcut is shown on
/// its canonical command's row, never as a row of its own.
///
/// ## Coverage
/// For every command in the YAML: it has a row; the nearest subject heading
/// above that row is its own subject's heading; every declared shortcut
/// appears on that row as `(shortcut)` and starts no row itself.
///
/// ## Related Requirements
/// Task 633 — T12
#[ test ]
fn t12_top_level_help_groups_commands_by_subject()
{
  let home = tempfile::TempDir::new().unwrap();
  let out = common::clg_in( home.path(), home.path(), &[ "." ] );
  common::assert_exit( &out, 0 );
  let text = common::stdout( &out );
  let lines : Vec< &str > = text.lines().collect();
  let headings : Vec< &str > = SUBJECTS.iter().map( | ( _, heading ) | *heading ).collect();

  for ( name, aliases ) in common::yaml_commands()
  {
    let row = lines.iter()
      .position( | line | line.split_whitespace().next() == Some( name.as_str() ) )
      .unwrap_or_else( || panic!( "{name} has no row in `clg .`:\n{text}" ) );
    let heading = lines[ ..row ].iter().rev().map( | line | line.trim() ).find( | line | headings.contains( line ) )
      .unwrap_or_else( || panic!( "{name}'s row has no subject heading above it:\n{text}" ) );
    let Some( ( _, expected ) ) = SUBJECTS.iter().find( | ( subject, _ ) | *subject == subject_of( &name ) ) else
    {
      panic!( "{name}: subject is not one of the 5 declared subjects" );
    };
    assert_eq!( heading, *expected, "{name} must be listed under {expected:?}:\n{text}" );
    for alias in &aliases
    {
      assert!( lines[ row ].contains( &format!( "({alias})" ) ), "{name}'s row must show its shortcut ({alias}):\n{}", lines[ row ] );
      assert!(
        lines.iter().all( | line | line.split_whitespace().next() != Some( alias.as_str() ) ),
        "shortcut {alias} must not get a row of its own:\n{text}"
      );
    }
  }
}

/// T13: every canonical name dispatches to its routine.
///
/// ## Purpose
/// The YAML declares exactly the 16 canonical names, and each one, given its
/// minimal valid parameters, runs rather than failing lookup.
///
/// ## Coverage
/// Declared names equal `CANONICAL`; every command exits 0 against a fixture
/// session, with no unknown-command error. `.session.export` writes into the
/// test's own temp `cwd`.
///
/// ## Related Requirements
/// Task 633 — T13, M1
#[ test ]
fn t13_every_canonical_command_dispatches()
{
  let mut declared : Vec< String > = common::yaml_commands().into_iter().map( | ( name, _ ) | name ).collect();
  declared.sort();
  assert_eq!( declared, CANONICAL, "unilang.commands.yaml must declare exactly the 16 canonical commands" );

  let home = tempfile::TempDir::new().unwrap();
  let cwd  = tempfile::TempDir::new().unwrap();
  common::write_pinned_session( home.path(), cwd.path() );
  let export_to = format!( "output::{}", cwd.path().join( "export.md" ).display() );

  for name in CANONICAL
  {
    let params : Vec< &str > = match *name
    {
      ".session.show"   => vec![ "session_id::-default_topic" ],
      ".session.export" => vec![ "session_id::-default_topic", &export_to ],
      ".session.search" => vec![ "query::entry" ],
      _                 => vec![],
    };
    let out = common::clg_in( home.path(), cwd.path(), &[ &[ *name ], params.as_slice() ].concat() );
    let err = common::stderr( &out );
    assert!( !err.contains( "was not found" ), "{name}: must dispatch, got: {err}" );
    common::assert_exit( &out, 0 );
  }
}
