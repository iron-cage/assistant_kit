//! Storage that can't be read: a command that fails on it exits 2, and a scan
//! passes over what it can't read with a warning.
//!
//! ## Coverage
//!
//! - BUG-665: with the projects directory, then one project's directory, then
//!   one session unreadable, each command that fails on it exits 2 with its
//!   message; a failure only warned about, or passed over while another project
//!   answers, leaves a later miss its exit 1.
//! - BUG-666: with the newest session, then one project, unreadable among
//!   readable ones, each scan gives the rest of its result, names what it
//!   skipped in one warning, and exits as it did; `.usage.price` prices the
//!   readable one of two copies of a session, warning of the other once however
//!   often it's asked for, and exits 2 when neither can be read.
//!
//! `chmod 000` makes the read fail. Root reads through it, so the guard that
//! applies it checks the read is refused, and the tests fail loudly when not.
//!
//! ## Test Case Index
//!
//! | ID | Test Name | Category |
//! |----|-----------|----------|
//! | BUG-665 | `bug_665_storage_read_error_exits_2` | Exit code |
//! | BUG-666 | `bug_666_scan_warns_of_what_it_skips` | Scan |
// BUG-662 — BUG-665's root cause: `exit_2_error` came with its fix, for misses
// BUG-665 — a storage read error exits 2, given by `storage_error` from its cause
// BUG-666 — a scan warns of a project or session it skips
#![ cfg( unix ) ]

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{ Path, PathBuf };
use tempfile::TempDir;

/// A user turn saying `hi`, as Claude Code records one; `{id}` and `{cwd}` are
/// filled in per session.
const USER_TURN : &str = concat!
(
  r#"{"type":"user","uuid":"u-{id}","parentUuid":null,"timestamp":"2027-01-01T00:00:00Z","#,
  r#""cwd":"{cwd}","sessionId":"{id}","version":"2.0.0","gitBranch":"master","userType":"external","#,
  r#""isSidechain":false,"message":{"role":"user","content":"hi"}}"#,
);

/// The assistant turn answering [`USER_TURN`] with `ok`.
const ASSISTANT_TURN : &str = concat!
(
  r#"{"type":"assistant","uuid":"a-{id}","parentUuid":"u-{id}","timestamp":"2027-01-01T00:00:01Z","#,
  r#""cwd":"{cwd}","sessionId":"{id}","version":"2.0.0","gitBranch":"master","userType":"external","#,
  r#""isSidechain":false,"requestId":"r-{id}","message":{"role":"assistant","model":"m","id":"m-{id}","#,
  r#""content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","stop_sequence":null,"#,
  r#""usage":{"input_tokens":3,"output_tokens":2,"#,
  r#""cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}"#,
);

/// A Claude home, the current directory `work` and a second project `other`,
/// under one temporary directory. Project `work` holds `s1` and `s2`, modified
/// a day later; project `other` holds `q1`. Each session is one [`USER_TURN`]
/// and its [`ASSISTANT_TURN`], recorded in its project's directory.
struct Fixture
{
  base : TempDir,
}

impl Fixture
{
  /// Write the three sessions, `s2` modified a day after `s1`.
  ///
  /// # Panics
  ///
  /// Panics if a directory or session can't be written.
  fn new() -> Self
  {
    let fixture = Self { base : TempDir::new().expect( "create fixture dir" ) };
    let root = fixture.home().join( ".claude" );
    for ( dir, id ) in [ ( fixture.work(), "s1" ), ( fixture.work(), "s2" ), ( fixture.other(), "q1" ) ]
    {
      std::fs::create_dir_all( &dir ).expect( "create project dir" );
      let cwd = dir.display().to_string();
      let lines : Vec< String > = [ USER_TURN, ASSISTANT_TURN ].iter()
        .map( | turn | turn.replace( "{id}", id ).replace( "{cwd}", &cwd ) )
        .collect();
      common::write_raw_session( &root, &dir, id, &lines );
    }
    let older = std::time::UNIX_EPOCH + core::time::Duration::from_secs( 1_798_761_600 );
    set_modified( &fixture.session( "s1" ), older );
    set_modified( &fixture.session( "s2" ), older + core::time::Duration::from_secs( 86_400 ) );
    fixture
  }

  fn home( &self ) -> PathBuf
  {
    self.base.path().join( "home" )
  }

  fn work( &self ) -> PathBuf
  {
    self.base.path().join( "work" )
  }

  fn other( &self ) -> PathBuf
  {
    self.base.path().join( "other" )
  }

  /// The storage directory holding `dir`'s project.
  fn project( &self, dir : &Path ) -> PathBuf
  {
    let encoded = claude_storage_core::encode_path( dir ).expect( "encode project path" );
    self.home().join( ".claude" ).join( "projects" ).join( encoded )
  }

  /// The file of project `work`'s session `id`.
  fn session( &self, id : &str ) -> PathBuf
  {
    self.project( &self.work() ).join( format!( "{id}.jsonl" ) )
  }

  /// `clg args`, run in `work` against this storage.
  fn run( &self, args : &[ &str ] ) -> std::process::Output
  {
    common::clg_in( &self.home(), &self.work(), args )
  }
}

/// # Panics
///
/// Panics if `path`'s modification time can't be set.
fn set_modified( path : &Path, time : std::time::SystemTime )
{
  std::fs::OpenOptions::new().write( true ).open( path )
    .expect( "open fixture session" )
    .set_times( std::fs::FileTimes::new().set_modified( time ) )
    .expect( "set fixture session mtime" );
}

/// `path` made unreadable, as by `chmod 000`, until the guard drops and gives
/// it its mode back, so `TempDir` can remove it even after a failed assertion.
struct Unreadable
{
  path : PathBuf,
  mode : u32,
}

impl Unreadable
{
  /// Take every permission from `path`, remembering its mode.
  ///
  /// # Panics
  ///
  /// Panics if the mode can't be changed, or if reading `path` still succeeds:
  /// then nothing here is unreadable, and the test would prove nothing.
  fn new( path : &Path ) -> Self
  {
    let mode = std::fs::metadata( path ).expect( "stat fixture" ).permissions().mode() & 0o7777;
    std::fs::set_permissions( path, std::fs::Permissions::from_mode( 0o000 ) ).expect( "chmod 000" );
    let guard = Self { path : path.to_path_buf(), mode };
    let refused = if path.is_dir()
    {
      std::fs::read_dir( path ).is_err()
    }
    else
    {
      std::fs::File::open( path ).is_err()
    };
    assert!( refused, "chmod 000 must refuse reading {}: run the tests unprivileged", path.display() );
    guard
  }
}

impl Drop for Unreadable
{
  fn drop( &mut self )
  {
    let restored = std::fs::set_permissions( &self.path, std::fs::Permissions::from_mode( self.mode ) );
    // Panicking again while a failed assertion unwinds would abort the binary
    if !std::thread::panicking()
    {
      restored.expect( "restore fixture mode" );
    }
  }
}

/// Run each `( args, start )` of `cases` and assert it exits `code` with an
/// error line starting `start`; `setup` names what was made unreadable.
fn assert_each_fails( fixture : &Fixture, setup : &str, code : i32, cases : &[ ( Vec< &str >, &str ) ] )
{
  for ( args, start ) in cases
  {
    let out = fixture.run( args );
    let err = common::stderr( &out );
    let command = args.join( " " );
    assert_eq!
    (
      out.status.code(),
      Some( code ),
      "{setup}, `{command}`: expected exit {code}; stderr: {err}",
    );
    assert!
    (
      err.lines().any( | line | line.starts_with( start ) ),
      "{setup}, `{command}`: expected an error line starting {start:?}; stderr: {err}",
    );
  }
}

/// Assert `out` exited `code` with exactly one stderr line naming `skipped`,
/// that line starting `warning` when one is given; `what` names the run.
fn assert_warned_once(
  out     : &std::process::Output,
  code    : i32,
  skipped : &Path,
  warning : Option< &str >,
  what    : &str,
)
{
  let err = common::stderr( out );
  assert_eq!( out.status.code(), Some( code ), "{what}: expected exit {code}; stderr: {err}" );
  let named = skipped.display().to_string();
  let lines : Vec< &str > = err.lines().filter( | line | line.contains( &named ) ).collect();
  assert_eq!( lines.len(), 1, "{what}: expected one stderr line naming {named}; stderr: {err}" );
  if let Some( warning ) = warning
  {
    assert!
    (
      lines[ 0 ].starts_with( warning ),
      "{what}: expected the warning to start {warning:?}; stderr: {err}",
    );
  }
}

/// The lines of `stdout` whose first column is `id`: a table's rows for it.
fn rows_of< 'o >( stdout : &'o str, id : &str ) -> Vec< &'o str >
{
  stdout.lines().filter( | line | line.split_whitespace().next() == Some( id ) ).collect()
}

// test_kind: bug_reproducer(BUG-665)
//
// ## Root Cause
// Every site that turns a failed storage read into the command's error built it
// with `ErrorData::new`, which exits 1. `exit_2_error`, which gives the 2 that
// eight commands' Exit lines promise for a storage read error, came with BUG-662
// for misses, and none of the read-error sites took it.
//
// ## Why Not Caught
// No test made storage unreadable: INT-7, "Exit code 2 on unreadable storage
// path", gives a root that doesn't exist, which is a miss.
//
// ## Fix Applied
// `storage_error( message, cause )` gives exit 2 when the cause is a read error
// (`Error::Io`), and 1 otherwise, and the 30 read-error sites build their error
// with it. The two sites that built an error before knowing they would return
// it keep its cause instead, and build the error only where it's returned.
//
// ## Prevention
// This test makes the projects directory, a project's directory, then a session
// unreadable, and asserts exit 2 and the message for each command that fails on
// it, and exit 1 for a miss after a read error that was only warned about.
//
// ## Pitfall
// `exit_2_error` records its code when the error is built: built for an error
// only warned about, or kept for later, it gives its 2 to whatever fails next.

/// BUG-665: a command that fails on storage it can't read exits 2, whichever
/// part of the storage can't be read.
#[ test ]
fn bug_665_storage_read_error_exits_2()
{
  let fixture = Fixture::new();
  let work = format!( "project::{}", fixture.work().display() );
  let work = work.as_str();
  let output = format!( "output::{}", fixture.base.path().join( "out.md" ).display() );
  let output = output.as_str();

  let projects = Unreadable::new( &fixture.home().join( ".claude" ).join( "projects" ) );
  assert_each_fails
  (
    &fixture,
    "projects directory unreadable",
    2,
    &[
      ( vec![ ".storage.show" ], "Failed to get statistics: " ),
      ( vec![ ".storage.show", "show_tokens::1" ], "Failed to get statistics: " ),
      ( vec![ ".storage.count" ], "Failed to count projects: " ),
      ( vec![ ".storage.count", "target::sessions" ], "Failed to list projects: " ),
      ( vec![ ".project.list" ], "Failed to list projects: " ),
      ( vec![ ".session.show", "session_id::s1" ], "Failed to list projects: " ),
      ( vec![ ".session.search", "query::hi" ], "Failed to list projects: " ),
      ( vec![ ".session.export", "session_id::s1", output ], "Failed to list projects: " ),
      ( vec![ ".usage.list" ], "Failed to list projects: " ),
      ( vec![ ".usage.aggregate" ], "Failed to list projects: " ),
      ( vec![ ".usage.price", "session_ids::q1" ], "Failed to list projects: " ),
    ],
  );
  drop( projects );

  let project = Unreadable::new( &fixture.project( &fixture.work() ) );
  assert_each_fails
  (
    &fixture,
    "project directory unreadable",
    2,
    &[
      ( vec![ ".storage.show" ], "Failed to get statistics: " ),
      ( vec![ ".storage.count" ], "Failed to list sessions: " ),
      ( vec![ ".storage.count", "target::sessions", work ], "Failed to count sessions: " ),
      ( vec![ ".storage.count", "target::entries", work ], "Failed to list sessions: " ),
      ( vec![ ".storage.count", "target::conversations", work ], "Failed to load sessions: " ),
      ( vec![ ".project.show" ], "Failed to get project stats: " ),
      ( vec![ ".project.show", work ], "Failed to get project stats: " ),
      ( vec![ ".project.list", "ids::1", work ], "Failed to load sessions: " ),
      ( vec![ ".session.show", "session_id::s1" ], "Failed to list sessions: " ),
      ( vec![ ".session.show", "session_id::s1", work ], "Failed to list sessions: " ),
      ( vec![ ".session.search", "query::hi", work ], "Failed to list sessions: " ),
      ( vec![ ".session.search", "query::hi", "session::s1", work ], "Failed to list sessions: " ),
      ( vec![ ".session.export", "session_id::s1", output ], "Failed to list sessions: " ),
      ( vec![ ".session.export", "session_id::s1", work, output ], "Failed to list sessions: " ),
      ( vec![ ".session.tail" ], "Failed to list sessions: " ),
    ],
  );
  // A listing failure only warned about must not give its 2 to the miss that
  // follows.
  assert_each_fails
  (
    &fixture,
    "project directory unreadable",
    1,
    &[
      ( vec![ ".session.search", "query::hi", "session::s1" ], "Session not found: s1" ),
    ],
  );
  drop( project );

  // Nor may one passed over while another project holds the session. The lookup
  // passes a project over only when `read_dir` lists it first, so the project
  // listed first is the one made unreadable, and the session asked for is the
  // other project's.
  let first = std::fs::read_dir( fixture.home().join( ".claude" ).join( "projects" ) )
    .expect( "list the projects directory" )
    .map( | entry | entry.expect( "read a projects directory entry" ).path() )
    .next()
    .expect( "the fixture's two projects" );
  let held = if first == fixture.project( &fixture.work() ) { "session_id::q1" } else { "session_id::s1" };
  let passed_over = Unreadable::new( &first );
  assert_each_fails
  (
    &fixture,
    "the project listed first unreadable",
    1,
    &[
      ( vec![ ".session.show", held, "scope::global", "index::9" ], "index out of range: 9" ),
    ],
  );
  drop( passed_over );

  let session = Unreadable::new( &fixture.session( "s2" ) );
  assert_each_fails
  (
    &fixture,
    "session unreadable",
    2,
    &[
      ( vec![ ".storage.count", "target::entries", work, "session::s2" ], "Failed to count entries: " ),
      ( vec![ ".session.show", "session_id::s2" ], "Failed to get session stats: " ),
      ( vec![ ".session.show", "session_id::s2", work ], "Failed to get session stats: " ),
      ( vec![ ".session.search", "query::hi", "session::s2", work ], "Search failed: " ),
      ( vec![ ".session.export", "session_id::s2", output ], "Export failed: " ),
      ( vec![ ".session.tail", "session_id::s2" ], "Failed to load entries: " ),
      ( vec![ ".usage.price", "session_ids::s2" ], "Failed to read session s2: " ),
    ],
  );
  drop( session );
}

// test_kind: bug_reproducer(BUG-666)
//
// ## Root Cause
// Eight scans passed over a project or session they couldn't read with
// `let Ok( x ) = read() else { continue }`, printing nothing, and three ended on
// it with `?`: `.session.search` over every project, and `.project.show`, whose
// session scans failed on the session `project_stats()` had warned it skipped.
// `.usage.price`, choosing among copies of one session, scored a copy it
// couldn't count at 0 entries, so a poorer copy was priced without a word;
// the warning round 2 gave it came before a repeated request was dropped, so
// a session asked for twice was warned of twice.
//
// ## Why Not Caught
// No test made one project or session unreadable among readable ones. issue-017's
// test covers `.storage.count` alone, a scan that already warned. The two-copy
// case first asked for each session once.
//
// ## Fix Applied
// The scans match the read error, warn through `warn_skipped_project` or
// `warn_skipped_session`, and go on. `.session.search` skips a project it can't
// list the same way, and `.project.show` skips the session `project_stats()`
// warned of, adding no second warning. `.usage.price` drops a repeated request
// before weighing copies, warns of a copy it can't count, and prices the
// richest copy it can.
//
// ## Prevention
// This test makes the newest session, then one project, unreadable, and asserts
// for each scan the rest of its result, one warning naming what it skipped, and
// its exit code; then the richer of two copies of a session, asked for once,
// twice, and by ID and prefix, then both.
//
// ## Pitfall
// `let Ok( x ) = read() else { continue }` reads like graceful handling, but the
// result comes out short with nothing to say so.

/// BUG-666: a scan that can't read a project or session passes over it with a
/// warning naming it, and gives the rest of its result.
#[ test ]
fn bug_666_scan_warns_of_what_it_skips()
{
  let fixture = Fixture::new();

  let s2 = fixture.session( "s2" );
  let session = Unreadable::new( &s2 );
  let skipping = format!( "Warning: skipping session {}: ", s2.display() );
  let skipping = Some( skipping.as_str() );

  let out = fixture.run( &[ ".session.tail" ] );
  assert_warned_once( &out, 0, &s2, skipping, ".session.tail" );
  let stdout = common::stdout( &out );
  let header = stdout.lines().next().unwrap_or_default();
  assert!( header.contains( " · s1 · " ), ".session.tail: s1, the newest it can read; stdout: {stdout}" );

  let usage_scans : [ &[ &str ]; 2 ] = [ &[ ".usage.list" ], &[ ".usage.aggregate" ] ];
  for args in usage_scans
  {
    let out = fixture.run( args );
    assert_warned_once( &out, 0, &s2, skipping, args[ 0 ] );
    let stdout = common::stdout( &out );
    assert_eq!( rows_of( &stdout, "s1" ).len(), 1, "{}: s1's row; stdout: {stdout}", args[ 0 ] );
    assert!( rows_of( &stdout, "s2" ).is_empty(), "{}: no row for s2; stdout: {stdout}", args[ 0 ] );
  }

  // `project_stats()` warns of the session; the session scans after it add nothing
  let out = fixture.run( &[ ".project.show" ] );
  assert_warned_once( &out, 0, &s2, None, ".project.show" );
  let stdout = common::stdout( &out );
  assert!( stdout.contains( "Sessions: 2 · Main: 2" ), ".project.show: the summary; stdout: {stdout}" );
  let first = "First Entry: 2027-01-01T00:00:00Z";
  assert!( stdout.contains( first ), ".project.show: s1's first entry; stdout: {stdout}" );

  let out = fixture.run( &[ ".project.show", "detail::sessions" ] );
  assert_warned_once( &out, 0, &s2, None, ".project.show detail::sessions" );
  let stdout = common::stdout( &out );
  assert!( stdout.contains( "  - s1 · 2 entries" ), ".project.show detail::sessions: s1; stdout: {stdout}" );
  assert!( !stdout.contains( "  - s2 " ), ".project.show detail::sessions: s2 not listed; stdout: {stdout}" );
  drop( session );

  let work = fixture.project( &fixture.work() );
  let project = Unreadable::new( &work );
  let skipping = format!( "Warning: skipping project {}: ", work.display() );
  let skipping = Some( skipping.as_str() );

  let out = fixture.run( &[ ".session.search", "query::hi" ] );
  assert_warned_once( &out, 0, &work, skipping, ".session.search" );
  let stdout = common::stdout( &out );
  assert!
  (
    stdout.starts_with( "Found 1 match:" ) && stdout.contains( "[q1]" ),
    ".session.search: q1's match; stdout: {stdout}",
  );

  let out = fixture.run( &[ ".project.list", "scope::global" ] );
  assert_warned_once( &out, 0, &work, skipping, ".project.list scope::global" );
  let stdout = common::stdout( &out );
  assert!( stdout.starts_with( "1 project " ), ".project.list: one project listed; stdout: {stdout}" );
  let other = fixture.other().display().to_string();
  assert!( stdout.contains( &other ), ".project.list: other listed; stdout: {stdout}" );

  let global_scans : [ &[ &str ]; 3 ] =
  [
    &[ ".usage.list", "scope::global" ],
    &[ ".usage.aggregate", "scope::global" ],
    &[ ".usage.price", "session_ids::q1" ],
  ];
  for args in global_scans
  {
    let out = fixture.run( args );
    let command = args.join( " " );
    assert_warned_once( &out, 0, &work, skipping, &command );
    let stdout = common::stdout( &out );
    assert_eq!( rows_of( &stdout, "q1" ).len(), 1, "{command}: q1's row; stdout: {stdout}" );
  }

  // The session was never read, and the warning says why it isn't found
  let out = fixture.run( &[ ".usage.price", "session_ids::s1" ] );
  assert_warned_once( &out, 1, &work, skipping, ".usage.price session_ids::s1" );
  let err = common::stderr( &out );
  assert!( err.contains( "Session not found: s1" ), ".usage.price session_ids::s1: the miss; stderr: {err}" );
  drop( project );

  assert_copies_priced( &fixture );
}

/// One session in two projects: with its richer copy unreadable, `.usage.price`
/// prices the poorer copy and warns of the richer once, however often the
/// session is asked for; with neither readable, the read fails, exit 2.
fn assert_copies_priced( fixture : &Fixture )
{
  // One session in two projects, its richer copy unreadable: the poorer copy
  // is priced, and a warning names the copy left out
  let root = fixture.home().join( ".claude" );
  let copies : [ ( PathBuf, usize ); 2 ] = [ ( fixture.work(), 2 ), ( fixture.other(), 3 ) ];
  for ( dir, entries ) in &copies
  {
    let cwd = dir.display().to_string();
    let lines : Vec< String > = [ USER_TURN, ASSISTANT_TURN, USER_TURN ][ ..*entries ].iter()
      .map( | turn | turn.replace( "{id}", "dup" ).replace( "{cwd}", &cwd ) )
      .collect();
    common::write_raw_session( &root, dir, "dup", &lines );
  }
  let richer = fixture.project( &fixture.other() ).join( "dup.jsonl" );
  let richer_copy = Unreadable::new( &richer );
  let skipping = format!( "Warning: skipping session {}: ", richer.display() );
  let out = fixture.run( &[ ".usage.price", "session_ids::dup" ] );
  assert_warned_once( &out, 0, &richer, Some( skipping.as_str() ), ".usage.price, richer copy unreadable" );
  let stdout = common::stdout( &out );
  assert_eq!( rows_of( &stdout, "dup" ).len(), 1, ".usage.price: the poorer copy's row; stdout: {stdout}" );

  // Asked for twice, by its ID or a prefix of it, the session is priced once,
  // and the copy left out is warned of once
  for ids in [ "session_ids::dup,dup", "session_ids::dup,du" ]
  {
    let what = format!( ".usage.price {ids}, richer copy unreadable" );
    let out = fixture.run( &[ ".usage.price", ids ] );
    assert_warned_once( &out, 0, &richer, Some( skipping.as_str() ), &what );
    let stdout = common::stdout( &out );
    assert_eq!( rows_of( &stdout, "dup" ).len(), 1, "{what}: one row; stdout: {stdout}" );
  }

  // With neither copy readable there's none to prefer: the read fails, exit 2
  let poorer_copy = Unreadable::new( &fixture.session( "dup" ) );
  let out = fixture.run( &[ ".usage.price", "session_ids::dup" ] );
  let err = common::stderr( &out );
  assert_eq!( out.status.code(), Some( 2 ), ".usage.price, no copy readable: exit 2; stderr: {err}" );
  assert!( err.contains( "Failed to read session dup: " ), ".usage.price: the read error; stderr: {err}" );
  assert!( !err.contains( "Warning: skipping session" ), ".usage.price: no copy skipped; stderr: {err}" );
  drop( poorer_copy );
  drop( richer_copy );
}
