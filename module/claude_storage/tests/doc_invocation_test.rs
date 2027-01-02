//! Every shell example in the docs runs a real binary, command and parameters.
//!
//! ## Coverage
//!
//! Each invocation `{binary} .command param::…` in a fenced code block or an
//! inline code span of `docs/`, `tests/docs/` or `readme.md`:
//!
//! - the binary is `clg` or `claude_storage`;
//! - the command is declared in `unilang.commands.yaml`, by name or shortcut,
//!   or is a bare subject, `.help`, or a declared command's `.help` form;
//! - each parameter is one the command declares, by name or alias.
//!
//! A word counts as a binary only in command position: first in its line or
//! span, or after `$(`, a pipe, `;`, `&&`, a prompt, a shell keyword or
//! environment assignments. Shell comments are dropped first, so prose there
//! that names a command isn't read as an invocation.
//!
//! ## Test Case Index
//!
//! | ID | Test Name | Category |
//! |----|-----------|----------|
//! | BUG-663 | `bug_663_doc_invocations_name_real_commands_and_parameters` | Docs |
// BUG-663 — the docs' shell examples run a real binary with real parameters
// BUG-664 — the doc files come from the shared `doc_files`
// BUG-672 — `code_segments` reads fences through the shared `Fences`

mod common;

use std::collections::{ HashMap, HashSet };
use std::path::PathBuf;

/// The binaries this crate builds.
const BINARIES : [ &str; 2 ] = [ "clg", "claude_storage" ];

/// Invocations a doc gives on purpose with a command nothing declares, as
/// `( doc, command )`: FT-2 shows the error for an unknown command.
const DELIBERATE : [ ( &str, &str ); 1 ] =
  [ ( "tests/docs/feature/001_cli_tool.md", ".nonexistent_command" ) ];

/// Words after which the next word is a command.
const COMMAND_AFTER : [ &str; 13 ] =
  [ "$", "!", "if", "then", "else", "elif", "do", "while", "until", "|", "||", "&&", ";" ];

/// What the docs may invoke.
struct Declared
{
  /// Each command name and shortcut, with its parameters' names and aliases.
  params : HashMap< String, HashSet< String > >,
  /// The forms that take no parameters: bare subjects and the `.help` forms.
  other : HashSet< String >,
}

impl Declared
{
  /// What `unilang.commands.yaml` declares.
  fn load() -> Self
  {
    let mut params = HashMap::new();
    let mut other = HashSet::from( [ ".help".to_string() ] );
    for command in common::yaml_command_specs()
    {
      let names : HashSet< String > = command.params.iter()
        .flat_map( | ( name, aliases ) | core::iter::once( name ).chain( aliases ) )
        .cloned()
        .collect();
      for invoked in core::iter::once( &command.name ).chain( &command.aliases )
      {
        other.insert( format!( "{invoked}.help" ) );
        params.insert( invoked.clone(), names.clone() );
      }
      if let Some( subject ) = command.name.split( '.' ).nth( 1 )
      {
        other.insert( format!( ".{subject}" ) );
      }
    }
    Self { params, other }
  }
}

/// One invocation a doc shows.
struct Invocation< 'a >
{
  binary : &'a str,
  command : &'a str,
  params : Vec< &'a str >,
}

/// The code a doc shows, as `( line, code )`: each line of a fenced block, with
/// `\` continuations joined and shell comments dropped, and each inline span.
fn code_segments( doc : &str ) -> Vec< ( usize, String ) >
{
  let mut segments = Vec::new();
  let mut fenced = false;
  let mut continued : Option< ( usize, String ) > = None;
  for ( index, line ) in doc.lines().enumerate()
  {
    if line.trim_start().starts_with( "```" )
    {
      segments.extend( continued.take() );
      fenced = !fenced;
      continue;
    }
    if !fenced
    {
      let spans = line.split( '`' ).skip( 1 ).step_by( 2 );
      segments.extend( spans.map( | span | ( index + 1, span.to_string() ) ) );
      continue;
    }
    let ( start, mut code ) = continued.take().unwrap_or_else( || ( index + 1, String::new() ) );
    let line = without_comment( line );
    if let Some( head ) = line.strip_suffix( '\\' )
    {
      code.push_str( head );
      code.push( ' ' );
      continued = Some( ( start, code ) );
    }
    else
    {
      code.push_str( line );
      segments.push( ( start, code ) );
    }
  }
  segments
}

/// `line` up to a shell comment: a `#` first on the line or after a space.
fn without_comment( line : &str ) -> &str
{
  let cut = line.char_indices()
    .find( | &( at, c ) | c == '#' && ( at == 0 || line[ ..at ].ends_with( char::is_whitespace ) ) )
    .map_or( line.len(), | ( at, _ ) | at );
  line[ ..cut ].trim_end()
}

/// The invocations in one line or span of code.
fn invocations( code : &str ) -> Vec< Invocation< '_ > >
{
  let words : Vec< &str > = code.split_whitespace().collect();
  let mut found = Vec::new();
  for at in 1..words.len()
  {
    let Some( command ) = command_word( words[ at ] ) else { continue };
    let Some( ( prefix, binary ) ) = binary_word( words[ at - 1 ] ) else { continue };
    if prefix.is_empty() && !command_position( &words[ ..at - 1 ] )
    {
      continue;
    }
    // A command word that ends the invocation itself, as in `$(clg .storage.show)`, has no parameters.
    let closed = command.len() < words[ at ].len();
    let params = if closed { Vec::new() } else { param_names( &words[ at + 1.. ] ) };
    found.push( Invocation { binary, command, params } );
  }
  found
}

/// `word` as a command, when it is one: `.` and a name, alone or before a
/// closing `)` or `;`.
fn command_word( word : &str ) -> Option< &str >
{
  if !word.strip_prefix( '.' )?.starts_with( | c : char | c.is_ascii_lowercase() )
  {
    return None;
  }
  let in_name = | c : char | c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.';
  let end = word.find( | c : char | !in_name( c ) ).unwrap_or( word.len() );
  let after = &word[ end.. ];
  let command = word[ ..end ].trim_end_matches( '.' );
  ( after.is_empty() || after.starts_with( [ ')', ';' ] ) ).then_some( command )
}

/// `word` as `( prefix, name )` when it ends with a name a binary could have,
/// after nothing, `(` or a backtick.
fn binary_word( word : &str ) -> Option< ( &str, &str ) >
{
  let start = word.char_indices().rev()
    .find( | &( _, c ) | !( c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' ) )
    .map_or( 0, | ( at, c ) | at + c.len_utf8() );
  let ( prefix, name ) = word.split_at( start );
  let named = name.starts_with( | c : char | c.is_ascii_lowercase() );
  ( named && ( prefix.is_empty() || prefix.ends_with( [ '(', '`' ] ) ) ).then_some( ( prefix, name ) )
}

/// Whether the word after `before` is in command position: nothing precedes it
/// but environment assignments, or they follow a prompt, a shell keyword or a
/// separator.
fn command_position( before : &[ &str ] ) -> bool
{
  let mut rest = before;
  while let Some( ( &last, head ) ) = rest.split_last()
  {
    if is_assignment( last ) || last == "env"
    {
      rest = head;
    }
    else if head.last() == Some( &"-u" )
    {
      rest = &head[ ..head.len() - 1 ];
    }
    else
    {
      return COMMAND_AFTER.contains( &last ) || last.ends_with( [ ';', '|', '(' ] ) || last.ends_with( "&&" );
    }
  }
  true
}

/// Whether `word` is an environment assignment: `NAME=value`, the name upper-case.
fn is_assignment( word : &str ) -> bool
{
  word.split_once( '=' ).is_some_and( | ( name, _ ) |
    !name.is_empty() && name.chars().all( | c | c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' ) )
}

/// The parameter names among an invocation's words, up to the word that ends it.
fn param_names< 'a >( words : &[ &'a str ] ) -> Vec< &'a str >
{
  let mut names = Vec::new();
  for &word in words
  {
    if word.starts_with( [ '|', '&', ';', '>', '<' ] ) || word.starts_with( "2>" )
    {
      break;
    }
    let arg = word.split( [ ')', ';' ] ).next().unwrap_or( word ).trim_start_matches( [ '\'', '"' ] );
    if let Some( ( name, _ ) ) = arg.split_once( "::" )
    {
      if name.starts_with( | c : char | c.is_ascii_lowercase() || c == '_' )
        && name.chars().all( | c | c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' )
      {
        names.push( name );
      }
    }
    if word.contains( [ ')', ';' ] )
    {
      break;
    }
  }
  names
}

/// What's wrong with each invocation in the doc `name`, one line each; counts
/// the invocations it checks into `checked`.
fn doc_problems( name : &str, doc : &str, declared : &Declared, checked : &mut usize ) -> Vec< String >
{
  let mut problems = Vec::new();
  for ( line, code ) in code_segments( doc )
  {
    for invocation in invocations( &code )
    {
      *checked += 1;
      let at = format!( "{name}:{line}: `{}`", code.trim() );
      if !BINARIES.contains( &invocation.binary )
      {
        problems.push( format!( "{at}: no build installs `{}`", invocation.binary ) );
      }
      let deliberate = DELIBERATE.iter()
        .any( | &( doc, command ) | doc == name && command == invocation.command );
      match declared.params.get( invocation.command )
      {
        Some( params ) => problems.extend( invocation.params.iter()
          .filter( | param | !params.contains( **param ) )
          .map( | param | format!( "{at}: `{}` takes no `{param}::`", invocation.command ) ) ),
        None if deliberate || declared.other.contains( invocation.command ) => {}
        None => problems.push( format!( "{at}: no command `{}`", invocation.command ) ),
      }
    }
  }
  problems
}

// test_kind: bug_reproducer(BUG-663)
//
// ## Root Cause
// The user stories and two other docs were written calling `cls`, a name no
// build has installed, and no example was ever run or checked against the
// commands it calls, so two also give a command a parameter it rejects.
//
// ## Why Not Caught
// The doc tests check commands' names and help texts, never the examples the
// docs show: to every test, a shell example was prose.
//
// ## Fix Applied
// The examples call `clg`; user story 003 shows metadata through
// `.session.show`, whose parameter `show_metadata::` is; EC-3 of `target::`
// gives `session::`, as its test does. This test checks every invocation the
// docs show against `unilang.commands.yaml`.
//
// ## Prevention
// A doc example that names another binary, an undeclared command or a
// parameter its command doesn't declare fails this test, naming the line.
//
// ## Pitfall
// An example nobody runs drifts with every rename: it reads right, and only a
// user who copies it finds out it isn't.

/// BUG-663: every invocation the docs show names a binary this crate builds, a
/// declared command and that command's own parameters.
#[ test ]
fn bug_663_doc_invocations_name_real_commands_and_parameters()
{
  let declared = Declared::load();

  // The check itself: a doc with a wrong binary, command and parameter fails it, once each.
  let sample = "```bash\ncls .storage.show\nclg .storage.view\nclg .session.export show_metadata::1\n```\n";
  let flagged = doc_problems( "sample.md", sample, &declared, &mut 0 );
  assert_eq!( flagged.len(), 3, "the check must flag each of the sample's three faults; got: {flagged:#?}" );

  let root = PathBuf::from( env!( "CARGO_MANIFEST_DIR" ) );
  let mut checked = 0;
  let mut problems = Vec::new();
  for doc in &common::doc_files()
  {
    let text = std::fs::read_to_string( doc )
      .unwrap_or_else( | e | panic!( "Failed to read {}: {e}", doc.display() ) );
    let name = doc.strip_prefix( &root ).unwrap_or( doc ).display().to_string();
    problems.extend( doc_problems( &name, &text, &declared, &mut checked ) );
  }
  assert!( checked > 100, "the docs show hundreds of invocations; the scan found {checked}" );
  assert!(
    problems.is_empty(),
    "{} doc invocations don't run as written:\n{}", problems.len(), problems.join( "\n" )
  );
}
