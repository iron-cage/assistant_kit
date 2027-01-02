//! Each Boolean parameter's doc gives every value the parser takes.
//!
//! ## Coverage
//!
//! For each parameter `unilang.commands.yaml` declares `Boolean`:
//!
//! - its doc in `docs/cli/param/`, the one whose title names it, carries the
//!   values line [`VALUES_LINE`];
//! - its row in the param index gives [`VALUES_CELL`] as its valid values;
//! - no line of its doc narrows the values to `0` and `1`.
//!
//! And the other way round: no doc in `docs/`, `tests/docs/` or the readme types
//! as `Boolean`, in a table row or a `**Type:**` line, a parameter the YAML
//! declares of another kind.
//!
//! unilang parses a Boolean from `1`, `true` or `yes` and `0`, `false` or `no`,
//! in any case, and rejects anything else, so a doc that gives only `0` and `1`
//! promises a rejection the binary never makes.
//!
//! ## Test Case Index
//!
//! | ID | Test Name | Category |
//! |----|-----------|----------|
//! | BUG-668 | `bug_668_boolean_docs_give_every_value_the_parser_takes` | Docs |
// BUG-668 — a Boolean takes `1`/`true`/`yes` and `0`/`false`/`no`, in any case

mod common;

use std::path::Path;

/// The line each Boolean parameter's doc states its values in.
const VALUES_LINE : &str = "- Valid values: `1`, `true` or `yes` turn it on; \
  `0`, `false` or `no` turn it off, in any case; anything else is an argument error (exit 1)";

/// The valid values a Boolean parameter's row in the param index gives.
const VALUES_CELL : &str = "`1`, `true`, `yes` on; `0`, `false`, `no` off";

/// Each argument name `yaml` declares of kind `Boolean`, once each: an argument
/// is a `- name: "…"` line with its `kind` on the line after.
fn boolean_arguments( yaml : &str ) -> Vec< String >
{
  let lines : Vec< &str > = yaml.lines().collect();
  let mut names = Vec::new();
  for ( index, line ) in lines.iter().enumerate()
  {
    if line.trim() != "kind: \"Boolean\""
    {
      continue;
    }
    let previous = lines[ index - 1 ].trim();
    let name = previous
      .strip_prefix( "- name: \"" )
      .and_then( | rest | rest.strip_suffix( '"' ) )
      .unwrap_or_else
      (
        || panic!( "line {}: `kind` follows `{previous}`, not its argument's name", index + 1 )
      );
    if !names.iter().any( | known : &String | known == name )
    {
      names.push( name.to_string() );
    }
  }
  names
}

/// The parameter a param doc's title names: `` # Parameter :: 41. `latest::` ``
/// names `latest`.
fn titled_parameter( doc : &str ) -> Option< &str >
{
  let title = doc.lines().next()?.strip_prefix( "# Parameter :: " )?;
  let name = title.split( '`' ).nth( 1 )?;
  name.strip_suffix( "::" )
}

/// Whether `line` narrows a Boolean to `0` and `1`: it names both digits, as
/// spans or as `0/1`, `0 or 1` and the like, but not all four words.
fn narrows( line : &str ) -> bool
{
  let span = | value : &str | line.contains( &format!( "`{value}`" ) );
  let bare = line.replace( '`', "" );
  let digits = ( span( "0" ) && span( "1" ) )
    || [ "0/1", "1/0", "0 or 1", "1 or 0" ].iter().any( | pair | bare.contains( pair ) );
  digits && ![ "true", "yes", "false", "no" ].iter().all( | word | span( word ) )
}

/// The valid values the param index's row for `name` gives: the fifth cell of
/// the row that links `` `name::` ``.
fn index_values< 'i >( index : &'i str, name : &str ) -> Option< &'i str >
{
  let link = format!( "[`{name}::`](" );
  let row = index.lines().find( | line | line.starts_with( '|' ) && line.contains( &link ) )?;
  row.split( '|' ).nth( 5 ).map( str::trim )
}

/// The one parameter `line` names as `` `name::` ``, when it names exactly one.
fn single_parameter( line : &str ) -> Option< String >
{
  let mut names : Vec< &str > = line
    .split( '`' )
    .skip( 1 )
    .step_by( 2 )
    .filter_map( | span | span.strip_suffix( "::" ) )
    .filter( | name | !name.is_empty() && name.chars().all( | c | c.is_ascii_alphanumeric() || c == '_' ) )
    .collect();
  names.sort_unstable();
  names.dedup();
  ( names.len() == 1 ).then( || names[ 0 ].to_string() )
}

/// Each line of `doc` that types a parameter `Boolean`, by number, with the
/// parameter it types: a table row naming one `` `name::` `` beside a `Boolean`
/// cell, or a `**Type:** Boolean` line, which types the doc's titled parameter.
fn typed_boolean( doc : &str ) -> Vec< ( usize, String ) >
{
  let mut typed = Vec::new();
  for ( index, line ) in doc.lines().enumerate()
  {
    let name = if line.trim_end() == "**Type:** Boolean"
    {
      titled_parameter( doc ).map( str::to_string )
    }
    else if line.starts_with( '|' ) && line.split( '|' ).any( | cell | cell.trim() == "Boolean" )
    {
      single_parameter( line )
    }
    else
    {
      None
    };
    if let Some( name ) = name
    {
      typed.push( ( index + 1, name ) );
    }
  }
  typed
}

// test_kind: bug_reproducer(BUG-668)
//
// ## Root Cause
// The Boolean parameters' docs were written to what each meant to allow, `0`
// and `1`, while the values a parameter takes come from the parser of its
// declared kind: unilang takes `true`, `yes`, `false` and `no` too, in any case.
// Read the same way, `agents::`, an `Integer` checked for `0` or `1`, was typed
// `Boolean` in three docs.
//
// ## Why Not Caught
// Nothing compared a doc's values with its parameter's kind. The specs that
// disagreed with the binary had tests written to the binary instead, one named
// `ec_3_case_sensitive_true_rejected` while asserting acceptance. This test's
// first version started from the YAML's Booleans, so a doc typing another
// parameter `Boolean` went unread.
//
// ## Fix Applied
// Each Boolean parameter's doc carries one values line, and its index row the
// six spellings; the narrowing wording is gone from the docs, the dictionary and
// `src/cli/mod.rs`, and the specs expect what the parser does. Every doc types
// `agents::` as the `Integer` it is.
//
// ## Prevention
// This test takes the Boolean parameters from `unilang.commands.yaml`, so a new
// one fails it until its doc and index row give the values, and it refuses any
// line of a Boolean doc that names `0` and `1` without the other four. It also
// refuses any doc line that types `Boolean` a parameter of another kind.
//
// ## Pitfall
// A parameter's values come from its declared kind's parser, not from what its
// doc meant to allow; a doc that narrows them promises a rejection the binary
// never makes.

/// BUG-668: every Boolean parameter's doc and index row give the six values the
/// parser takes, no Boolean doc narrows them to `0` and `1`, and no doc types
/// another parameter `Boolean`.
#[ test ]
fn bug_668_boolean_docs_give_every_value_the_parser_takes()
{
  let sample = "# Parameter :: 9. `flag::`\n\n**Type:** Boolean\n\n\
    | 9 | [`flag::`](09_flag.md) | Boolean | optional |\n| `a::`, `b::` | Boolean |\n| `c::` | Integer |\n";
  assert_eq!
  (
    typed_boolean( sample ),
    vec![ ( 3, "flag".to_string() ), ( 5, "flag".to_string() ) ],
    "the sample types `flag::` Boolean twice; a row naming two parameters, or none typed Boolean, is not read"
  );

  let root = Path::new( env!( "CARGO_MANIFEST_DIR" ) );
  let read = | path : &Path |
  {
    std::fs::read_to_string( path ).unwrap_or_else( | e | panic!( "read {}: {e}", path.display() ) )
  };
  let booleans = boolean_arguments( &read( &root.join( "unilang.commands.yaml" ) ) );
  assert!( booleans.len() >= 15, "the YAML declares 15 Boolean parameters; found {booleans:?}" );

  let param_dir = root.join( "docs/cli/param" );
  let mut docs = Vec::new();
  for entry in std::fs::read_dir( &param_dir ).expect( "list docs/cli/param" )
  {
    let path = entry.expect( "read a docs/cli/param entry" ).path();
    let doc = read( &path );
    if let Some( name ) = titled_parameter( &doc )
    {
      docs.push( ( name.to_string(), path, doc ) );
    }
  }
  let index = read( &param_dir.join( "readme.md" ) );

  let mut problems = Vec::new();
  for name in &booleans
  {
    let Some( ( _, path, doc ) ) = docs.iter().find( | ( titled, _, _ ) | titled == name )
    else
    {
      problems.push( format!( "`{name}::` has no doc in docs/cli/param/" ) );
      continue;
    };
    let file = path.file_name().unwrap().to_string_lossy();
    if !doc.lines().any( | line | line == VALUES_LINE )
    {
      problems.push( format!( "{file}: no values line for `{name}::`" ) );
    }
    if let Some( line ) = doc.lines().find( | line | narrows( line ) )
    {
      problems.push( format!( "{file}: narrows `{name}::` to `0` and `1`: {line}" ) );
    }
    match index_values( &index, name )
    {
      Some( values ) if values == VALUES_CELL => {}
      Some( values ) => problems.push( format!( "param index: `{name}::` gives {values}" ) ),
      None => problems.push( format!( "param index: no row for `{name}::`" ) ),
    }
  }
  // A doc that types `Boolean` a parameter of another kind promises it the six
  // spellings, which that kind's parser refuses.
  for path in common::doc_files()
  {
    for ( number, name ) in typed_boolean( &read( &path ) )
    {
      if !booleans.contains( &name )
      {
        let shown = path.strip_prefix( root ).unwrap_or( &path ).display().to_string();
        problems.push( format!( "{shown}:{number}: types `{name}::` Boolean, which the YAML does not" ) );
      }
    }
  }
  assert!( problems.is_empty(), "Boolean parameter docs:\n{}", problems.join( "\n" ) );
}
