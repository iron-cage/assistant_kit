//! Session-table tests, against real PTY-attached children.
//!
//! Each hosted session owns a real `cat` on a real pty. A stub would let the
//! table's key discipline look correct while hiding the two things that actually
//! bite: a live pid comes from a live process, and a session's teardown has to
//! unblock a pump thread holding a master descriptor before it can reap.
//!
//! ## Specification References
//!
//! - `docs/feature/001_session_table.md` — the table's contract
//! - `docs/feature/002_session_output.md` — output buffering and teardown order
//! - `docs/invariant/002_conversation_id_key.md` — why the key is not a pid
//!
//! ## Coverage
//!
//! | TC | Scenario | Expected |
//! |----|----------|----------|
//! | tab01 | A fresh table | Empty, length zero |
//! | tab02 | Insert then look up | The session is found |
//! | tab03 | Look up an unknown id | `Err( UnknownSession )` naming the id |
//! | tab04 | Insert twice under one id | Replaced, not duplicated; the old one is handed back |
//! | tab05 | Remove | Returns the session; a second remove fails |
//! | tab06 | `session_ids` | Ordered by conversation id |
//! | tab08 | Two sessions re-hosted under one id | The id, not the pid, is the handle |
//! | tab09 | Mutating through `get_mut` | The change is visible through `get` |
//! | tab10 | Write to a session, then read it | The output comes back through the cursor |
//! | tab11 | Shut down a child blocked on stdin | Returns promptly; the child is reaped |
//! | tab12 | Read after shutdown | Reports `ended` |
//! | tab13 | Repeated reads without writing | Second read is empty, cursor unchanged |
//! | tab14 | `exited` on a live child | `Ok( None )` |
//! | tab15 | `exited` on a child that ran to completion | `Ok( Some )`, without waiting for it |
//! | tab16 | `take_exited` with nothing dead | Empty, live sessions untouched |
//! | tab17 | `take_exited` with one dead among two live | Only the dead one comes back, ordered |
//! | tab18 | `remove_if`, true predicate, N real racing threads | Exactly one winner, the rest see `None` |
//! | tab19 | `remove_if`, false predicate, N real racing threads | Zero winners; the session survives |
//! | tab20 | `adopt` with the reader already taken | `Err( ReaderTaken )`; the child is killed and reaped, not leaked (`bug_reproducer(BUG-629)`) |
//!
//! Wire-shape coverage — whether a `SessionSummary` built from this table's
//! accessors actually matches the hosted session (`session_id`, pid, cwd) — lives
//! in `claude_daemon_core`'s `serve_test.rs` (`srv03`), against the real
//! `Request::ListSessions` response: that DTO is Claude-specific and does not
//! exist at this layer. This suite covers only what the table itself owns.

use core::time::Duration;
use std::path::Path;
use std::sync::{ Arc, Barrier, Mutex };
use std::time::Instant;

use child_supervisor::{ Error, HostedSession, SessionTable };
use claude_pty_core::{ PtySession, SessionConfig };

/// Longest a test waits for a child's output, or for a shutdown to return.
const TEST_TIMEOUT : Duration = Duration::from_secs( 10 );

/// Host a long-lived child under `session_id`.
///
/// `cat` blocks reading stdin, which is what an idle interactive session does —
/// so the child stays alive for the whole test rather than racing it.
fn hosted( session_id : &str, cwd : &Path ) -> HostedSession
{
  let config = SessionConfig::new( "cat" ).cwd( cwd );
  let pty = PtySession::spawn( &config ).expect( "spawn failed" );
  HostedSession::adopt( session_id, cwd, pty ).expect( "adopt failed" )
}

/// Host a child that exits on its own almost immediately, rather than blocking
/// on stdin the way [`hosted`]'s `cat` does — the shape of a session whose
/// process died with nobody watching.
fn hosted_short_lived( session_id : &str, cwd : &Path ) -> HostedSession
{
  let config = SessionConfig::new( "true" ).cwd( cwd );
  let pty = PtySession::spawn( &config ).expect( "spawn failed" );
  HostedSession::adopt( session_id, cwd, pty ).expect( "adopt failed" )
}

/// Poll `session` until [`HostedSession::exited`] reports it has.
fn wait_for_exit( session : &mut HostedSession )
{
  let deadline = Instant::now() + TEST_TIMEOUT;
  loop
  {
    if session.exited().expect( "exited() failed" ).is_some()
    {
      return;
    }
    assert!( Instant::now() < deadline, "child never exited" );
    std::thread::sleep( Duration::from_millis( 5 ) );
  }
}

/// Insert, shutting down whatever session the insert displaced.
///
/// `SessionTable::insert` hands the replaced session back rather than dropping
/// it, precisely so this cannot be skipped: a dropped session leaves a live child
/// and a pump thread with no owner.
fn insert( table : &mut SessionTable, session : HostedSession )
{
  if let Some( mut replaced ) = table.insert( session )
  {
    replaced.shutdown().expect( "shutdown of the replaced session failed" );
  }
}

/// Shut every session in `table` down, so no child outlives the test.
fn drain( table : &mut SessionTable )
{
  for id in table.session_ids()
  {
    let mut session = table.remove( &id ).expect( "session vanished from table" );
    session.shutdown().expect( "shutdown failed" );
  }
}

/// Poll `session` for output until `needle` appears or [`TEST_TIMEOUT`] elapses.
///
/// Returns the accumulated text. Polling rather than blocking is the client-side
/// shape the cursor protocol is built for.
fn read_until( session : &mut HostedSession, needle : &str ) -> String
{
  let deadline = Instant::now() + TEST_TIMEOUT;
  let mut cursor = 0_u64;
  let mut acc = String::new();

  loop
  {
    let slice = session.read_from( cursor );
    cursor = slice.cursor;
    acc.push_str( &slice.text );
    if acc.contains( needle )
    {
      return acc;
    }
    assert!( !slice.ended, "session output ended without producing {needle:?}; got {acc:?}" );
    assert!(
      Instant::now() < deadline,
      "timed out waiting for {needle:?}; got {acc:?}",
    );
    std::thread::sleep( Duration::from_millis( 5 ) );
  }
}

/// tab01: a new table hosts nothing.
#[ test ]
fn tab01_new_table_is_empty()
{
  let table = SessionTable::new();

  assert!( table.is_empty(), "a new table is not empty" );
  assert_eq!( table.len(), 0 );
}

/// tab02: an inserted session is reachable by its conversation id.
#[ test ]
fn tab02_insert_then_lookup()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-1", dir.path() ) );

  assert_eq!( table.len(), 1 );
  assert!( !table.is_empty() );
  assert_eq!(
    table.get( "conv-1" ).expect( "inserted session not found" ).session_id(),
    "conv-1",
  );

  drain( &mut table );
}

/// tab03: an unknown id is an error that names the id.
///
/// The id is the client's handle; an error that omits it leaves the client
/// unable to tell which of its sessions the daemon lost.
#[ test ]
fn tab03_unknown_id_is_an_error()
{
  let mut table = SessionTable::new();

  match table.get_mut( "conv-missing" )
  {
    Err( Error::UnknownSession( id ) ) => assert_eq!( id, "conv-missing" ),
    Err( other ) => panic!( "expected UnknownSession, got {other:?}" ),
    Ok( found ) => panic!( "an empty table returned session {}", found.session_id() ),
  }
}

/// tab04: inserting under an existing id replaces, and hands the old one back.
///
/// This is the re-host path: Claude Code restarts a session with
/// `--fork-session`, the daemon hosts the replacement, and the table must end up
/// with one entry — not two, one of which points at a dead process. The displaced
/// session is returned rather than dropped because its child is still running.
#[ test ]
fn tab04_insert_under_existing_id_replaces()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();

  insert( &mut table, hosted( "conv-1", dir.path() ) );
  let first_pid = table.get( "conv-1" ).expect( "not found" ).pid();

  let mut displaced = table
    .insert( hosted( "conv-1", dir.path() ) )
    .expect( "inserting over an existing id returned nothing" );
  let second_pid = table.get( "conv-1" ).expect( "not found" ).pid();

  assert_eq!( table.len(), 1, "replacement left a duplicate entry" );
  assert_eq!( displaced.pid(), first_pid, "the wrong session was displaced" );
  assert_ne!( first_pid, second_pid, "the replacement is the same process — test premise broken" );

  displaced.shutdown().expect( "shutdown of the displaced session failed" );
  drain( &mut table );
}

/// tab05: removal hands the session back once.
#[ test ]
fn tab05_remove_yields_the_session_once()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-1", dir.path() ) );

  let mut removed = table.remove( "conv-1" ).expect( "remove failed" );
  assert_eq!( removed.session_id(), "conv-1" );
  assert!( table.is_empty(), "table still holds the removed session" );

  match table.remove( "conv-1" )
  {
    Err( Error::UnknownSession( id ) ) => assert_eq!( id, "conv-1" ),
    other => panic!( "expected UnknownSession on a second remove, got {other:?}" ),
  }

  removed.shutdown().expect( "shutdown failed" );
}

/// tab06: `session_ids` is ordered by conversation id.
///
/// The backing map has no order, so without the sort a `list_sessions` response
/// built from it would reshuffle between calls with nothing having changed.
#[ test ]
fn tab06_session_ids_are_ordered()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  for id in [ "conv-c", "conv-a", "conv-b" ]
  {
    insert( &mut table, hosted( id, dir.path() ) );
  }

  assert_eq!(
    table.session_ids(),
    vec![ "conv-a".to_string(), "conv-b".to_string(), "conv-c".to_string() ],
    "session_ids is not sorted",
  );

  drain( &mut table );
}

/// tab08: the conversation id is the stable handle across a re-host.
///
/// The pid changes; the key does not. A PID-keyed table would have detached here
/// — silently, since nothing errors, the client simply stops being able to reach
/// a session that is running fine.
#[ test ]
fn tab08_conversation_id_survives_a_pid_change()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-stable", dir.path() ) );

  let before = table.get( "conv-stable" ).expect( "not found" ).pid();

  // Re-host: the old process goes, a new one takes over the same conversation.
  let mut old = table.remove( "conv-stable" ).expect( "remove failed" );
  old.shutdown().expect( "shutdown failed" );
  insert( &mut table, hosted( "conv-stable", dir.path() ) );

  let after = table.get( "conv-stable" ).expect( "the id did not survive the re-host" ).pid();

  assert_ne!( before, after, "the re-hosted session reused the pid — test premise broken" );
  assert_eq!( table.len(), 1, "re-hosting changed the table's size" );

  drain( &mut table );
}

/// tab09: `get_mut` is a real mutable borrow, not a copy.
#[ test ]
fn tab09_mutation_through_get_mut_is_visible()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-1", dir.path() ) );

  table.get_mut( "conv-1" ).expect( "not found" ).set_busy( true );

  assert!( table.get( "conv-1" ).expect( "not found" ).busy(), "the busy flag did not stick" );

  drain( &mut table );
}

/// tab10: what goes into a session comes back out through the cursor.
///
/// The round trip a client actually performs: write, then poll `read_from` with
/// the cursor the previous read returned. `cat` echoes stdin and the terminal's
/// own line discipline echoes it too, so the payload appears more than once —
/// asserting containment rather than equality is the terminal behaving like one.
#[ test ]
fn tab10_output_round_trips_through_the_cursor()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut session = hosted( "conv-1", dir.path() );

  session.write( b"round trip\r" ).expect( "write failed" );
  let seen = read_until( &mut session, "round trip" );

  assert!( seen.contains( "round trip" ), "payload never came back: {seen:?}" );

  session.shutdown().expect( "shutdown failed" );
}

/// tab11: shutting down a child blocked on stdin returns, and reaps it.
///
/// The pump thread holds a clone of the pty master, which `PtySession::shutdown`
/// cannot reach — so a teardown that closed the pty before stopping the pump
/// would wait forever for a child whose terminal is still open. The bound is the
/// assertion: a regression here hangs rather than fails.
#[ test ]
fn tab11_shutdown_ends_a_child_blocked_on_stdin()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut session = hosted( "conv-1", dir.path() );
  let pid = session.pid();

  let started = Instant::now();
  let status = session.shutdown().expect( "shutdown failed" );

  assert!(
    started.elapsed() < TEST_TIMEOUT,
    "shutdown of pid {pid} took {:?} — the pump was not released first",
    started.elapsed(),
  );
  assert!(
    status.success() || status.code().is_none(),
    "unexpected exit status: {status:?}",
  );
}

/// tab12: a read after shutdown reports the stream as ended.
///
/// Without this a client polling for output has no terminating condition and
/// spins forever on a session that has already gone.
#[ test ]
fn tab12_read_after_shutdown_reports_ended()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut session = hosted( "conv-1", dir.path() );
  session.shutdown().expect( "shutdown failed" );

  let slice = session.read_from( 0 );

  assert!( slice.ended, "the stream did not report itself ended after shutdown" );
  assert_eq!( slice.missed, 0, "nothing should have been evicted" );
}

/// tab13: reading twice without new output returns nothing the second time.
///
/// The cursor is what makes a read non-destructive *and* non-repeating: replaying
/// already-seen output would make a polling client print everything twice.
#[ test ]
fn tab13_second_read_without_output_is_empty()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut session = hosted( "conv-1", dir.path() );

  session.write( b"once\r" ).expect( "write failed" );
  read_until( &mut session, "once" );

  let first_cursor = session.read_from( 0 ).cursor;
  let settled = session.read_from( first_cursor );
  let again = session.read_from( settled.cursor );

  assert_eq!( again.text, "", "a read with no new output replayed old output" );
  assert_eq!( again.cursor, settled.cursor, "an empty read moved the cursor" );

  let mut session = session;
  session.shutdown().expect( "shutdown failed" );
}

/// tab14: `exited` on a child still running reports `None`.
#[ test ]
fn tab14_exited_on_a_live_child_is_none()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut session = hosted( "conv-1", dir.path() );

  assert!( session.exited().expect( "exited() failed" ).is_none(), "a live cat reported exited" );

  session.shutdown().expect( "shutdown failed" );
}

/// tab15: `exited` on a child that ran to completion reports its status,
/// without anyone having called `shutdown`.
#[ test ]
fn tab15_exited_on_a_finished_child_is_some()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut session = hosted_short_lived( "conv-1", dir.path() );

  wait_for_exit( &mut session );
  let status = session.exited().expect( "exited() failed" ).expect( "expected the child to be gone" );

  assert!( status.success(), "`true` exited non-zero: {status:?}" );
}

/// tab16: `take_exited` on a table with nothing dead removes nothing.
#[ test ]
fn tab16_take_exited_with_nothing_dead_is_empty()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-1", dir.path() ) );

  let dead = table.take_exited();

  assert!( dead.is_empty(), "a live session was reported as exited" );
  assert_eq!( table.len(), 1, "take_exited removed a live session" );

  drain( &mut table );
}

/// tab17: `take_exited` removes only the dead session, leaving the live one.
///
/// This is the defect closed alongside turn refresh: a session whose child died
/// stays listed as hosted, with a live pump thread, until something notices.
#[ test ]
fn tab17_take_exited_removes_only_the_dead_one()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-live", dir.path() ) );
  insert( &mut table, hosted_short_lived( "conv-dead", dir.path() ) );

  wait_for_exit( table.get_mut( "conv-dead" ).expect( "not found" ) );

  let mut dead = table.take_exited();

  assert_eq!( dead.len(), 1, "expected exactly one dead session" );
  assert_eq!( dead[ 0 ].session_id(), "conv-dead" );
  assert_eq!( table.len(), 1, "the live session was also removed" );
  assert_eq!( table.get( "conv-live" ).expect( "the live session was removed" ).session_id(), "conv-live" );

  dead[ 0 ].shutdown().expect( "shutdown of the reaped session failed" );
  drain( &mut table );
}

/// How many threads race `remove_if` in [`tab18_remove_if_true_predicate_exactly_one_winner`]
/// and [`tab19_remove_if_false_predicate_never_removes`].
const RACERS : usize = 8;

/// tab18: under real concurrent racing, exactly one caller removes the session
/// when the predicate holds for all of them.
///
/// The race is forced structurally with a [`Barrier`], never by sleeping: every
/// racer blocks on it and is released in the same instant, so which thread's
/// `remove_if` call actually runs first is left to the scheduler rather than to a
/// timing window this test happened to hit. `SessionTable` itself holds no lock —
/// wrapping it in a `Mutex` here is exactly the shape a caller like
/// `claude_daemon_core::serve` uses, and `remove_if`'s atomicity claim is that
/// whoever holds that lock for the call's duration sees the check and the removal
/// as one step, never interleaved with another racer's.
#[ test ]
fn tab18_remove_if_true_predicate_exactly_one_winner()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-race", dir.path() ) );
  let table = Arc::new( Mutex::new( table ) );
  let barrier = Arc::new( Barrier::new( RACERS ) );

  let results : Vec< Option< HostedSession > > = std::thread::scope( | scope |
  {
    let handles : Vec< _ > = ( 0..RACERS )
      .map( | _ |
      {
        let table = Arc::clone( &table );
        let barrier = Arc::clone( &barrier );
        scope.spawn( move ||
        {
          barrier.wait();
          table.lock().expect( "poisoned" ).remove_if( "conv-race", | _ | true )
        })
      })
      .collect();

    handles.into_iter().map( | h | h.join().expect( "racer thread panicked" ) ).collect()
  });

  let mut winners : Vec< HostedSession > = results.into_iter().flatten().collect();
  assert_eq!( winners.len(), 1, "exactly one of {RACERS} racers should have removed the session" );
  assert!( table.lock().expect( "poisoned" ).is_empty(), "the session should be gone from the table" );

  winners.remove( 0 ).shutdown().expect( "shutdown of the winning session failed" );
}

/// tab19: under the same structural race, a false predicate never removes —
/// every racer sees `None` and the session is still hosted afterward.
#[ test ]
fn tab19_remove_if_false_predicate_never_removes()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let mut table = SessionTable::new();
  insert( &mut table, hosted( "conv-race", dir.path() ) );
  let table = Arc::new( Mutex::new( table ) );
  let barrier = Arc::new( Barrier::new( RACERS ) );

  let results : Vec< Option< HostedSession > > = std::thread::scope( | scope |
  {
    let handles : Vec< _ > = ( 0..RACERS )
      .map( | _ |
      {
        let table = Arc::clone( &table );
        let barrier = Arc::clone( &barrier );
        scope.spawn( move ||
        {
          barrier.wait();
          table.lock().expect( "poisoned" ).remove_if( "conv-race", | _ | false )
        })
      })
      .collect();

    handles.into_iter().map( | h | h.join().expect( "racer thread panicked" ) ).collect()
  });

  assert!( results.iter().all( Option::is_none ), "a false predicate must never remove the session" );

  let mut guard = table.lock().expect( "poisoned" );
  assert_eq!( guard.len(), 1, "the session should still be hosted" );
  drain( &mut guard );
}

/// tab20: `adopt` must not leak the child it refuses to host.
///
/// # Root Cause
/// `adopt`'s `ReaderTaken` early return (`pty.take_reader().ok_or(...)?`) dropped
/// `pty` — including the live `std::process::Child` it owns — without killing or
/// reaping it. `Child::drop` does neither, so the real OS process was leaked as an
/// orphan, or a permanently-unreaped zombie once its last pty descriptor closed
/// elsewhere.
///
/// # Why Not Caught
/// No existing test ever exercised the `ReaderTaken` path at all — every other
/// test's `pty` reaches `adopt` with its reader still present. This precondition
/// has to be forced deliberately, by taking the reader before calling `adopt`.
///
/// # Fix Applied
/// On the `ReaderTaken` path, `adopt` now calls `pty.kill()` (safe even though
/// another reader is held elsewhere — see `Fix(BUG-629)` in `table.rs`) and polls
/// `try_wait()` briefly to reap it before returning the error.
///
/// # Prevention
/// Forces the exact precondition (take the reader first, so `adopt` itself sees
/// `None`), confirms `adopt` still reports `ReaderTaken`, then polls `/proc/<pid>`
/// for the child's disappearance — a reaped process's `/proc` entry is gone; a
/// leaked one (orphan or zombie) is not.
///
/// # Pitfall
/// A `Child` dropped while still alive is a silent leak with no panic, no error,
/// and no test failure unless something explicitly checks `/proc` afterward —
/// the normal test suite would never notice this on its own.
#[ test ]
fn tab20_adopt_reader_taken_kills_and_reaps_instead_of_leaking()
{
  let dir = tempfile::tempdir().expect( "cannot create temp dir" );
  let config = SessionConfig::new( "cat" ).cwd( dir.path() );
  let mut pty = PtySession::spawn( &config ).expect( "spawn failed" );
  let pid = pty.pid();

  // Force the precondition `adopt` must defend against: something else already
  // took the reader.
  let _reader = pty.take_reader().expect( "reader should be present on a fresh session" );

  match HostedSession::adopt( "conv-leak", dir.path(), pty )
  {
    Err( Error::ReaderTaken ) => {},
    Err( other ) => panic!( "expected ReaderTaken, got {other:?}" ),
    Ok( _ ) => panic!( "adopt should have refused a pty whose reader was already taken" ),
  }

  let deadline = Instant::now() + TEST_TIMEOUT;
  let proc_path = format!( "/proc/{pid}" );
  loop
  {
    if !Path::new( &proc_path ).exists()
    {
      return;
    }
    assert!(
      Instant::now() < deadline,
      "BUG-629: child pid {pid} was never reaped after adopt()'s ReaderTaken path",
    );
    std::thread::sleep( Duration::from_millis( 10 ) );
  }
}
