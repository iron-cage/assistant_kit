use std::io::IsTerminal;
use claude_runner_core::{ ClaudeCommand, ErrorKind, ExecutionOutput, signal_exit_code };
use super::parse::{ CliArgs, ExpectStrategy };
use super::fence::strip_fences;
use super::retry_classify::{ ClassAttempts, classify_to_class, class_fields, delay_suffix, first_message, resolve_count, resolve_delay };
use claude_journal::{ EventRecord, EventType, JournalWriter };
use claude_storage_core::SessionId;

// -------------------------------------------------------------------
// Journal helpers
// -------------------------------------------------------------------

// Resolve the process-wide attribution triple `(user, host, account)` once.
//
// `user`/`host` come from claude_profile_core's env fallback chains
// (`$USER` → `$USERNAME` → `"user"`; `$HOSTNAME` → `/etc/hostname` → `"local"`).
// `account` resolution hierarchy (first hit wins, task 542): non-empty
// `CLR_ACCOUNT` env override → this machine's active-account marker in the
// default credential store → `None`. The marker holds only the account NAME
// (email or redirect profile name) — never token material — so journaling it
// leaks no secret. All three are stable for the life of the process; caching
// keeps the store read off the per-event path.
fn attribution() -> &'static ( String, String, Option< String > )
{
  static ATTR : std::sync::OnceLock< ( String, String, Option< String > ) > = std::sync::OnceLock::new();
  ATTR.get_or_init( ||
  {
    let user    = claude_profile_core::account::resolve_user();
    let host    = claude_profile_core::account::resolve_hostname();
    let account = resolve_account();
    ( user, host, account )
  } )
}

// Resolve the account identity for journal attribution; `None` when unknown.
fn resolve_account() -> Option< String >
{
  if let Ok( v ) = std::env::var( "CLR_ACCOUNT" )
  {
    if !v.is_empty() { return Some( v ); }
  }
  let store = claude_profile_core::account::default_credential_store()?;
  claude_profile_core::account::active_account( &store )
}

// Stamp attribution fields onto an event before it is appended (task 542).
//
// Ordering matters: `dir` falls back to the process cwd first (explicit
// `--dir`/`--to` values already in the field always win), then `agent_id` is
// composed from the effective dir — so both fields describe the same location.
// `agent_id` stays `None` only when the cwd itself is unresolvable (deleted
// cwd); `user`/`host` are always set, `account` when an identity resolved.
pub( super ) fn stamp_attribution( ev : &mut EventRecord )
{
  if ev.fields.dir.is_none()
  {
    ev.fields.dir = std::env::current_dir().ok().map( | p | p.display().to_string() );
  }
  let ( user, host, account ) = attribution();
  ev.fields.user = Some( user.clone() );
  ev.fields.host = Some( host.clone() );
  ev.fields.account.clone_from( account );
  ev.fields.agent_id = ev.fields.dir.as_deref()
    .map( | d | claude_journal::compose_agent_id( user, host, d ) );
}

// Emit a journal event; silently ignores write errors.
//
// Journaling is best-effort — a write failure must never abort the runner.
// Attribution stamping happens here so every emission helper inherits it.
fn emit( writer : Option< &JournalWriter >, ev : &mut EventRecord )
{
  if let Some( w ) = writer
  {
    stamp_attribution( ev );
    let _ = w.append( ev );
  }
}

// Return true if the journal level is "full" (stdout/stderr included in events).
fn is_full_level( cli : &CliArgs ) -> bool
{
  cli.journal.as_deref().unwrap_or( "full" ) == "full"
}

// Emit an Execution event (success or error path).
//
// `fallback_message` overrides `cli.message` in the journal when BUG-327's one-shot
// fallback substitution fired for this attempt — Some(FALLBACK_MESSAGE) once set, else None.
// BUG-428's resume-rejection fallback never sets this — it drops -c but preserves the
// original message, so its fallback_note stays None (see FallbackReason in execution.rs).
fn emit_execution(
  writer           : Option< &JournalWriter >,
  cli              : &CliArgs,
  stdout           : &str,
  stderr           : &str,
  exit_code        : i32,
  fallback_message : Option< &str >,
)
{
  let mut ev               = EventRecord::new( EventType::Execution );
  ev.fields.exit_code      = Some( exit_code );
  ev.fields.message         = fallback_message.map( ToOwned::to_owned ).or_else( || cli.message.clone() );
  ev.fields.dir.clone_from( &cli.dir );
  ev.fields.model.clone_from( &cli.model );
  ev.fields.timeout_secs   = cli.timeout;
  ev.fields.output_style.clone_from( &cli.output_style );
  ev.fields.output_format.clone_from( &cli.output_format );
  if is_full_level( cli )
  {
    const TRUNCATE : usize = 1_048_576;
    const MARKER   : &str  = "\n[truncated at 1MB]";
    if !stdout.is_empty()
    {
      let mut s : String = stdout.chars().take( TRUNCATE ).collect();
      if stdout.chars().count() > TRUNCATE { s.push_str( MARKER ); }
      ev.fields.stdout = Some( s );
    }
    if !stderr.is_empty()
    {
      let mut s : String = stderr.chars().take( TRUNCATE ).collect();
      if stderr.chars().count() > TRUNCATE { s.push_str( MARKER ); }
      ev.fields.stderr = Some( s );
    }
  }
  emit( writer, &mut ev );
}

// Emit a Timeout event.
fn emit_timeout(
  writer       : Option< &JournalWriter >,
  cli          : &CliArgs,
  timeout_secs : u32,
)
{
  let mut ev             = EventRecord::new( EventType::Timeout );
  ev.fields.exit_code    = Some( 4 );
  ev.fields.timeout_secs = Some( timeout_secs );
  ev.fields.message.clone_from( &cli.message );
  emit( writer, &mut ev );
}

// Emit a Retry event.
fn emit_retry(
  writer        : Option< &JournalWriter >,
  error_class   : &str,
  attempt       : u32,
  limit         : u32,
  delay_secs    : u32,
  error_message : &str,
)
{
  let mut ev              = EventRecord::new( EventType::Retry );
  ev.fields.error_class   = Some( error_class.to_string() );
  ev.fields.attempt       = Some( attempt );
  ev.fields.limit         = Some( limit );
  ev.fields.delay_secs    = Some( delay_secs );
  ev.fields.error_message = Some( error_message.to_string() );
  emit( writer, &mut ev );
}

// Emit a ValidationRetry event.
fn emit_validation_retry(
  writer     : Option< &JournalWriter >,
  attempt    : u32,
  limit      : u32,
  delay_secs : u32,
  msg        : &str,
)
{
  let mut ev              = EventRecord::new( EventType::ValidationRetry );
  ev.fields.attempt       = Some( attempt );
  ev.fields.limit         = Some( limit );
  ev.fields.delay_secs    = Some( delay_secs );
  ev.fields.error_message = Some( msg.to_string() );
  emit( writer, &mut ev );
}

// Emit an Interactive event.
//
// Fix(BUG-539): interactive events now carry the session duration (AC-012).
// Root cause: run_interactive() never captured a start instant, so no elapsed
//   time could cross this call boundary — every interactive event journaled only
//   exit_code/message/dir/model while the schema's duration_ms sat unused.
// Pitfall: duration must come from a monotonic Instant captured at
//   run_interactive() entry — never from subtracting event `ts` wall-clock
//   strings, and never from the polling path's `deadline` (that is start+timeout).
fn emit_interactive(
  writer      : Option< &JournalWriter >,
  cli         : &CliArgs,
  exit_code   : i32,
  duration_ms : u64,
)
{
  let mut ev             = EventRecord::new( EventType::Interactive );
  ev.fields.exit_code    = Some( exit_code );
  ev.fields.duration_ms  = Some( duration_ms );
  ev.fields.message.clone_from( &cli.message );
  ev.fields.dir.clone_from( &cli.dir );
  ev.fields.model.clone_from( &cli.model );
  emit( writer, &mut ev );
}

// -------------------------------------------------------------------

// Return a user-facing error message for a spawn `io::Error`.
//
// Distinguishes the common "not found" case (claude not installed) from other OS errors
// so callers can surface an actionable install hint without duplicating the check.
// Fix(BUG-298): prepend `[Runner]` to both branches of `spawn_error_msg`.
// Root cause: both branches returned bare strings without the class prefix, so the error
//   classification display showed no class label — the `[Runner]` marker was present in
//   `classify_error()` logic but never inserted into the human-facing message.
// Pitfall: spawn errors bypass the normal `ExecutionOutput`-based classification path;
//   the `[Runner]` label must be injected here, at message construction time.
// clippy::std_instead_of_core's suggested `core::io::ErrorKind` does not exist on this
// toolchain (`io` is std-only) — its machine-applicable fix does not compile.
#[ allow( clippy::std_instead_of_core ) ]
fn spawn_error_msg( e : &std::io::Error ) -> String
{
  if e.kind() == std::io::ErrorKind::NotFound
  {
    "[Runner] claude binary not found in PATH — install with: npm i -g @anthropic-ai/claude-code".to_string()
  }
  else
  {
    format!( "[Runner] Failed to execute Claude Code: {e}" )
  }
}

// Check if the deadline has been reached; if so, kill the child and return `true`.
// Otherwise sleep 50ms and return `false`.
//
// The caller decides what to do on timeout: print-mode returns a synthetic
// `ExecutionOutput` (exit 4) to the retry loop; interactive mode exits directly.
fn check_timeout( child : &mut std::process::Child, deadline : std::time::Instant ) -> bool
{
  if std::time::Instant::now() >= deadline
  {
    let _ = child.kill();
    let _ = child.wait();
    return true;
  }
  std::thread::sleep( core::time::Duration::from_millis( 50 ) );
  false
}

/// Write `content` to the output file at `path` if present; exit 1 on error.
fn write_output_file( path : Option< &str >, content : &str )
{
  if let Some( p ) = path
  {
    if let Err( e ) = std::fs::write( p, content.as_bytes() )
    {
      eprintln!( "Error: failed to write output file '{p}': {e}" );
      std::process::exit( 1 );
    }
  }
}

/// Validate `out` against `--expect`; apply retry/default/fail strategy on mismatch.
///
/// Returns `out` when validation passes (or when `--expect` is not set).
/// Exits the process when a mismatch is not resolved:
/// - Retry exhausted → exit 3; Fail strategy → exit 3.
/// - Retry succeeds or Default strategy → prints result and exits 0.
fn apply_expect_validation(
  cli     : &CliArgs,
  builder : &ClaudeCommand,
  out     : String,
  journal : Option< &JournalWriter >,
) -> String
{
  let Some( ref pattern ) = cli.expect else { return out; };
  let allowed : Vec< String > = pattern.split( '|' )
    .map( | s | s.trim().to_lowercase() )
    .collect();
  let trimmed = out.trim().to_lowercase();

  if allowed.iter().any( | v | v.as_str() == trimmed ) { return out; }

  match &cli.expect_strategy
  {
    Some( ExpectStrategy::Retry ) =>
    {
      let retries = resolve_count(
        cli.retry_override,
        cli.retry_on_validation,
        cli.retry_default,
      ) as usize;
      let delay = resolve_delay(
        cli.retry_override_delay,
        cli.validation_delay,
        cli.retry_default_delay,
      );
      let msg = format!( "expected \"{pattern}\", got \"{}\"", out.trim() );
      for attempt in 1 ..= retries
      {
        let suf = delay_suffix( delay );
        eprintln!(
          "{}[Validation] {msg} — retrying{suf} (attempt {attempt}/{})…",
          claude_core::trace_ts(),
          retries + 1
        );
        if delay > 0
        {
          std::thread::sleep( core::time::Duration::from_secs( u64::from( delay ) ) );
        }
        emit_validation_retry(
          journal,
          u32::try_from( attempt ).unwrap_or( u32::MAX ),
          u32::try_from( retries + 1 ).unwrap_or( u32::MAX ),
          delay,
          &msg,
        );
        let retry_output = match builder.execute()
        {
          Ok( o )  => o,
          Err( e ) => { eprintln!( "Error: [Runner] {e}" ); std::process::exit( 1 ); }
        };
        if !retry_output.stderr.is_empty() { eprint!( "{}", retry_output.stderr ); }
        if retry_output.exit_code != 0 { std::process::exit( retry_output.exit_code ); }
        let retry_out = if cli.strip_fences
        {
          strip_fences( &retry_output.stdout )
        }
        else
        {
          retry_output.stdout
        };
        if allowed.iter().any( | v | v.as_str() == retry_out.trim().to_lowercase() )
        {
          write_output_file( cli.output_file.as_deref(), &retry_out );
          print!( "{retry_out}" );
          std::process::exit( 0 );
        }
      }
      eprintln!(
        "Error: [Validation] expected \"{pattern}\", got \"{}\" — retries exhausted (exit 3)",
        out.trim()
      );
      std::process::exit( 3 );
    }
    Some( ExpectStrategy::Default( fallback ) ) =>
    {
      let fallback = fallback.clone();
      write_output_file( cli.output_file.as_deref(), &fallback );
      print!( "{fallback}" );
      std::process::exit( 0 );
    }
    Some( ExpectStrategy::Fail ) | None =>
    {
      eprintln!(
        "Error: [Validation] expected \"{pattern}\", got \"{}\" (exit 3)",
        out.trim()
      );
      std::process::exit( 3 );
    }
  }
}

/// Execute one print-mode subprocess attempt with an optional timeout watchdog.
///
/// Returns `Ok(ExecutionOutput)` on success or timeout (exit 4 for timeout).
/// Returns `Err(io::Error)` on spawn failure so `run_print_mode()` can apply
/// Runner-class retry logic via `apply_runner_retry()`.
///
/// When `timeout_secs == 0`, `builder.execute()` is used (blocking, no polling overhead).
/// When `timeout_secs > 0`, `spawn_piped()` + `try_wait()` polling is used with background
/// reader threads draining stdout/stderr to prevent pipe-buffer deadlock when the subprocess
/// produces more than the kernel pipe buffer (64 KiB on Linux).
fn execute_print_attempt( builder : &ClaudeCommand, timeout_secs : u32 )
  -> Result< ExecutionOutput, std::io::Error >
{
  if timeout_secs == 0
  {
    // Fix(BUG-240): always emit fatal spawn errors regardless of verbosity.
    // Root cause: Err(e) branch was inside `if verbosity.shows_errors()`; verbosity 0 swallowed fatal errors.
    // Pitfall: verbosity gates runner diagnostics only — never fatal errors.
    // Fix(BUG-299): return Err instead of exit so run_print_mode() can apply runner retry.
    return match builder.execute()
    {
      Ok( o )  => Ok( o ),
      Err( e ) => Err( std::io::Error::other( e.to_string() ) ),
    };
  }

  // Timeout path: spawn with piped I/O, drain pipes in background threads, and poll
  // for exit with try_wait().
  //
  // Pitfall (pipe deadlock): without background draining, a subprocess that writes more
  //   than the kernel pipe buffer (64 KiB) blocks on write.  try_wait() then never
  //   returns Some(_), and the test hangs until timeout fires.  Background threads prevent
  //   this by continuously consuming the pipe, allowing the subprocess to run to completion.
  // Fix(BUG-299): return Err with descriptive message so run_print_mode() can apply runner retry.
  let mut child = match builder.spawn_piped()
  {
    Ok( c )  => c,
    Err( e ) =>
    {
      // clippy::std_instead_of_core's suggested `core::io::ErrorKind` does not exist on this
      // toolchain (`io` is std-only) — its machine-applicable fix does not compile.
      #[ allow( clippy::std_instead_of_core ) ]
      let msg = if e.kind() == std::io::ErrorKind::NotFound
      {
        "claude binary not found in PATH — install with: npm i -g @anthropic-ai/claude-code".to_string()
      }
      else
      {
        format!( "Failed to execute Claude Code: {e}" )
      };
      return Err( std::io::Error::other( msg ) );
    }
  };

  // Take pipe handles before entering the poll loop so background threads own them.
  // spawn_piped() is expected to always set both to Some — treat a violation of that
  // contract as a spawn failure (like the branch above) rather than panicking.
  let ( Some( stdout_pipe ), Some( stderr_pipe ) ) = ( child.stdout.take(), child.stderr.take() )
  else
  {
    return Err( std::io::Error::other( "spawn_piped() did not provide piped stdout/stderr" ) );
  };

  let stdout_t = std::thread::spawn( move || -> Vec< u8 >
  {
    use std::io::Read as _;
    let mut buf = Vec::new();
    let _ = { let mut r = stdout_pipe; r.read_to_end( &mut buf ) };
    buf
  } );
  let stderr_t = std::thread::spawn( move || -> Vec< u8 >
  {
    use std::io::Read as _;
    let mut buf = Vec::new();
    let _ = { let mut r = stderr_pipe; r.read_to_end( &mut buf ) };
    buf
  } );

  let deadline = std::time::Instant::now()
    + core::time::Duration::from_secs( u64::from( timeout_secs ) );

  loop
  {
    match child.try_wait()
    {
      Ok( Some( status ) ) =>
      {
        // Subprocess exited: join reader threads to collect remaining buffered data.
        let stdout_bytes = stdout_t.join().unwrap_or_default();
        let stderr_bytes = stderr_t.join().unwrap_or_default();
        let exit_code = signal_exit_code( &status );
        let stdout = String::from_utf8_lossy( &stdout_bytes ).to_string();
        let stderr = String::from_utf8_lossy( &stderr_bytes ).to_string();
        return Ok( ExecutionOutput { stdout, stderr, exit_code } );
      }
      Ok( None ) =>
      {
        if check_timeout( &mut child, deadline )
        {
          // Drop reader threads — do NOT join.  Shell child processes (e.g. `sleep`)
          // inherit the pipe write end; joining would block until they exit too.
          // Dropped JoinHandles are detached; threads complete when the pipe closes.
          drop( stdout_t );
          drop( stderr_t );
          return Ok( ExecutionOutput
          {
            stdout   : String::new(),
            stderr   : format!( "timeout after {timeout_secs}s" ),
            exit_code : 4,
          } );
        }
      }
      Err( e ) => { eprintln!( "Error: {e}" ); std::process::exit( 1 ); }
    }
  }
}

/// Apply Runner-class retry logic for spawn failures.
///
/// On non-final attempt: emits a `[Runner]` retry message, sleeps the configured
/// delay, and returns `()` so the caller can re-attempt the spawn.
/// On exhaustion: emits a `[Runner]` error message and calls `std::process::exit(1)`.
/// Visibility `pub(super)` so gate.rs (sibling under `cli/`) can call it for gate timeouts.
///
/// # Fix(BUG-299)
/// Root cause: `--retry-on-runner`/`--runner-delay` params were parsed but never wired to
///   any retry call site — all spawn-error arms called `exit(1)` directly, bypassing the system.
/// Pitfall: Runner retry is caller-driven (Option B): `run_print_mode()` owns the outer loop
///   and calls `execute_print_attempt()` again after `apply_runner_retry()` returns `()`.
///   Unlike `apply_expect_validation()` (owns its loop), this function only decides+waits.
pub( super ) fn apply_runner_retry(
  cli     : &CliArgs,
  err     : &std::io::Error,
  attempt : &mut u32,
  journal : Option< &JournalWriter >,
)
{
  let count = resolve_count( cli.retry_override, cli.retry_on_runner, cli.retry_default );
  let delay = resolve_delay( cli.retry_override_delay, cli.runner_delay, cli.retry_default_delay );
  let msg   = err.to_string();

  if *attempt < u32::from( count )
  {
    *attempt += 1;
    let suf = delay_suffix( delay );
    eprintln!(
      "{}[Runner] {msg} — retrying{suf} (attempt {}/{})…",
      claude_core::trace_ts(),
      *attempt,
      u32::from( count ) + 1
    );
    // Emit RunnerRetry event.
    {
      let mut ev              = EventRecord::new( EventType::RunnerRetry );
      ev.fields.attempt       = Some( *attempt );
      ev.fields.limit         = Some( u32::from( count ) + 1 );
      ev.fields.delay_secs    = Some( delay );
      ev.fields.error_message = Some( msg.clone() );
      emit( journal, &mut ev );
    }
    if delay > 0
    {
      std::thread::sleep( core::time::Duration::from_secs( u64::from( delay ) ) );
    }
    return;
  }

  eprintln!( "{}Error: [Runner] {msg} — retries exhausted (exit 1)", claude_core::trace_ts() );
  std::process::exit( 1 );
}

/// Default watchdog for print-mode when `--timeout` is absent and `CLR_TIMEOUT` is unset.
/// `run_interactive()` also adopts this constant (BUG-425), but only for non-TTY stdin —
/// a genuine TTY-attached session keeps the unlimited `unwrap_or( 0 )` default.
///
/// 0 = no built-in watchdog (TSK-503): sessions run unlimited unless the caller expresses
/// `--timeout`/`CLR_TIMEOUT`. The former 3600 s (1 h) default killed long agentic sessions
/// mid-work — clr already neutralizes claude's inner wind-down ceiling
/// (`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0`) precisely to let background work run past
/// arbitrary deadlines, and the outer kill contradicted that. The constant and the
/// `default_print_timeout()` resolution chain stay so `_CLR_DEFAULT_TIMEOUT` can still arm
/// a default-path watchdog in tests (invariant/007).
const DEFAULT_PRINT_TIMEOUT_SECS : u32 = 0;

/// Diagnostic Claude Code prints when a resumed session's deferred-tool marker is stale
/// (tool already ran) or falls outside the tail-scan window (BUG-327).
/// Resending the original message reproduces the same stale-marker state, so this class
/// cannot recover via the standard same-message retry path — see `run_print_mode()`.
const DEFERRED_TOOL_MARKER : &str = "No deferred tool marker found in the resumed session";

/// One-shot substitute message sent when `DEFERRED_TOOL_MARKER` fires (BUG-327).
const FALLBACK_MESSAGE : &str = "Continue.";

/// Message claude itself prints when `-c` was injected for a `.jsonl` transcript that
/// structurally qualified as a resume candidate but recorded zero model turns (BUG-428).
/// See `session_exists()`/`most_recent_session_in_dir()` (`builder.rs:25-45`,
/// `claude_storage_core/src/continuation.rs:109-147`) for the qualification gap, and
/// `contract/claude_code/docs/version/088_v2_1_187.md:19` for claude's own documented,
/// content-aware `--resume` rejection this string reports.
const RESUME_REJECTED_MARKER : &str = "No conversation found to continue";

/// Distinguishes which one-shot fallback mechanism produced `fallback_builder`'s
/// substitute command, so `fallback_note` (below) knows whether to substitute
/// `FALLBACK_MESSAGE` when journaling (`DeferredToolMarker`, BUG-327) or preserve the
/// original message unchanged (`ResumeRejected`, BUG-428 — the retry drops `-c` but
/// never touches the message itself).
#[ derive( Clone, Copy, PartialEq, Eq ) ]
enum FallbackReason
{
  DeferredToolMarker,
  ResumeRejected,
}

/// Resolve the default print-mode timeout.
///
/// In production: always returns `DEFAULT_PRINT_TIMEOUT_SECS` (0 = unlimited, TSK-503).
/// In tests: `_CLR_DEFAULT_TIMEOUT` env var overrides the constant so integration
///   tests can arm a default-path watchdog and verify the kill path.
/// The `_` prefix signals internal/test-only use — not exposed in `--help`.
fn default_print_timeout() -> u32
{
  std::env::var( "_CLR_DEFAULT_TIMEOUT" )
    .ok()
    .and_then( | s | s.parse().ok() )
    .unwrap_or( DEFAULT_PRINT_TIMEOUT_SECS )
}

/// Execute in non-interactive print mode with live NDJSON streaming.
///
/// Activated only from `run_print_mode()` when `--output-format stream-json`
/// is set. Spawns via `spawn_piped()` and prints each stdout line as it
/// arrives, flushed immediately — unlike `execute_print_attempt()`'s timeout
/// path, which also drains via a background thread but only returns one
/// accumulated `ExecutionOutput` after the subprocess exits.
///
/// Deliberately bypasses the retry hierarchy, `--expect` validation, and
/// summary rendering: all three assume one accumulated response blob, which
/// does not apply to a raw NDJSON event stream — a stream-json caller wants
/// the events verbatim and live, not retried/validated/summarized.
fn run_print_mode_streaming(
  builder : &ClaudeCommand,
  cli     : &CliArgs,
  journal : Option< &JournalWriter >,
)
{
  use std::io::{ BufRead, BufReader, Write };

  let mut child = match builder.spawn_piped()
  {
    Ok( c )  => c,
    Err( e ) =>
    {
      // clippy::std_instead_of_core's suggested `core::io::ErrorKind` does not exist on this
      // toolchain (`io` is std-only) — its machine-applicable fix does not compile.
      #[ allow( clippy::std_instead_of_core ) ]
      let msg = if e.kind() == std::io::ErrorKind::NotFound
      {
        "claude binary not found in PATH — install with: npm i -g @anthropic-ai/claude-code".to_string()
      }
      else
      {
        format!( "Failed to execute Claude Code: {e}" )
      };
      eprintln!( "Error: {msg}" );
      std::process::exit( 1 );
    }
  };

  // spawn_piped() is expected to always set both to Some — treat a violation of that
  // contract as a spawn failure (like the branch above) rather than panicking.
  let ( Some( stdout_pipe ), Some( stderr_pipe ) ) = ( child.stdout.take(), child.stderr.take() )
  else
  {
    eprintln!( "Error: spawn_piped() did not provide piped stdout/stderr" );
    std::process::exit( 1 );
  };

  // Drain stderr on a background thread while stdout is read line-by-line on this
  // thread — without it, a subprocess that fills the stderr pipe buffer (64 KiB)
  // while this thread blocks reading stdout would deadlock (same rationale as
  // execute_print_attempt()'s timeout path above).
  let stderr_t = std::thread::spawn( move || -> Vec< u8 >
  {
    use std::io::Read as _;
    let mut buf = Vec::new();
    let _ = { let mut r = stderr_pipe; r.read_to_end( &mut buf ) };
    buf
  } );

  let mut collected_stdout = String::new();
  let reader = BufReader::new( stdout_pipe );
  let mut out = std::io::stdout().lock();
  for line in reader.lines()
  {
    let Ok( line ) = line else { break };
    collected_stdout.push_str( &line );
    collected_stdout.push( '\n' );
    // Explicit flush is required: stdout is block-buffered (not line-buffered)
    // when piped rather than attached to a terminal, so without this a caller
    // reading clr's own stdout incrementally would still see nothing until exit.
    let _ = writeln!( out, "{line}" );
    let _ = out.flush();
  }
  drop( out );

  let status = child.wait().unwrap_or_else( | e |
  {
    eprintln!( "Error: failed to wait for Claude Code subprocess: {e}" );
    std::process::exit( 1 );
  } );
  let stderr_bytes = stderr_t.join().unwrap_or_default();
  let stderr = String::from_utf8_lossy( &stderr_bytes ).to_string();
  if !stderr.is_empty() { eprint!( "{stderr}" ); }

  let exit_code = signal_exit_code( &status );
  emit_execution( journal, cli, &collected_stdout, &stderr, exit_code, None );
  std::process::exit( exit_code );
}

/// Execute in non-interactive print mode (captures output).
///
/// Both `--print` (passed to claude) and output capture are required:
/// `--print` tells claude to run single-shot with clean text output (no TUI);
/// output capture makes the content available for programmatic use.
/// Without `--print`, captured output would be TUI escape codes.
///
/// Uses a 4-tier retry hierarchy: override → class-specific → class-default → fallback.
/// Every error class is retried when its effective count > 0.
/// Console output uses `[Class] <message>` format on stderr.
/// Supports subprocess timeout via `--timeout` (0 = unlimited; absent = `DEFAULT_PRINT_TIMEOUT_SECS`,
/// itself 0 since TSK-503 — the watchdog arms only from an expressed value or the test hook).
#[ allow( clippy::too_many_lines ) ] // retry orchestration — per-class attempt counters, delay logic, and exit handling in one coherent loop
pub( super ) fn run_print_mode(
  builder             : &ClaudeCommand,
  cli                 : &CliArgs,
  journal             : Option< &JournalWriter >,
  expected_session_id : Option< &SessionId >,
)
{
  // DEFAULT_PRINT_TIMEOUT_SECS is 0 since TSK-503 — absent --timeout/CLR_TIMEOUT means
  // unlimited (BUG-305's 1 h default retired; it killed long agentic sessions mid-work).
  // Pitfall: keep the resolution flowing through default_print_timeout(), never a literal —
  //   the _CLR_DEFAULT_TIMEOUT test hook is the only remaining way tests arm this path,
  //   and run_interactive() (BUG-425) shares the same chain for non-TTY stdin.
  let timeout_secs = cli.timeout.unwrap_or( default_print_timeout() );
  // Validate stdin file before the retry loop — a missing file is a user error,
  // not a transient spawn failure; it must not trigger runner retry.
  if let Some( ref file_path ) = cli.file
  {
    if let Err( e ) = std::fs::File::open( file_path )
    {
      eprintln!( "Error: cannot open stdin file '{file_path}': {e}" );
      std::process::exit( 1 );
    }
  }

  // stream-json output is a raw NDJSON event stream, not a one-shot response —
  // the retry hierarchy, --expect validation, and summary rendering below all
  // assume one accumulated response blob, so none of them apply here. Delegate
  // to the dedicated streaming path and never fall through to the batched loop.
  if cli.output_format.as_deref() == Some( "stream-json" )
  {
    run_print_mode_streaming( builder, cli, journal );
    return;
  }
  // Per-class attempt counters (one field per ErrorClass variant — see ClassAttempts).
  let mut attempts = ClassAttempts::default();
  // Fix(BUG-299): Runner retry counter — tracks spawn failure attempts separately from class retries.
  let mut runner_attempt = 0u32;
  // Fix(BUG-327): one-shot fallback builder — Some(..) once either the deferred-tool
  // marker (BUG-327) or a resume-rejection (BUG-428) has fired. The paired FallbackReason
  // records which mechanism fired so fallback_note (below) only substitutes
  // FALLBACK_MESSAGE for the former — the latter drops -c but preserves cli.message.
  let mut fallback_builder : Option< ( ClaudeCommand, FallbackReason ) > = None;

  loop
  {
    let active = fallback_builder.as_ref().map_or( builder, | ( cmd, _ ) | cmd );
    // Fix(BUG-327): journaled message must reflect the fallback substitution, not the
    // original cli.message, once the DeferredToolMarker fallback is set — see
    // emit_execution(). Fix(BUG-428): ResumeRejected's fallback never substitutes the
    // message, so it must not trigger this note.
    let fallback_note = fallback_builder.as_ref().and_then(
      | ( _, reason ) | ( *reason == FallbackReason::DeferredToolMarker ).then_some( FALLBACK_MESSAGE )
    );
    // Fix(BUG-240): spawn errors always emitted regardless of verbosity (inside execute_print_attempt).
    // Root cause: Err(e) branch was guarded by verbosity check; verbosity 0 swallowed fatal spawn errors.
    // Pitfall: verbosity gates diagnostics only — fatal errors must surface regardless of verbosity level.
    // Fix(BUG-299): handle Err(spawn_err) from execute_print_attempt() via apply_runner_retry().
    let mut output = match execute_print_attempt( active, timeout_secs )
    {
      Ok( o )  => o,
      Err( e ) =>
      {
        apply_runner_retry( cli, &e, &mut runner_attempt, journal );
        continue;
      }
    };

    // Fix(BUG-590): claude can report a session-limit/auth/API failure as a zero-turn
    //   "success" — exit 0, is_error:false, num_turns:0 — which classify_error() never
    //   sees because it returns None whenever exit_code == 0. Probe a copy forced to
    //   exit_code 1 and promote the real exit code only when it names an actual failure
    //   kind, so a genuinely empty-but-successful zero-turn run still falls through as
    //   success — never a blanket "zero turns == failure" rule.
    // Root cause: classify_error() is gated on exit_code != 0, so a failure the CLI
    //   mis-reports as exit 0 is structurally invisible to it regardless of content.
    // Pitfall: read num_turns via summary::num_turns() (depth-aware, gated), never a
    //   substring scan — the field can also appear inside a nested object at another depth.
    if output.exit_code == 0 && super::summary::num_turns( &output.stdout ) == Some( 0 )
    {
      let probe = ExecutionOutput { exit_code : 1, ..output.clone() };
      if probe.classify_error().is_some_and( | kind | kind != ErrorKind::Unknown )
      {
        output.exit_code = 1;
      }
    }

    // Fix(BUG-317): suppress double-emission of CLR-synthesized timeout label.
    // Root cause: execute_print_attempt() stores the timeout label in output.stderr (exit 4);
    //   unconditional forward fires before the retry formatter, which also surfaces the same
    //   string via first_message(), concatenating bare "timeout after Ns" before "[Process]"
    //   with no newline separator — garbling every retry and exhaustion line on timeout.
    // Pitfall: storing CLR-synthesized strings in output.stderr violates the field's implicit
    //   contract (subprocess-originated only); gate on exit_code != 4 distinguishes them.
    // Save stderr before the eprint! so we can include it in journal events.
    let raw_stderr = output.stderr.clone();
    if !output.stderr.is_empty() && output.exit_code != 4
    {
      eprint!( "{}", output.stderr );
    }

    if output.exit_code == 4
    {
      emit_timeout( journal, cli, timeout_secs );
    }

    if output.exit_code != 0
    {
      // Fix(BUG-327): resumed session with a stale/out-of-window deferred-tool marker.
      // Root cause: classify_error() has no pattern for this diagnostic, so it fell through
      //   to the generic Unknown class and retried with the *same* message — which reproduces
      //   the same stale-marker state forever. One-shot substitution of FALLBACK_MESSAGE breaks the loop.
      // Pitfall: checked before classify_error() and gated on fallback_builder.is_none() so it
      //   can only fire once per run — a subprocess that keeps emitting the marker still falls
      //   through to the bounded classify_error()/retry-count path on the next iteration.
      if fallback_builder.is_none()
        && ( output.stdout.contains( DEFERRED_TOOL_MARKER ) || output.stderr.contains( DEFERRED_TOOL_MARKER ) )
      {
        if !cli.quiet
        {
          eprintln!( "[Runner] deferred tool marker not found in resumed session — retrying with fallback prompt…" );
        }
        emit_retry( journal, "FallbackPrompt", 1, 2, 0, "deferred tool marker not found in resumed session" );
        let fallback = active.clone().with_message( FALLBACK_MESSAGE.to_string() );
        fallback_builder = Some( ( fallback, FallbackReason::DeferredToolMarker ) );
        continue;
      }

      // Fix(BUG-428): resumed session structurally qualified (right extension, non-`agent-`
      //   prefix, non-zero size, valid UTF-8 stem — session_exists()'s 4 checks) but recorded
      //   zero model turns, so claude's own --resume logic rejects it content-aware
      //   (contract/claude_code/docs/version/088_v2_1_187.md:19). clr had no reactive fallback
      //   for this signature and surfaced the raw rejection misattributed as its own defect.
      // Root cause: session_exists() validates structure only, never content — a qualifying
      //   file with zero model turns still gets -c injected and claude then rejects it.
      // Pitfall: .contains() is a substring match; a differently-contextualized message that
      //   happens to embed this exact phrase (e.g., quoted inside a JSON envelope) would also
      //   fire — same accepted tradeoff as DEFERRED_TOOL_MARKER, untested by design at this scope.
      if fallback_builder.is_none()
        && ( output.stdout.contains( RESUME_REJECTED_MARKER ) || output.stderr.contains( RESUME_REJECTED_MARKER ) )
      {
        eprintln!(
          "clr: prior session was not resumable (claude rejected: \"{RESUME_REJECTED_MARKER}\") — starting a new session instead"
        );
        let fallback = active.clone().with_continue_conversation( false );
        fallback_builder = Some( ( fallback, FallbackReason::ResumeRejected ) );
        continue;
      }

      // Fix(BUG-037): classify non-zero exit for labeled diagnostic.
      // Root cause: no error classification existed; all non-zero exits produced identical log output.
      // Pitfall: classify_error() scans stdout AND stderr — rate-limit reason may be in stdout.
      let kind = output.classify_error();
      let class = classify_to_class( kind.as_ref(), output.exit_code );
      // Fix(BUG-325): Auth uses the same 3-tier retry resolution as all other classes.
      // Root cause: BUG-315 introduced `!is_auth_error` guard that blocked retry-block
      //   entry unconditionally, making `--retry-on-auth` a dead parameter.
      // Pitfall: never use `break` inside this retry block — break exits the loop and
      //   falls through to the function's implicit return (), bypassing the
      //   process::exit(exit_code) call below. Guard the block ENTRY instead.
      let label = class.label();
      let ( count_field, delay_field ) = class_fields( cli, class );
      let limit = resolve_count( cli.retry_override, count_field, cli.retry_default ) as usize;
      let delay = resolve_delay( cli.retry_override_delay, delay_field, cli.retry_default_delay );
      let use_summary = cli.output_style.as_deref().unwrap_or( "summary" ) == "summary";
      let msg = first_message( &output, class, use_summary );

      let counter = attempts.get_mut( class );
      if *counter < limit
      {
        *counter += 1;
        if !cli.quiet
        {
          let suf = delay_suffix( delay );
          eprintln!(
            "{}[{label}] {msg} — retrying{suf} (attempt {}/{})…",
            claude_core::trace_ts(),
            *counter,
            limit + 1
          );
        }
        emit_retry( journal, label, u32::try_from( *counter ).unwrap_or( u32::MAX ), u32::try_from( limit + 1 ).unwrap_or( u32::MAX ), delay, &msg );
        if delay > 0
        {
          std::thread::sleep( core::time::Duration::from_secs( u64::from( delay ) ) );
        }
        continue;
      }

      // Non-retriable error or retries exhausted.
      if !cli.quiet
      {
        if *counter > 0
        {
          eprintln!( "{}Error: [{label}] {msg} — retries exhausted (exit {})", claude_core::trace_ts(), output.exit_code );
        }
        else
        {
          eprintln!( "{}Error: [{label}] {msg} (exit {})", claude_core::trace_ts(), output.exit_code );
        }
      }

      // Fix(BUG-239): propagate exact subprocess exit code.
      // Root cause: std::process::exit(1) was hardcoded; subprocess exit code was discarded.
      // Pitfall: any hardcoded exit(1) after a subprocess wait silently discards the real code.
      // Fix(BUG-247): forward captured stdout to stderr on failure before exiting.
      // Root cause: on non-zero exit, captured stdout was never forwarded; diagnostic output was lost.
      // Pitfall: in print mode stdout is captured — on failure it must be re-emitted to stderr.
      if !output.stdout.is_empty()
      {
        let rendered = if use_summary
        {
          super::summary::render_summary( &output.stdout, cli.summary_fields.as_deref() )
            .unwrap_or_else( || output.stdout.clone() )
        }
        else
        {
          output.stdout.clone()
        };
        if !rendered.is_empty() { eprint!( "{rendered}" ); }
      }
      emit_execution( journal, cli, &output.stdout, &raw_stderr, output.exit_code, fallback_note );
      std::process::exit( output.exit_code );
    }

    // Success path — expect validation, file write, stdout.
    let raw_stdout = output.stdout.clone();
    let out = if cli.strip_fences { strip_fences( &output.stdout ) } else { output.stdout };
    // summary format: intercept JSON output, render key:val header + text body.
    // Falls back to raw output when JSON cannot be parsed.
    let out = if cli.output_style.as_deref().unwrap_or( "summary" ) == "summary"
    {
      super::summary::render_summary( &out, cli.summary_fields.as_deref() ).unwrap_or( out )
    }
    else if cli.json_schema.is_some()
    {
      // Fix(BUG-318): raw mode + --json-schema produced empty stdout because claude returns
      //   an empty "result" field for structured responses; the value lives in "structured_output".
      // Root cause: the raw else-branch passed through stdout unchanged, returning the empty
      //   "result" text instead of extracting "structured_output" from the JSON envelope.
      // Pitfall: only activate when json_schema is present; unconditional extraction would
      //   silently drop output for non-structured responses that have no structured_output field.
      super::summary::extract_structured_output( &out ).unwrap_or( out )
    }
    else
    {
      out
    };
    let out = apply_expect_validation( cli, active, out, journal );
    emit_execution( journal, cli, &raw_stdout, &raw_stderr, 0, fallback_note );
    // Fix(BUG-320): detect session mismatch — warn when claude resumed a different session.
    // Root cause: without UUID comparison, silent session drift goes unnoticed; callers may
    //   believe they are continuing a specific conversation but get a different one instead.
    // Pitfall: non-fatal — emit warning to stderr but exit 0 so callers are not disrupted.
    //   Only fires in print mode (interactive TTY output cannot be reliably parsed for UUID).
    if let Some( expected ) = expected_session_id
    {
      if let Some( actual ) = super::summary::extract_session_id( &raw_stdout )
      {
        if actual != expected.as_str()
        {
          eprintln!(
            "[Runner] warning: session mismatch — expected {expected}, got {actual} (BUG-320 detected)"
          );
        }
      }
    }
    write_output_file( cli.output_file.as_deref(), &out );
    print!( "{out}" );
    return;
  }
}

/// Runs `builder` interactively, watching its output for [`RESUME_REJECTED_MARKER`]; on a
/// one-shot basis, if claude rejects the resume that way, retries with `-c` dropped —
/// mirroring `run_print_mode()`'s BUG-428 fallback for the interactive path.
///
/// Two ways to watch, chosen once per run:
/// - **Real terminal** (stdin and stdout both terminals, no stdin redirect): the pty relay
///   (`relay.rs`) — claude sees a terminal on every stream while every byte it prints, on
///   either stream, passes through `clr`.
/// - **Anything else:** stdin/stdout inherited, stderr tee'd ([`run_stderr_teed`]) — a relay
///   needs a terminal on this end to front, and without one there is no TUI to preserve.
///
/// Fix(BUG-648): `run_interactive()`'s default (no `--timeout`) path ran
/// `builder.execute_interactive()`, which inherits stdin/stdout/stderr directly with no
/// interception point at all — claude's own content-aware resume-rejection surfaced raw to
/// the user's terminal with no recovery, unlike `run_print_mode()`'s captured-output retry.
/// Root cause: BUG-428's fix was scoped to `run_print_mode()` only; `run_interactive()`
/// (the single most common invocation shape — bare `clr`, no flags) was never given an
/// equivalent, leaving the asymmetry this fix closes.
/// Pitfall: the `--timeout > 0` path (`spawn_tty()` below) has the same gap but is out of
/// scope — no concrete report has demonstrated it is hit through that path, which is
/// structurally different enough (non-blocking poll loop, watchdog-kill) to be a separate
/// change.
///
/// Fix(BUG-674): on a real terminal the BUG-648 fallback never fired — interactive claude
/// prints the rejection to stdout, and BUG-648 intercepted only stderr.
/// Root cause: BUG-648 assumed the rejection could land on either stream and chose stderr
/// to leave stdout's TTY untouched; its reproducer's fake `claude` wrote to stderr, so the
/// assumption was never tested against real claude, which prints it to stdout.
/// Pitfall: the marker counts anywhere in the child's output, as in BUG-428's print-mode
/// check — text containing it, followed by a non-zero exit, starts a fresh session once.
fn run_interactive_attempt( builder : &ClaudeCommand ) -> std::io::Result< std::process::ExitStatus >
{
  let relayed = std::io::stdin().is_terminal() && std::io::stdout().is_terminal() && !builder.has_stdin_redirect();
  let keys = relayed.then( super::relay::spawn_key_pump );
  let mut active = builder.clone();
  let mut fallback_fired = false;

  loop
  {
    let ( status, saw_marker ) = if let Some( keys ) = keys.as_ref()
    {
      super::relay::run_relayed( &active, keys, RESUME_REJECTED_MARKER )?
    }
    else
    {
      run_stderr_teed( &active )?
    };

    if !status.success() && !fallback_fired && saw_marker
    {
      eprintln!(
        "clr: prior session was not resumable (claude rejected: \"{RESUME_REJECTED_MARKER}\") — starting a new session instead"
      );
      active = active.with_continue_conversation( false );
      fallback_fired = true;
      continue;
    }

    return Ok( status );
  }
}

/// One interactive attempt with stdin/stdout inherited and stderr tee'd live to the real
/// stderr, returning the exit status and whether stderr carried [`RESUME_REJECTED_MARKER`].
fn run_stderr_teed( builder : &ClaudeCommand ) -> std::io::Result< ( std::process::ExitStatus, bool ) >
{
  use std::io::{ BufRead, BufReader, Write };

  let mut child = builder.spawn_tty_stderr_piped()?;
  let stderr = child.stderr.take().expect( "stderr is piped by spawn_tty_stderr_piped" );

  let ( tx, rx ) = std::sync::mpsc::channel();
  let tee = std::thread::spawn( move ||
  {
    let mut saw_marker = false;
    let reader = BufReader::new( stderr );
    let mut err = std::io::stderr();
    for line in reader.lines()
    {
      let Ok( line ) = line else { break; };
      if line.contains( RESUME_REJECTED_MARKER )
      {
        saw_marker = true;
      }
      let _ = writeln!( err, "{line}" );
    }
    let _ = tx.send( saw_marker );
  } );

  let status = child.wait()?;
  let saw_marker = rx.recv().unwrap_or( false );
  let _ = tee.join();
  Ok( ( status, saw_marker ) )
}

/// Execute in interactive mode (TTY passthrough) with optional timeout.
///
/// When `timeout_secs == 0`, runs [`run_interactive_attempt`] — the resume-rejection
/// fallback path (BUG-648, BUG-674).
/// When `timeout_secs > 0`, uses `spawn_tty()` + `try_wait()` polling so the
/// subprocess can be killed after the deadline while still using the TTY.
/// Default absent `--timeout`: unlimited (`0`) for a genuine TTY session;
/// `DEFAULT_PRINT_TIMEOUT_SECS` for non-TTY stdin (BUG-425) — itself 0 since
/// TSK-503, so both branches are unlimited in production and the split only
/// matters for the `_CLR_DEFAULT_TIMEOUT` test hook (TTY stays exempt from it).
pub( super ) fn run_interactive(
  builder : &ClaudeCommand,
  cli     : &CliArgs,
  journal : Option< &JournalWriter >,
)
{
  // Fix(BUG-425): the non-TTY branch resolves through default_print_timeout() while a
  //   genuine TTY session hardcodes 0 — with DEFAULT_PRINT_TIMEOUT_SECS at 0 (TSK-503)
  //   both are unlimited in production, but the split is retained: the _CLR_DEFAULT_TIMEOUT
  //   test hook can arm the non-TTY branch, and a TTY session must stay exempt from it.
  // Root cause: unwrap_or( 0 ) was unconditional — explicit --interactive paired with
  //   non-TTY stdin (piped/redirected) reaches this function with no attended terminal,
  //   reproducing BUG-425's original unbounded-hang risk one level deeper than the
  //   mode-selection fix reaches. TSK-503 later retired the production bound as a
  //   deliberate tradeoff: long agentic sessions outrank stall protection, and callers
  //   wanting a bound express --timeout/CLR_TIMEOUT (watchdog.sh probes already do).
  // Pitfall: an explicit --timeout value always wins via unwrap_or_else's fallback-only
  //   scope; never collapse the TTY/non-TTY split even while both default to 0.
  let is_tty = std::io::stdin().is_terminal();
  let timeout_secs = cli.timeout.unwrap_or_else( || if is_tty { 0 } else { default_print_timeout() } );
  let started = std::time::Instant::now();
  let elapsed_ms = || u64::try_from( started.elapsed().as_millis() ).unwrap_or( u64::MAX );

  if timeout_secs == 0
  {
    // Fix(BUG-240): always emit fatal spawn errors regardless of verbosity.
    // Root cause: Err(e) branch was inside `if verbosity.shows_errors()`; verbosity 0 swallowed errors.
    // Pitfall: verbosity gates diagnostics only — never fatal errors.
    // Fix(BUG-242): use signal_exit_code() for interactive signal propagation.
    // Root cause: status.code().unwrap_or(1) collapsed SIGTERM (143) and SIGKILL (137) to 1.
    // Pitfall: on Unix code() returns None for signal-killed processes; always use signal_exit_code().
    // Fix(BUG-648): run_interactive_attempt() replaces a bare execute_interactive() call —
    //   see that function's own doc comment for the resume-rejection fallback it adds.
    let status = match run_interactive_attempt( builder )
    {
      Ok( s )  => s,
      Err( e ) => { eprintln!( "Error: [Runner] {e}" ); std::process::exit( 1 ); }
    };
    let code = signal_exit_code( &status );
    emit_interactive( journal, cli, code, elapsed_ms() );
    if !status.success()
    {
      std::process::exit( code );
    }
    return;
  }

  // Timeout path: spawn with inherited TTY stdio and poll, mirroring execute_print_attempt.
  let mut child = match builder.spawn_tty()
  {
    Ok( c )  => c,
    Err( e ) => { eprintln!( "Error: {}", spawn_error_msg( &e ) ); std::process::exit( 1 ); }
  };

  let deadline = std::time::Instant::now()
    + core::time::Duration::from_secs( u64::from( timeout_secs ) );

  loop
  {
    match child.try_wait()
    {
      Ok( Some( status ) ) =>
      {
        let code = signal_exit_code( &status );
        emit_interactive( journal, cli, code, elapsed_ms() );
        if !status.success()
        {
          std::process::exit( code );
        }
        return;
      }
      Ok( None ) =>
      {
        if check_timeout( &mut child, deadline )
        {
          emit_timeout( journal, cli, timeout_secs );
          eprintln!( "Error: timeout after {timeout_secs}s" );
          std::process::exit( 4 );
        }
      }
      Err( e ) => { eprintln!( "Error: {e}" ); std::process::exit( 1 ); }
    }
  }
}
