//! `.account.relogin` command handler.

use unilang::data::{ ErrorCode, ErrorData, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang::semantic::VerifiedCommand;
use unilang::types::Value;
use super::cmd_args::{ is_dry, io_err_to_error_data, resolve_account_name };
use super::cmd_context::{ require_claude_paths, require_credential_store };
use claude_profile_core::account::trace_ts;

/// `.account.relogin` — force browser re-authentication for a named account with dead refreshToken.
///
/// Switches to the named account, spawns `claude` with inherited TTY so the user can
/// complete browser login, then saves the refreshed credentials back into the account store
/// and restores the original active account.
///
/// A `backend: redirect` account is refused up front (BUG-556): its credential is a static
/// API key, so there is no OAuth session to re-authenticate — rotate the key via
/// `.account.save backend::redirect api_key::<new-key>` instead.
///
/// # Errors
///
/// - Exit 1: `name::` value is empty or contains invalid characters; ownership violation;
///   the named account has `backend: redirect`; or the browser login completed as a
///   different account than `name` (BUG-606) — the stored credentials are left untouched.
/// - Exit 2: `name::` omitted and no active account; account not found; HOME unset;
///   `claude` binary cannot be spawned; or save fails.
/// - Exit 3 (via `process::exit`): `claude` exited without updating `~/.claude/.credentials.json`
///   (login abandoned or timed out).
// Fix(BUG-616): this handler couldn't be reached by clippy at all until the
//   sibling serde_json dependency-scoping defect was fixed, which is when
//   this pre-existing 113/100-line finding first surfaced.
// Root cause: a sequential, multi-step CLI handler (validate -> switch ->
//   spawn -> verify identity -> save -> restore) genuinely needs this many
//   lines; every sibling handler in this directory carries the same allow.
// Pitfall: don't split this into helpers just to dodge the line count — the
//   steps share too much local state (name, paths, credential_store,
//   original_active) for a split to avoid an equally-awkward parameter bundle.
#[ inline ]
#[ allow( clippy::too_many_lines ) ]
pub fn account_relogin_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let trace            = crate::output::parse_int_flag( &cmd, "trace", 0 )? != 0;
  let paths            = require_claude_paths()?;
  let credential_store = require_credential_store()?;
  if trace { eprintln!( "{}account.relogin  store: {}", trace_ts(), credential_store.display() ) }
  let raw_name         = match cmd.arguments.get( "name" )
  {
    Some( Value::String( s ) ) if !s.is_empty() => s.clone(),
    Some( Value::String( _ ) )                  =>
      return Err( ErrorData::new(
        ErrorCode::ArgumentMissing,
        "name:: value cannot be empty".to_string(),
      ) ),
    _ =>
      std::fs::read_to_string( credential_store.join( crate::account::active_marker_filename() ) )
        .ok()
        .map( | s | s.trim().to_string() )
        .filter( | s | !s.is_empty() )
        .ok_or_else( || ErrorData::new(
          ErrorCode::InternalError,
          "name:: omitted and no active account — set an active account via .account.use or pass name:: explicitly".to_string(),
        ) )?,
  };
  let name             = resolve_account_name( &raw_name, &credential_store )?;
  crate::account::check_switch_preconditions( &name, &credential_store )
    .map_err( |e| io_err_to_error_data( &e, "account relogin" ) )?;

  // G7: Ownership guard — non-owned accounts cannot be re-authenticated from this machine.
  // Runs before dry::1 so that dry-run still exits 1 on ownership violation.
  // force::1 bypasses the guard (Feature 036 AC-20).
  let force = crate::output::parse_int_flag( &cmd, "force", 0 )? != 0;
  let owner = crate::account::read_owner( &credential_store, &name );
  if !force && !crate::account::is_owned( &owner )
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      format!( "ownership violation: this account is owned by {owner}" ),
    ) );
  }

  // Must precede both switch_account() and the dry::1 check below — see refuse_if_redirect.
  refuse_if_redirect( &name, &credential_store, trace )?;

  // Snapshot original active — best-effort; None when marker absent.
  let original_active = std::fs::read_to_string( credential_store.join( crate::account::active_marker_filename() ) )
    .ok()
    .map( | s | s.trim().to_string() )
    .filter( | s | !s.is_empty() );

  if is_dry( &cmd )
  {
    return Ok( OutputData::new(
      format!( "[dry-run] would re-authenticate '{name}' via browser login\n" ),
      "text",
    ) );
  }

  // Make the named account the live session so `claude` picks up its refreshToken.
  crate::account::switch_account( &name, &credential_store, &paths )
    .map_err( |e| io_err_to_error_data( &e, "account relogin: switch" ) )?;

  // Snapshot credentials content before spawning.
  let creds_path   = paths.credentials_file();
  let before_creds = std::fs::read_to_string( &creds_path ).unwrap_or_default();

  // Spawn `claude` with inherited TTY — NOT run_isolated — so the user sees the browser login flow.
  // Delegates to claude_runner_core::ClaudeCommand::execute_interactive() to respect the Single
  // Execution Point Rule: all process spawning goes through claude_runner_core.
  let spawn_result = claude_runner_core::ClaudeCommand::new()
    .execute_interactive();

  if let Err( e ) = spawn_result
  {
    // Restore original before returning — switch already happened above.
    if let Some( original ) = &original_active
    {
      if original != &name
      {
        let _ = crate::account::switch_account( original, &credential_store, &paths );
      }
    }
    return Err( ErrorData::new(
      ErrorCode::InternalError,
      format!( "cannot spawn claude: {e}" ),
    ) );
  }

  // Detect whether credentials were refreshed by comparing file content.
  let after_creds = std::fs::read_to_string( &creds_path ).unwrap_or_default();
  let updated     = after_creds != before_creds;

  if updated
  {
    // Fix(BUG-606): verify the browser session that just completed actually belongs to
    //   `name` before persisting it — "the file changed" only proves a login happened, never
    //   which account it was for.
    // Root cause: `updated` (content-diff) was the only gate before save(); BUG-582's
    //   slots_holding_session guard inside save() only refuses a session already filed under
    //   another stored name, and a brand-new browser login — which is what every relogin,
    //   correct or mistaken, produces — always has zero existing holders and sails through.
    // Pitfall: checking identity *inside* save() instead of here would wrongly reject
    //   .account.save's own legitimate first-time bootstrap of a brand-new name, whose whole
    //   point is accepting a live session under a name it doesn't match yet; the check only
    //   belongs here, where re-authenticating an *existing* named account is the entire intent.
    refuse_if_wrong_identity( &name, &paths, &credential_store, original_active.as_deref() )?;

    // Persist the refreshed credentials into the account store.
    // Pass owner: None — preserve existing owner field unchanged (background save).
    crate::account::save(
      &name, &credential_store, &paths, true, None, None, None, None,
      crate::account::AccountBackend::Anthropic, None, None, None,
    )
      .map_err( |e| io_err_to_error_data( &e, "account relogin: save" ) )?;
  }

  // Restore the original active account (best-effort — failure is non-fatal).
  if let Some( original ) = &original_active
  {
    if original != &name
    {
      let _ = crate::account::switch_account( original, &credential_store, &paths );
    }
  }

  if !updated
  {
    // Fix(BUG-183): bare exit(3) produced no user-visible output.
    // Root cause: all other paths return OutputData, but this branch bypassed the dispatcher.
    // Pitfall: process::exit bypasses return-based output — always add eprintln before it.
    eprintln!( "relogin abandoned \u{2014} credentials unchanged for '{name}'" );
    std::process::exit( 3 );
  }

  Ok( OutputData::new( format!( "re-authenticated '{name}' — credentials saved\n" ), "text" ) )
}

// Refuse a relogin aimed at a stored `backend: redirect` account.
//
// Fix(BUG-556): a redirect account has no Anthropic OAuth session to re-authenticate —
//   refuse before switching, never after.
// Root cause: the post-login save in account_relogin_routine hardcodes
//   AccountBackend::Anthropic, and account::save() branches on the *passed* backend without
//   ever consulting the stored record — so it stamps `backend: "anthropic"` (store.rs:317)
//   and overwrites {name}.credentials.json with the live OAuth session, replacing the
//   static key.
// Pitfall: the damage here is NOT AC-15's delete-and-rewrite, despite sharing a root cause
//   with BUG-549. That deletion lives in the command layer (account_ops.rs's remove_file),
//   which relogin never executes; save() itself read-merges {name}.json (store.rs:308-312).
//   base_url/redirect_model/inference_provider/claim_lock therefore SURVIVE — leaving an
//   account labelled `anthropic` that still carries redirect routing fields and now holds a
//   foreign OAuth session. A self-inconsistent record, not a cleanly destroyed one, which is
//   the harder failure to spot: nothing looks missing.
// Pitfall: guarding the save() call alone is too late — switch_account() has already made the
//   redirect account live and the operator has already sat through a browser login for
//   nothing. The refusal has to precede the switch, and precede dry::1 too (same ordering
//   rationale as the ownership guard), so a dry-run reports the refusal instead of
//   "would re-authenticate". Callers must keep this call above both.
fn refuse_if_redirect( name : &str, credential_store : &std::path::Path, trace : bool ) -> Result< (), ErrorData >
{
  let stored_backend = crate::account::parse_string_field(
    &std::fs::read_to_string( credential_store.join( format!( "{name}.json" ) ) ).unwrap_or_default(),
    "backend",
  )
    .unwrap_or_default();
  if stored_backend != "redirect" { return Ok( () ) }
  if trace { eprintln!( "{}account.relogin  refused (reason: redirect backend — static credentials, no OAuth session)", trace_ts() ) }
  Err( ErrorData::new(
    ErrorCode::ArgumentTypeMismatch,
    format!(
      "'{name}' is a redirect account (static credentials) — there is no OAuth session to \
       re-authenticate; rotate its key with `.account.save name::{name} backend::redirect \
       api_key::<new-key>`"
    ),
  ) )
}

// Refuse to persist a just-completed browser login unless it authenticated as `name`.
//
// Fix(BUG-606): "the credentials file changed" only proves a login happened, never which
//   account it was for — this closes that gap by comparing the live session's own identity
//   against the caller's target name before the save() call that would otherwise follow.
// Root cause: see the call site's own comment in `account_relogin_routine` — `updated`
//   (content-diff) was the only prior gate, and BUG-582's existing holder-based guard inside
//   save() cannot catch a brand-new login, which always has zero existing holders.
// Pitfall: extracted from `account_relogin_routine` to keep it under the 100-line clippy
//   limit (BUG-606 pushed it to 110) — matches this file's existing `refuse_if_redirect`
//   pattern, a refusal check factored out of the main routine and called via `?`.
fn refuse_if_wrong_identity(
  name : &str,
  paths : &crate::ClaudePaths,
  credential_store : &std::path::Path,
  original_active : Option< &str >,
) -> Result< (), ErrorData >
{
  let live_email   = crate::account::live_oauth_email( paths );
  let live_is_name = live_email.as_deref().is_some_and( | email | email.eq_ignore_ascii_case( name ) );
  if live_is_name { return Ok( () ) }

  // Best-effort restore — switch_account() already made `name` live; the browser login
  // itself (not this process) then overwrote ~/.claude/'s live credentials with the wrong
  // session.
  if let Some( original ) = original_active
  {
    if original != name
    {
      let _ = crate::account::switch_account( original, credential_store, paths );
    }
  }
  Err( ErrorData::new(
    ErrorCode::ArgumentTypeMismatch,
    format!(
      "browser login completed as a different account ('{live}') — refusing to save it as \
       '{name}'; the stored credentials for '{name}' were not modified, but you may need \
       to run `.account.use {name}` again if the live session now holds the wrong account",
      live = live_email.as_deref().unwrap_or( "unknown — ~/.claude.json has no oauthAccount.emailAddress" ),
    ),
  ) )
}
