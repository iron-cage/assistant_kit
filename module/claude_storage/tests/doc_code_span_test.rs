//! Code spans in the crate's doc comments show the text they hold.
//!
//! ## Coverage
//!
//! Each doc comment (`///` or `//!`) of every `.rs` file under `src/` and
//! `tests/` is read as rustdoc reads it: its lines join into paragraphs, a blank
//! or non-doc line or a fence ends one, and a fenced block is skipped. A code
//! span opens at a run of backticks and closes at the next run of the same
//! length, so a longer run inside it shows as backticks; no span may hold one.
//!
//! ## Test Case Index
//!
//! | ID | Test Name | Category |
//! |----|-----------|----------|
//! | BUG-669 | `bug_669_code_spans_show_no_stray_backticks` | Docs |
// BUG-669 — no doc-comment code span holds a backtick run longer than its own
// BUG-672 — `stray_runs` reads fences through the shared `Fences`

mod common;

use std::path::Path;

/// The text of a doc-comment line: what follows its `///` or `//!` and one
/// space; `None` for any other line.
fn doc_text( line : &str ) -> Option< &str >
{
  let rest = line.trim_start().strip_prefix( "//" )?;
  let text = rest.strip_prefix( '/' ).or_else( || rest.strip_prefix( '!' ) )?;
  Some( text.strip_prefix( ' ' ).unwrap_or( text ) )
}

/// The longest run of backticks in `text`.
fn longest_run( text : &str ) -> usize
{
  text.split( | c : char | c != '`' ).map( str::len ).max().unwrap_or( 0 )
}

/// Each code span in `source`'s doc comments that holds a backtick run longer
/// than its own delimiter, as `( line, span )`: the line the span opens on, and
/// the span with its delimiters.
fn stray_runs( source : &str ) -> Vec< ( usize, String ) >
{
  let mut found = Vec::new();
  // The paragraph being read, joined as rustdoc joins it, and where each of its
  // lines starts in it, with that line's number.
  let mut paragraph = String::new();
  let mut starts : Vec< ( usize, usize ) > = Vec::new();
  let mut fenced = false;
  for ( index, line ) in source.lines().chain( core::iter::once( "" ) ).enumerate()
  {
    let mut text = doc_text( line );
    if text.is_some_and( | text | text.trim_start().starts_with( "```" ) )
    {
      fenced = !fenced;
      text = None;
    }
    match text
    {
      Some( text ) if !fenced && !text.trim().is_empty() =>
      {
        if !paragraph.is_empty()
        {
          paragraph.push( ' ' );
        }
        starts.push( ( paragraph.len(), index + 1 ) );
        paragraph.push_str( text );
      }
      _ =>
      {
        damaged_spans( &paragraph, &starts, &mut found );
        paragraph.clear();
        starts.clear();
      }
    }
  }
  found
}

/// Pushes onto `found` each span of `paragraph` holding a backtick run longer
/// than its delimiter, with the number of the line it opens on, which `starts`
/// gives for each line's offset in the paragraph.
fn damaged_spans( paragraph : &str, starts : &[ ( usize, usize ) ], found : &mut Vec< ( usize, String ) > )
{
  let mut at = 0;
  while let Some( open ) = paragraph[ at.. ].find( '`' ).map( | offset | at + offset )
  {
    let ticks = common::backtick_run( paragraph, open );
    let Some( close ) = common::closing_run( paragraph, open + ticks, ticks )
    else
    {
      // an unmatched run is literal text
      at = open + ticks;
      continue;
    };
    if longest_run( &paragraph[ open + ticks..close ] ) > ticks
    {
      let line = starts.iter().rev()
        .find( | ( start, _ ) | *start <= open )
        .map_or( 0, | ( _, line ) | *line );
      found.push( ( line, paragraph[ open..close + ticks ].to_string() ) );
    }
    at = close + ticks;
  }
}

// test_kind: bug_reproducer(BUG-669)
//
// ## Root Cause
// The commit that wrote these doc comments wrapped each `name::value` word of a
// command already inside a code span in a run of two or three backticks, often
// closing it a character early; inside a span a run of another length is text,
// so the span shows the backticks and the word splits where the run ends.
//
// ## Why Not Caught
// No test read the tests' doc comments: the doc tests read the markdown docs
// only, and in the source the runs look like emphasis.
//
// ## Fix Applied
// Each backtick run inside a span longer than the span's own delimiter is
// deleted, leaving the command as it was written, in 151 spans of 37 files.
//
// ## Prevention
// This test reads every doc comment under `src/` and `tests/` by CommonMark's
// span rule, and fails naming the file, line and span of any span holding a run
// longer than its delimiter; it checks its reading against a sample first.
//
// ## Pitfall
// A code span closes only at a run as long as the one that opened it; wrapping
// a word already inside a span never makes an inner span, it shows backticks.

/// BUG-669: no code span in a doc comment shows stray backticks.
#[ test ]
fn bug_669_code_spans_show_no_stray_backticks()
{
  // Each line starts with a quote, so this file's own reading skips them.
  let sample = concat!
  (
    "/// Run `.session_dir.ensure ``path::``... ``strategy::resum``e` now.\n",
    "/// A clean `path::x` span, and a nested `` `code` `` one.\n",
    "\n",
    "//! Over two lines, `a\n",
    "//! ``b``c` too.\n",
    "/// ```\n",
    "/// `in ``a`` fence`\n",
    "/// ```\n",
  );
  assert_eq!
  (
    stray_runs( sample ),
    vec!
    [
      ( 1, "`.session_dir.ensure ``path::``... ``strategy::resum``e`".to_string() ),
      ( 4, "`a ``b``c`".to_string() ),
    ],
    "the reading must flag the damaged spans, the one over two lines too, and pass the rest"
  );

  let root = Path::new( env!( "CARGO_MANIFEST_DIR" ) );
  let sources = common::source_files();
  assert!( sources.len() > 100, "src/ and tests/ hold over 100 Rust files; found {}", sources.len() );
  let mut problems = Vec::new();
  for path in &sources
  {
    let source = std::fs::read_to_string( path )
      .unwrap_or_else( | e | panic!( "read {}: {e}", path.display() ) );
    let file = path.strip_prefix( root ).unwrap_or( path ).display().to_string();
    for ( line, span ) in stray_runs( &source )
    {
      problems.push( format!( "{file}:{line}: {span}" ) );
    }
  }
  assert!
  (
    problems.is_empty(),
    "{} code spans show stray backticks:\n{}", problems.len(), problems.join( "\n" )
  );
}
