//! Mutation-dispatch helper shared by `.accounts` and `.usage`.
//!
//! Extracted from `api.rs` to keep `usage_routine` under the 500-line ceiling.
//! All mutation-only params (`assignee::`, `owner::`, and their `REMOVED_TOGGLE`
//! predecessors) are handled here; the caller falls through on `Ok(None)`.
//!
//! Fix(unify-accounts-usage-mutation): this module was `.usage`-only, hardcoding
//!   the literal `"usage"` view-name string passed to every `owner_dispatch::*`
//!   call. `commands/accounts.rs`'s `accounts_routine()` carried a hand-duplicated
//!   copy of this exact logic (`REMOVED_TOGGLE` checks, `assignee::` sentinel
//!   expansion, `owner::` batch/named dispatch, `lock::`/`reserve::` dispatch) with
//!   only the literal `"accounts"` string differing.
// Root cause: the two view commands were given independent, hand-written mutation
//   blocks instead of one shared function from the start — any future fix to this
//   logic (e.g. BUG-630) had to be applied twice to land on both commands.
// Pitfall: do not reintroduce a second copy of this dispatch table under any
//   name — `view_name()` below is what makes one copy correct for both commands;
//   a caller-supplied name defeats that by letting the two call sites drift again.
use unilang::data::{ ErrorCode, ErrorData, OutputData };
use unilang::semantic::VerifiedCommand;
use unilang::types::Value;
use crate::commands::cmd_args::{ is_dry, resolve_account_name };

// ── Private helpers ────────────────────────────────────────────────────────────

/// The view-command name used in dispatch messages, derived from the actual
/// command that was invoked rather than hardcoded by the caller.
///
/// `.accounts` and `.usage` are the only two registered commands whose routine
/// ever reaches this module (`src/commands/accounts.rs`'s `accounts_view_routine`
/// branches to each); any other name falls back to `"usage"` rather than
/// panicking, since a wrong label in a message is recoverable and a panic is not.
#[ inline ]
fn view_name( cmd : &VerifiedCommand ) -> &'static str
{
  if cmd.definition.name().to_string() == ".accounts" { "accounts" } else { "usage" }
}

/// Inner body of the `assignee::` dispatch — sentinel expansion done by caller.
///
/// `av` is the sanitised, sentinel-expanded `USER@MACHINE` string.
// Fix(BUG-630): delegate to the shared `owner_dispatch::assignee_dispatch`, used
//   identically by `.accounts` — see that function's own Fix(BUG-630) doc comment.
fn dispatch_assignee_param(
  av               : String,
  cmd              : &VerifiedCommand,
  trace            : bool,
  credential_store : &std::path::Path,
) -> Result< Option< OutputData >, ErrorData >
{
  let raw_name = match cmd.arguments.get( "name" )
  {
    Some( Value::String( s ) ) => s.clone(),
    _ => String::new(),
  };
  let force = crate::output::parse_int_flag( cmd, "force", 0 )? != 0;
  crate::owner_dispatch::assignee_dispatch(
    trace, force, is_dry( cmd ), &av, &raw_name, credential_store, view_name( cmd ),
  ).map( Some )
}

// ── Public interface ───────────────────────────────────────────────────────────

/// Handle all mutation-only params shared by `.accounts` and `.usage`.
///
/// Returns:
/// - `Ok( Some( output ) )` — mutation completed; caller must return immediately.
/// - `Ok( None )` — no mutation param present; caller continues normally.
/// - `Err( e )` — validation or I/O error; caller propagates.
pub( crate ) fn handle_mutation_dispatch(
  cmd              : &VerifiedCommand,
  trace            : bool,
  force            : bool,
  credential_store : &std::path::Path,
) -> Result< Option< OutputData >, ErrorData >
{
  // REMOVED_TOGGLE checks: assign, unclaim, for, active → migration messages (Feature 064/065).
  if cmd.arguments.contains_key( "assign" )
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      "assign:: REMOVED — use assignee::USER@MACHINE name::X (or assignee::0 name::X for current machine)".to_string(),
    ) );
  }
  if cmd.arguments.contains_key( "unclaim" )
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      "unclaim:: REMOVED — use owner::0 name::X instead (or owner::0 alone to batch-clear)".to_string(),
    ) );
  }
  if cmd.arguments.contains_key( "for" )
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      "for:: REMOVED — use assignee::USER@MACHINE name::X (or assignee::0 name::X for current machine)".to_string(),
    ) );
  }
  if cmd.arguments.contains_key( "active" )
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      "active:: REMOVED — use assignee::USER@MACHINE name::X (or assignee::0 name::X for current machine)".to_string(),
    ) );
  }

  if cmd.arguments.contains_key( "assignee" )
  {
    return dispatch_assignee( cmd, trace, credential_store );
  }

  // owner:: param — explicit ownership assignment/release (Feature 063 + 064).
  let owner_value = match cmd.arguments.get( "owner" )
  {
    Some( Value::String( s ) ) if !s.is_empty() => Some( s.clone() ),
    Some( Value::String( _ ) ) =>
      return Err( ErrorData::new( ErrorCode::ArgumentTypeMismatch,
        "owner:: value must be non-empty — use owner::0 to clear ownership".into() ) ),
    _ => None,
  };

  if let Some( ref ov ) = owner_value
  {
    return dispatch_owner( cmd, trace, force, credential_store, ov );
  }

  // lock:: / reserve:: — ungated boolean field dispatch (Feature 070 AC-02).
  for ( param_name, writer ) in
  [
    ( "lock",    claude_profile_core::account::write_claim_lock as fn( &str, &std::path::Path, bool ) -> Result< (), std::io::Error > ),
    ( "reserve", claude_profile_core::account::write_reserve    as fn( &str, &std::path::Path, bool ) -> Result< (), std::io::Error > ),
  ]
  {
    if let Some( Value::String( v ) ) = cmd.arguments.get( param_name )
    {
      return dispatch_bool_field( cmd, trace, credential_store, param_name, v == "1", writer ).map( Some );
    }
  }

  Ok( None )
}

// ── assignee:: dispatch (Feature 065) ────────────────────────────────────────

// Dispatch table over the assignee:: argument forms — one branch each, flat by design.
#[ allow( clippy::too_many_lines ) ]
fn dispatch_assignee(
  cmd              : &VerifiedCommand,
  trace            : bool,
  credential_store : &std::path::Path,
) -> Result< Option< OutputData >, ErrorData >
{
  if let Some( Value::String( av ) ) = cmd.arguments.get( "assignee" )
  {
    // Sentinel "0" expands to current machine identity ($USER@$HOSTNAME).
    let av = if av == "0" { claude_profile_core::account::current_identity() } else { av.clone() };
    return dispatch_assignee_param( av, cmd, trace, credential_store );
  }

  Ok( None )
}

// ── owner:: dispatch (Feature 063 + 064) ──────────────────────────────────────

fn dispatch_owner(
  cmd              : &VerifiedCommand,
  trace            : bool,
  force            : bool,
  credential_store : &std::path::Path,
  ov               : &str,
) -> Result< Option< OutputData >, ErrorData >
{
  let is_sentinel = ov == "0";
  let is_dry_run  = is_dry( cmd );

  let raw_name = match cmd.arguments.get( "name" )
  {
    Some( Value::String( s ) ) => s.clone(),
    _ => String::new(),
  };
  let name_arg = if raw_name.is_empty() || raw_name.contains( ',' )
  {
    // Comma-list — defer per-component resolution to dispatch below.
    raw_name.clone()
  }
  else
  {
    resolve_account_name( &raw_name, credential_store )?
  };

  if raw_name.is_empty()
  {
    if !is_sentinel
    {
      return Err( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        "owner::USER@MACHINE requires name:: to specify the target account".to_string(),
      ) );
    }
    let all_accounts = crate::account::list( credential_store )
      .map_err( |e| ErrorData::new(
        ErrorCode::InternalError,
        format!( "cannot read credential store: {e}" ),
      ) )?;
    return crate::owner_dispatch::owner_batch_clear( trace, force, is_dry_run, &all_accounts, credential_store, view_name( cmd ) ).map( Some );
  }

  crate::owner_dispatch::owner_named_dispatch( trace, force, is_dry_run, is_sentinel, ov, &raw_name, &name_arg, credential_store, view_name( cmd ) ).map( Some )
}

// ── lock:: / reserve:: dispatch (Feature 070) ─────────────────────────────────

fn dispatch_bool_field(
  cmd              : &VerifiedCommand,
  trace            : bool,
  credential_store : &std::path::Path,
  field_name       : &str,
  value            : bool,
  writer           : fn( &str, &std::path::Path, bool ) -> Result< (), std::io::Error >,
) -> Result< OutputData, ErrorData >
{
  let is_dry_run = is_dry( cmd );

  let raw_name = match cmd.arguments.get( "name" )
  {
    Some( Value::String( s ) ) => s.clone(),
    _ => String::new(),
  };
  let name_arg = if raw_name.is_empty() || raw_name.contains( ',' )
  {
    raw_name.clone()
  }
  else
  {
    resolve_account_name( &raw_name, credential_store )?
  };

  if raw_name.is_empty()
  {
    let all_accounts = crate::account::list( credential_store )
      .map_err( |e| ErrorData::new(
        ErrorCode::InternalError,
        format!( "cannot read credential store: {e}" ),
      ) )?;
    return crate::owner_dispatch::bool_field_batch_set( trace, is_dry_run, value, &all_accounts, credential_store, view_name( cmd ), field_name, writer );
  }

  crate::owner_dispatch::bool_field_named_dispatch( trace, is_dry_run, value, &raw_name, &name_arg, credential_store, view_name( cmd ), field_name, writer )
}
