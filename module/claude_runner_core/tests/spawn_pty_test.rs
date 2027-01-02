//! Tests for `ClaudeCommand::spawn_pty()` (feature `pty`) — `claude` on a fresh pty, for a
//! relay to front.
//!
//! Every spawning test runs a real fake-`claude` shell script (see `fake_claude_bin/`) on a
//! real pseudo-terminal and reads what it printed back through the pty master. Nothing is
//! stubbed. Variables the child should inherit are set on this test process itself, which is
//! safe because nextest isolates each test into its own process.
//!
//! ## Coverage
//!
//! | TC | Scenario | Expected |
//! |----|----------|----------|
//! | T01 | The child's stdin, stdout, and stderr | All three are terminals |
//! | T02 | The child's environment | `build_command()`'s — inherited `CLAUDE_CONFIG_DIR` and `TERM` kept, `CLAUDECODE` removed, typed env set |
//! | T03 | The child's arguments | `build_command()`'s — `-c` present when continuation is on |
//! | T04 | `claude` not on `PATH` | `Err` of kind `NotFound`, unwrapped rather than wrapped |

#![ cfg( all( unix, feature = "pty" ) ) ]

mod fake_claude_bin;

use core::time::Duration;
use std::io::Read;
use std::time::Instant;

use claude_pty_core::WinSize;
use claude_runner_core::ClaudeCommand;
use fake_claude_bin::fake_claude_dir;

/// Longest a test waits for the child's output to reach EOF before failing.
const READ_TIMEOUT : Duration = Duration::from_secs( 10 );

/// Read everything until EOF (a pty master reports the slave's last close as `EIO`, taken
/// here as EOF), bounded by [`READ_TIMEOUT`].
fn read_to_eof( reader : &mut impl Read ) -> String
{
  let deadline = Instant::now() + READ_TIMEOUT;
  let mut acc = String::new();
  let mut chunk = [ 0_u8; 1024 ];
  loop
  {
    let n = reader.read( &mut chunk ).unwrap_or( 0 );
    if n == 0
    {
      return acc;
    }
    acc.push_str( &String::from_utf8_lossy( &chunk[ ..n ] ) );
    assert!( Instant::now() < deadline, "timed out waiting for EOF; got: {acc:?}" );
  }
}

/// Set `vars` on this process for the duration of `spawn`, then restore what was there.
#[ allow( unsafe_code ) ]
fn with_env< T >( vars : &[ ( &str, &str ) ], spawn : impl FnOnce() -> T ) -> T
{
  let saved : Vec< _ > = vars.iter().map( | ( key, _ ) | ( *key, std::env::var_os( key ) ) ).collect();
  for ( key, value ) in vars
  {
    // SAFETY: nextest isolates each test into its own process; no other thread reads the
    // environment concurrently.
    unsafe { std::env::set_var( key, value ); }
  }
  let result = spawn();
  for ( key, value ) in saved
  {
    if let Some( v ) = value
    {
      // SAFETY: restoring the value captured above; same invariant as the `set_var` above.
      unsafe { std::env::set_var( key, v ); }
    }
    else
    {
      // SAFETY: restoring the absence captured above; same invariant as the `set_var` above.
      unsafe { std::env::remove_var( key ); }
    }
  }
  result
}

/// Spawn `cmd` on a pty against a fake `claude` running `body`, with `vars` in the inherited
/// environment, and return everything the child printed before exiting.
fn pty_output_of( cmd : &ClaudeCommand, body : &str, vars : &[ ( &str, &str ) ] ) -> String
{
  let ( _dir, path_val ) = fake_claude_dir( body );
  let mut all_vars = vec![ ( "PATH", path_val.as_str() ) ];
  all_vars.extend_from_slice( vars );
  let spawned = with_env( &all_vars, || cmd.spawn_pty( WinSize::default() ) );

  let mut session = spawned.expect( "spawn_pty must succeed with fake claude" );
  let mut reader = session.take_reader().expect( "reader already taken" );
  let out = read_to_eof( &mut reader );
  drop( reader );
  session.shutdown().expect( "shutdown failed" );
  out
}

/// T01: the child sees a terminal on every standard stream.
///
/// That is the whole point over `spawn_tty_stderr_piped()`: claude keeps its interactive TUI
/// because nothing it checks is a pipe, yet the caller still receives every byte it prints.
#[ test ]
fn t01_child_has_a_terminal_on_every_stream()
{
  let out = pty_output_of(
    &ClaudeCommand::new(),
    "for fd in 0 1 2; do if [ -t \"$fd\" ]; then printf 'tty%s ' \"$fd\"; fi; done; printf '\\n'",
    &[],
  );

  assert!( out.contains( "tty0 tty1 tty2" ), "child is missing a terminal on some stream: {out:?}" );
}

/// T02: the child's environment is exactly `build_command()`'s, with no pty-side scrub.
///
/// The regression this guards: `PtySession::spawn` would have scrubbed `CLAUDE_CONFIG_DIR`
/// (the operator's account silently swapped for the default one) and replaced `TERM`, although
/// every byte the child prints lands on the operator's own terminal.
#[ test ]
fn t02_child_environment_is_build_commands()
{
  let cmd = ClaudeCommand::new().with_max_output_tokens( 4321 );
  let out = pty_output_of(
    &cmd,
    "printf 'CFG=[%s] CC=[%s] TERM=[%s] MOT=[%s]\\n' \"${CLAUDE_CONFIG_DIR:-}\" \"${CLAUDECODE:-}\" \"${TERM:-}\" \"${CLAUDE_CODE_MAX_OUTPUT_TOKENS:-}\"",
    &[ ( "CLAUDE_CONFIG_DIR", "/probe/config" ), ( "CLAUDECODE", "1" ), ( "TERM", "xterm-relay-probe" ) ],
  );

  assert!(
    out.contains( "CFG=[/probe/config] CC=[] TERM=[xterm-relay-probe] MOT=[4321]" ),
    "child environment diverges from build_command()'s: {out:?}",
  );
}

/// T03: the child's arguments are `build_command()`'s — here, the `-c` a resume depends on.
#[ test ]
fn t03_child_arguments_are_build_commands()
{
  let cmd = ClaudeCommand::new().with_continue_conversation( true );
  let out = pty_output_of( &cmd, "printf 'ARGS=[%s]\\n' \"$*\"", &[] );

  let args = out.split( "ARGS=[" ).nth( 1 ).and_then( | rest | rest.split( ']' ).next() ).unwrap_or_default();
  assert!(
    args.split_whitespace().any( | a | a == "-c" ),
    "-c missing from the child's arguments: {out:?}",
  );
}

/// T04: a missing `claude` surfaces as `NotFound`, the way every other spawn method reports it.
///
/// Callers already turn that kind into an install hint; a wrapped error would hide it.
#[ test ]
// `core::io::ErrorKind` needs the unstable `core_io` feature — clippy's std->core suggestion
// does not compile on stable (BUG-596).
#[ allow( clippy::std_instead_of_core ) ]
fn t04_missing_binary_is_not_found()
{
  let empty = tempfile::TempDir::new().expect( "tmpdir" );
  let path_val = empty.path().display().to_string();

  let result = with_env( &[ ( "PATH", path_val.as_str() ) ], || ClaudeCommand::new().spawn_pty( WinSize::default() ) );

  let err = result.expect_err( "spawn_pty succeeded with no claude on PATH" );
  assert_eq!( err.kind(), std::io::ErrorKind::NotFound, "unexpected error: {err}" );
}
