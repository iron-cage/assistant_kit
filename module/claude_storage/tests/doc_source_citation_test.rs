//! The docs cite source by the name of what they cite, never by its line.
//!
//! ## Coverage
//!
//! Each inline code span in the prose of `docs/`, `tests/docs/`, `readme.md` and
//! `tests/readme.md`:
//!
//! - no span gives a line: `tail.rs:120`, `changelog.md:106` and a bare `:71`
//!   are refused, since any edit above the line moves what it points at;
//! - a `src/` or `tests/` path names a file the crate has;
//! - an item cited with its file is one that file defines, in each form the
//!   docs cite one: `` `tail_routine()` (`src/cli/tail.rs`) ``,
//!   `` `src/cli/tail.rs`'s `tail_routine` `` and `` `tail_routine` in `src/cli/tail.rs` ``
//!   (or `from`), where a list such as `` `a`/`b` in `src/cli/tail.rs` `` cites each.
//!
//! No link gives a line either, as `[doc](page.md) line 19` would.
//!
//! Fenced blocks are left alone: a line number in shown compiler output is part
//! of what's shown, not a citation. Spans are found as `CommonMark` finds them, so
//! a double-backtick span quoting a citation doesn't make one, and an unmatched
//! run is literal text. An item counts as declared only after a declaring word,
//! outside a comment: a call or a mention in a comment doesn't declare it. `let`
//! is one, since the docs cite a binding such as `cli_main.rs`'s `routines` map.
//!
//! ## Test Case Index
//!
//! | ID | Test Name | Category |
//! |----|-----------|----------|
//! | BUG-664 | `bug_664_doc_citations_name_items_not_lines` | Docs |
// BUG-664 — the docs' source citations name an item and its file, not a line
// BUG-669 — pairs spans with the shared `backtick_run` and `closing_run`
// BUG-672 — `prose_lines` reads fences through the shared `Fences`

mod common;

use std::path::{ Path, PathBuf };

/// The kinds of file a `name.ext:N` span cites a line of.
const CITED_KINDS : [ &str; 7 ] = [ "rs", "md", "toml", "yaml", "yml", "json", "sh" ];

/// Words that declare an item: the word after one is the item's name.
const DECLARES : [ &str; 10 ] =
  [ "fn", "struct", "enum", "trait", "type", "const", "static", "mod", "union", "let" ];

/// The lines of `doc`'s prose, as `( line, text )`; fenced blocks are left out.
fn prose_lines( doc : &str ) -> Vec< ( usize, &str ) >
{
  let mut lines = Vec::new();
  let mut fenced = false;
  for ( index, line ) in doc.lines().enumerate()
  {
    if line.trim_start().starts_with( "```" )
    {
      fenced = !fenced;
    }
    else if !fenced
    {
      lines.push( ( index + 1, line ) );
    }
  }
  lines
}

/// Each inline code span in `line`, as `( span, rest )`, `rest` being what
/// follows the span on its line, where a cited file would be.
fn line_spans( line : &str ) -> Vec< ( &str, &str ) >
{
  let mut spans = Vec::new();
  let mut at = 0;
  while let Some( open ) = line[ at.. ].find( '`' ).map( | offset | at + offset )
  {
    let ticks = common::backtick_run( line, open );
    if let Some( close ) = common::closing_run( line, open + ticks, ticks )
    {
      spans.push( ( line[ open + ticks..close ].trim(), &line[ close + ticks.. ] ) );
      at = close + ticks;
    }
    else
    {
      // an unmatched run is literal text
      at = open + ticks;
    }
  }
  spans
}

/// The line number a link in `line` cites, as `[doc](page.md) line 19` does.
fn linked_line( line : &str ) -> Option< &str >
{
  line.match_indices( ") line " ).find_map( | ( at, lead ) |
  {
    let target = line[ ..at ].rsplit_once( "](" )?.1;
    let after = &line[ at + lead.len().. ];
    let digits = after.find( | c : char | !c.is_ascii_digit() ).unwrap_or( after.len() );
    ( target.contains( ".md" ) && digits > 0 ).then_some( &after[ ..digits ] )
  })
}

/// Whether `span` gives a line: `file.ext:N` for a cited kind of file, or a bare `:N`.
fn gives_line( span : &str ) -> bool
{
  let Some( ( file, line ) ) = span.split_once( ':' ) else { return false };
  let numbered = line.starts_with( | c : char | c.is_ascii_digit() )
    && line.chars().all( | c | c.is_ascii_digit() || ",-:".contains( c ) );
  let cited = file.is_empty() || file.rsplit_once( '.' ).is_some_and( | ( stem, kind ) |
    !stem.is_empty() && !file.contains( char::is_whitespace ) && CITED_KINDS.contains( &kind ) );
  numbered && cited
}

/// The file `span` cites in the crate's own sources, a `src/…` or `tests/…` `.rs`
/// path, without any line it gives; a glob such as `tests/*.rs` cites no one file.
fn crate_path( span : &str ) -> Option< &str >
{
  let path = span.split( ':' ).next()?;
  let sourced = path.starts_with( "src/" ) || path.starts_with( "tests/" );
  let single = !path.contains( | c : char | c.is_whitespace() || "*?[{".contains( c ) );
  let rust = std::path::Path::new( path ).extension().is_some_and( | extension | extension == "rs" );
  ( sourced && single && rust ).then_some( path )
}

/// `span` as an item's name, less a trailing `()`: an identifier, or `None`.
fn identifier( span : &str ) -> Option< &str >
{
  let name = span.strip_suffix( "()" ).unwrap_or( span );
  let valid = name.starts_with( | c : char | c.is_ascii_alphabetic() || c == '_' )
    && name.chars().all( | c | c.is_ascii_alphanumeric() || c == '_' );
  valid.then_some( name )
}

/// The item a span cites with its file, as `( name, path )`: the span is the
/// name in `` `name()` (`src/…`) `` and `` `name` in `src/…` `` (or `from`, or
/// first of a list `` `name`/`other` in `src/…` ``), and the path in
/// `` `src/…`'s `name` ``.
fn cited_item< 'a >( span : &'a str, rest : &'a str ) -> Option< ( &'a str, &'a str ) >
{
  if let Some( path ) = crate_path( span )
  {
    let item = rest.strip_prefix( "'s `" )?.split( '`' ).next()?;
    return Some( ( identifier( item )?, path ) );
  }
  let name = identifier( span )?;
  let mut rest = rest;
  while let Some( listed ) = rest.strip_prefix( "/`" )
  {
    rest = listed.split_once( '`' )?.1;
  }
  let path = [ " (`", " in `", " from `" ].iter()
    .find_map( | lead | rest.strip_prefix( lead ) )?
    .split( '`' )
    .next()?;
  Some( ( name, crate_path( path )? ) )
}

/// Whether the Rust source `code` declares an item called `name`; comment lines
/// don't count.
fn declares( code : &str, name : &str ) -> bool
{
  code.lines()
    .filter( | line | !line.trim_start().starts_with( "//" ) )
    .any( | line |
    {
      let words : Vec< &str > = line.split( | c : char | !( c.is_ascii_alphanumeric() || c == '_' ) )
        .filter( | word | !word.is_empty() )
        .collect();
      words.windows( 2 ).any( | pair | DECLARES.contains( &pair[ 0 ] ) && pair[ 1 ] == name )
    })
}

/// Each citation in `doc` that gives a line, cites a file `root` doesn't have,
/// or cites an item its file doesn't declare; `checked` counts the files cited.
fn citation_problems( name : &str, doc : &str, root : &Path, checked : &mut usize ) -> Vec< String >
{
  let mut problems = Vec::new();
  for ( line, text ) in prose_lines( doc )
  {
    for ( span, rest ) in line_spans( text )
    {
      let at = format!( "{name}:{line}: `{span}`" );
      if gives_line( span )
      {
        problems.push( format!( "{at}: gives a line; name what it cites instead" ) );
      }
      if let Some( path ) = crate_path( span )
      {
        *checked += 1;
        if !root.join( path ).is_file()
        {
          problems.push( format!( "{at}: no such file" ) );
        }
      }
      if let Some( ( item, path ) ) = cited_item( span, rest )
      {
        let file = root.join( path );
        // a missing file is reported at its own span
        if file.is_file()
        {
          let code = std::fs::read_to_string( &file )
            .unwrap_or_else( | e | panic!( "Failed to read {}: {e}", file.display() ) );
          if !declares( &code, item )
          {
            problems.push( format!( "{at}: `{path}` declares no `{item}`" ) );
          }
        }
      }
    }
    if let Some( number ) = linked_line( text )
    {
      problems.push( format!( "{name}:{line}: a link gives line {number}; name what it cites instead" ) );
    }
  }
  problems
}

// test_kind: bug_reproducer(BUG-664)
//
// ## Root Cause
// The docs cited source by file and line. Each citation was right when
// written, and every edit above its line moved what it pointed at: 113 of the
// 122 no longer landed, and three named items since renamed or deleted.
//
// ## Why Not Caught
// No test read a doc's citations, and a wrong line reads like a right one.
//
// ## Fix Applied
// Each citation names its item and the file declaring it, and gives no line;
// the 12-command audit names the routines of its own time at its commit. This
// test checks every citation the docs' prose makes, `tests/readme.md`'s too,
// in each form they cite an item.
//
// ## Prevention
// A citation giving a line, a path to no file, or an item its file doesn't
// declare fails this test, naming the doc and line.
//
// ## Pitfall
// A line number is a position, not a name: cite the item, which an edit above
// it doesn't move.

/// BUG-664: no doc cites a line, and every file and item a doc cites exists.
#[ test ]
fn bug_664_doc_citations_name_items_not_lines()
{
  // The check itself, on a crate of one file, which declares `kept`, binds
  // `bound` and only mentions `absent`, in a comment and a call. The sample
  // holds twelve faults, one span after a quoted and one after an unmatched
  // backtick run, and one in each form an item is cited in; its good
  // citations, glob, `lines` and fenced line hold none.
  let sample_crate = tempfile::tempdir().unwrap();
  std::fs::create_dir( sample_crate.path().join( "src" ) ).unwrap();
  let code = "// fn absent() went\npub fn kept() { let bound = 1; absent(); }\n";
  std::fs::write( sample_crate.path().join( "src/lib.rs" ), code ).unwrap();
  let sample =
  [
    "`kept()` (`src/lib.rs:1`), `src/gone.rs`, `tests/gone.rs`, `absent()` (`src/lib.rs`).",
    "A bare `:71`, `notes.md:3`; `` `kept()` (`src/lib.rs:2`) `` quoted, then `src/lib.rs:4`.",
    "An unmatched `` stays literal: `src/lib.rs:5`.",
    "`kept()` (`src/lib.rs`) is fine, and `src/*.rs` names no one file.",
    "`src/lib.rs`'s `absent`, `src/lib.rs`'s `kept()`; `absent` in `src/lib.rs`, `bound` from `src/lib.rs`.",
    "`absent`/`kept()` in `src/lib.rs`, as [the notes](notes.md) line 7 say; [the notes](notes.md) lines up.",
    "```text",
    "`src/lib.rs:1` in shown output",
    "```",
  ]
  .join( "\n" );
  let flagged = citation_problems( "sample.md", &sample, sample_crate.path(), &mut 0 );
  let expected =
  [
    "sample.md:1: `src/lib.rs:1`: gives a line; name what it cites instead",
    "sample.md:1: `src/gone.rs`: no such file",
    "sample.md:1: `tests/gone.rs`: no such file",
    "sample.md:1: `absent()`: `src/lib.rs` declares no `absent`",
    "sample.md:2: `:71`: gives a line; name what it cites instead",
    "sample.md:2: `notes.md:3`: gives a line; name what it cites instead",
    "sample.md:2: `src/lib.rs:4`: gives a line; name what it cites instead",
    "sample.md:3: `src/lib.rs:5`: gives a line; name what it cites instead",
    "sample.md:5: `src/lib.rs`: `src/lib.rs` declares no `absent`",
    "sample.md:5: `absent`: `src/lib.rs` declares no `absent`",
    "sample.md:6: `absent`: `src/lib.rs` declares no `absent`",
    "sample.md:6: a link gives line 7; name what it cites instead",
  ];
  assert_eq!( flagged, expected, "the check must flag the sample's twelve faults and nothing else" );

  let root = PathBuf::from( env!( "CARGO_MANIFEST_DIR" ) );
  // `tests/readme.md` is read here only: the shared list also feeds
  // `doc_invocation_test.rs`, and this file records commands as they were.
  let mut docs = common::doc_files();
  docs.push( root.join( "tests/readme.md" ) );
  for part in [ "readme.md", "docs", "tests/docs", "tests/readme.md" ]
  {
    let read = docs.iter().any( | doc | doc.starts_with( root.join( part ) ) );
    assert!( read, "the scan must read `{part}`" );
  }
  let mut checked = 0;
  let mut problems = Vec::new();
  for doc in &docs
  {
    let text = std::fs::read_to_string( doc )
      .unwrap_or_else( | e | panic!( "Failed to read {}: {e}", doc.display() ) );
    let name = doc.strip_prefix( &root ).unwrap_or( doc ).display().to_string();
    problems.extend( citation_problems( &name, &text, &root, &mut checked ) );
  }
  assert!( checked > 100, "the docs cite a hundred-odd source files; the scan found {checked}" );
  assert!(
    problems.is_empty(),
    "{} doc citations don't name what they cite:\n{}", problems.len(), problems.join( "\n" )
  );
}
