//! `.ps` and `.ps.kill` — list and terminate Claude Code processes.

use unilang::data::{ ErrorCode, ErrorData, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang::semantic::VerifiedCommand;
use unilang::types::Value;

use crate::output::{ OutputFormat, OutputOptions, json_escape, trim_trailing_whitespace };
use claude_runner_core::process::{ ProcessInfo, find_claude_processes, send_sigkill, send_sigterm };
use claude_runner_core::ps_table::{ render_ps_table, render_active_sessions_table, PsTableOptions };
use claude_runner_core::OutputFormat as CoreOutputFormat;

/// `.ps` — list all running Claude Code processes.
///
/// # Errors
///
/// Returns `Err` if `format::` has an unrecognised value, or if `v::` is
/// outside the valid `0..=2` range.
// Registered as a boxed unilang CommandRoutine (Box< dyn Fn >) — every call goes through
// dynamic dispatch, so #[ inline ] could never apply at the call site.
#[ allow( clippy::missing_inline_in_public_items ) ]
pub fn ps_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let opts = OutputOptions::from_cmd( &cmd )?;
  if opts.verbosity > 2
  {
    return Err( ErrorData::new( ErrorCode::ValidationRuleFailed,
      format!( "v:: must be 0, 1, or 2, got {}", opts.verbosity ) ) );
  }
  let procs = find_claude_processes();

  let content = match opts.format
  {
    OutputFormat::Json =>
    {
      if procs.is_empty()
      {
        "{\"processes\":[]}\n".to_string()
      }
      else
      {
        let entries : Vec< String > = procs.iter().map( | p |
        {
          let cwd = json_escape( &p.cwd.to_string_lossy() );
          format!( "  {{\"pid\":{},\"cwd\":\"{cwd}\"}}", p.pid )
        } ).collect();
        format!( "{{\"processes\":[\n{}\n]}}\n", entries.join( ",\n" ) )
      }
    }
    OutputFormat::Text =>
    {
      // Task 463: table rendering delegated to claude_runner_core::ps_table,
      // which knows nothing about CLI-specific trailing-newline conventions —
      // normalize exactly one trailing newline here, at the CLI output layer.
      // v::0 keeps the compact 3-column table; v::1+ renders the same rich
      // "Active Sessions" table `clr ps` uses, so both CLIs render sessions
      // identically (elapsed/CPU/RAM/state/flags/task columns).
      let rendered = if opts.verbosity == 0
      {
        render_ps_table( &procs, CoreOutputFormat::Text, opts.verbosity )
      }
      else
      {
        match render_active_sessions_table( &procs, &PsTableOptions::default() )
        {
          Some( ( table, Some( legend ) ) ) => format!( "{table}\n\n{legend}" ),
          Some( ( table, None ) ) => table,
          None => "No active Claude Code sessions.".to_string(),
        }
      };
      let mut content = trim_trailing_whitespace( &rendered );
      if !content.ends_with( '\n' ) { content.push( '\n' ); }
      content
    }
  };

  Ok( OutputData::new( content, "text" ) )
}

/// Deliver SIGTERM+SIGKILL (with 2 s wait) or bare SIGKILL to a process list.
///
/// Called only from `ps_kill_routine` (`.ps.kill` explicit user command).
/// MUST NOT be called from guard routines, install routines, or any scheduled path.
///
/// `force == true` → immediate SIGKILL; `force == false` → SIGTERM first, then
/// SIGKILL any survivors after a 2-second grace period. Either way, only PIDs in
/// `procs` are ever signalled — a bystander this call was never asked to touch
/// is never signalled, regardless of what else is running.
// Fix(BUG-625): scope the post-grace-period SIGKILL to `procs` (the PIDs this
//   call was actually asked to kill), not every Claude Code process found by a
//   fresh, unfiltered `find_claude_processes()` rescan.
// Root cause: the non-force branch's SIGKILL step used the rescan's full result
//   directly as the kill list. For a `pid::`-targeted kill, `procs` names one PID,
//   but the rescan returns every running Claude Code process on the machine —
//   including unrelated bystanders, and any brand-new process that started during
//   the 2s grace window and so never received SIGTERM at all — and all of them
//   were SIGKILL'd.
// Pitfall: don't swap the rescan for a different unfiltered scan — intersect its
//   result with `procs`' own PIDs, the set this call was actually asked to kill.
//
// Fix(BUG-626): a mop-up SIGKILL failure (this step only) is no longer reported
//   as a command failure.
// Root cause: this step's only job is finishing off stragglers that didn't
//   respond to SIGTERM within the grace period — by far the most common reason
//   it fails is that the target already exited FROM that SIGTERM, which is
//   success, not error. `send_sigkill` shells out to the real `kill` binary via
//   `claude_core::process::run_kill`, which reports only a generic exit-status
//   failure with no captured stderr — "no such process" is indistinguishable
//   from a genuine permission/other error at this call's own level — so this
//   overwhelmingly-benign, expected outcome was surfaced as a hard
//   `InternalError`, despite a stale doc comment above `ps_kill_routine`
//   (originally written for `Fix(BUG-007)`) claiming an ESRCH-shaped race was
//   already filtered out.
// Pitfall: this does NOT relax the PRIMARY SIGTERM/SIGKILL attempt above (the
//   one against a directly user-named target) — that one stays a hard error per
//   `Fix(BUG-007)`'s own intent (don't silently swallow a real EPERM/other
//   failure on the single signal the user explicitly asked for). Only the
//   secondary mop-up attempt, whose entire purpose is tolerating "might already
//   be gone," is relaxed. Don't try to detect "no such process" specifically
//   from `kill`'s exit status/stderr text instead — that's locale/coreutils-
//   version-fragile and would require changing `claude_core::process::run_kill`
//   (shared by other crates), out of this fix's scope.
fn send_kill_signals( procs : &[ ProcessInfo ], force : bool ) -> Result< (), ErrorData >
{
  if force
  {
    let mut failures = Vec::new();
    for p in procs
    {
      if let Err( e ) = send_sigkill( p.pid ) { failures.push( format!( "PID {}: {e}", p.pid ) ); }
    }
    if !failures.is_empty()
    {
      return Err( ErrorData::new( ErrorCode::InternalError, format!( "SIGKILL failed: {}", failures.join( ", " ) ) ) );
    }
  }
  else
  {
    let mut failures = Vec::new();
    for p in procs
    {
      if let Err( e ) = send_sigterm( p.pid ) { failures.push( format!( "PID {}: {e}", p.pid ) ); }
    }
    if !failures.is_empty()
    {
      return Err( ErrorData::new( ErrorCode::InternalError, format!( "SIGTERM failed: {}", failures.join( ", " ) ) ) );
    }
    std::thread::sleep( core::time::Duration::from_secs( 2 ) );
    // Fix(BUG-625) + Fix(BUG-626): mop up only `procs` ∩ `survivors`, and never
    // let this step's own outcome fail the command — see the two doc comments
    // above this function for why.
    let survivors : std::collections::HashSet< u32 > = find_claude_processes().into_iter().map( | p | p.pid ).collect();
    for p in procs
    {
      if survivors.contains( &p.pid )
      {
        _ = send_sigkill( p.pid );
      }
    }
  }
  Ok( () )
}

/// Parse and validate the optional `pid::` argument for `.ps.kill`.
///
/// Returns `Ok(None)` when `pid::` is absent (bulk-kill mode targeting every
/// running Claude Code process). Returns `Err(ValidationRuleFailed)` when
/// `pid::` is present but not a positive integer that fits in a process id.
fn parse_pid_filter( cmd : &VerifiedCommand ) -> Result< Option< u32 >, ErrorData >
{
  match cmd.arguments.get( "pid" )
  {
    Some( Value::Integer( n ) ) =>
    {
      if *n <= 0
      {
        return Err( ErrorData::new( ErrorCode::ValidationRuleFailed,
          format!( "pid:: must be a positive integer, got {n}" ) ) );
      }
      u32::try_from( *n )
      .map( Some )
      .map_err( | _ | ErrorData::new( ErrorCode::ValidationRuleFailed,
        format!( "pid:: value {n} is out of range for a process id" ) ) )
    }
    _ => Ok( None ),
  }
}

/// `.ps.kill` — terminate all Claude Code processes, or a single process when
/// `pid::` is given.
///
/// Handler for explicit user command `.ps.kill`. Never invoke from automatic paths.
///
/// # Errors
///
/// Returns `Err(ValidationRuleFailed)` if `pid::` is not a positive integer or
/// does not match any running Claude Code process.
/// Returns `Err(InternalError)` if signal delivery fails or processes survive.
///
/// Fix(BUG-007): signal delivery results were discarded via the
///   `let _ = …` pattern on `send_sigterm`/`send_sigkill`, so EPERM and other
///   errors were silently swallowed — surviving processes only surfaced via the
///   trailing `remaining > 0` check; stale-list errors were completely invisible.
/// Root cause: discarding the `Result` from signal functions hides every error
///   that does not manifest as a surviving process in the follow-up scan.
/// Pitfall: ESRCH ("no such process") is a benign race — the process already
///   exited. This comment originally claimed ESRCH was "filtered from the final
///   report," but no such filtering was ever implemented (`BUG-626`) — see
///   `send_kill_signals`' own `Fix(BUG-626)` comment for how this is actually
///   handled (the post-grace-period mop-up SIGKILL's own outcome no longer
///   fails the command — that step's job is finishing off stragglers, and
///   "already gone" is its expected common case, not an error).
// Registered as a boxed unilang CommandRoutine (Box< dyn Fn >) — every call goes through
// dynamic dispatch, so #[ inline ] could never apply at the call site.
#[ allow( clippy::missing_inline_in_public_items ) ]
pub fn ps_kill_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let opts       = OutputOptions::from_cmd( &cmd )?;
  let pid_filter = parse_pid_filter( &cmd )?;
  let all_procs  = find_claude_processes();

  let procs = match pid_filter
  {
    Some( target ) =>
    {
      let matched : Vec< ProcessInfo > = all_procs.into_iter().filter( | p | p.pid == target ).collect();
      if matched.is_empty()
      {
        return Err( ErrorData::new( ErrorCode::ValidationRuleFailed,
          format!( "no running Claude Code process with pid {target}" ) ) );
      }
      matched
    }
    None => all_procs,
  };

  if procs.is_empty()
  {
    let content = match opts.format
    {
      OutputFormat::Json => "{\"killed\":0}\n".to_string(),
      // v::0 = bare count; v::1+ = labeled message.
      OutputFormat::Text =>
      {
        if opts.verbosity == 0 { "0\n".to_string() } else { "no active processes\n".to_string() }
      }
    };
    return Ok( OutputData::new( content, "text" ) );
  }

  if super::is_dry( &cmd )
  {
    let signal = if super::is_force( &cmd ) { "SIGKILL" } else { "SIGTERM" };
    let pids : Vec< String > = procs.iter().map( | p | p.pid.to_string() ).collect();
    let content = match opts.format
    {
      OutputFormat::Json =>
      {
        format!( "{{\"dry_run\":true,\"signal\":\"{signal}\",\"pids\":[{}]}}\n", pids.join( "," ) )
      }
      OutputFormat::Text =>
      {
        if opts.verbosity == 0
        {
          // v::0: bare PID list only.
          format!( "{}\n", pids.join( "\n" ) )
        }
        else
        {
          let lines : Vec< String > = procs.iter()
          .map( | p | format!( "[dry-run] would send {signal} to PID {}", p.pid ) )
          .collect();
          format!( "{}\n", lines.join( "\n" ) )
        }
      }
    };
    return Ok( OutputData::new( content, "text" ) );
  }

  let count = procs.len();

  send_kill_signals( &procs, super::is_force( &cmd ) )?;

  std::thread::sleep( core::time::Duration::from_millis( 500 ) );
  // Targeted kill: only the requested pid must be gone — unrelated Claude
  // processes left running are expected, not a failure. Bulk kill: every
  // process must be gone.
  let remaining = match pid_filter
  {
    Some( target ) => usize::from( find_claude_processes().iter().any( | p | p.pid == target ) ),
    None            => find_claude_processes().len(),
  };
  if remaining > 0
  {
    return Err( ErrorData::new(
      ErrorCode::InternalError,
      format!( "killed {count} process(es) but {remaining} could not be terminated" ),
    ) );
  }

  let content = match opts.format
  {
    OutputFormat::Json => format!( "{{\"killed\":{count}}}\n" ),
    // v::0 = bare count; v::1+ = labeled message.
    OutputFormat::Text =>
    {
      if opts.verbosity == 0
      {
        format!( "{count}\n" )
      }
      else
      {
        format!( "killed {count} process(es)\n" )
      }
    }
  };
  Ok( OutputData::new( content, "text" ) )
}
