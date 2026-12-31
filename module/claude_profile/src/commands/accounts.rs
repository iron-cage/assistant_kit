//! `.accounts` command handler.

use unilang::data::{ ErrorCode, ErrorData, OutputData };
use unilang::interpreter::ExecutionContext;
use unilang::semantic::VerifiedCommand;
use unilang::types::Value;
use crate::output::{ OutputFormat, OutputOptions };
use super::cmd_args::{ io_err_to_error_data, resolve_account_name };
use super::cmd_context::require_credential_store;
use super::accounts_render::{ IdentityCols, render_accounts_text, render_accounts_json, render_accounts_table };
use claude_profile_core::account::trace_ts;

// ── Single-consumer helpers ───────────────────────────────────────────────────

/// Detect which saved accounts match the live session token.
///
/// Reads the session's `accessToken` from `live_creds_path` (graceful degradation: no match on any
/// I/O or parse error). Compares by string equality against each saved account's
/// stored `accessToken` in `credential_store`; returns every match, in list order.
/// More than one means two slots hold one session (BUG-582).
fn detect_current_accounts(
  accounts         : &[ crate::account::Account ],
  live_creds_path  : &std::path::Path,
  credential_store : &std::path::Path,
) -> Vec< String >
{
  let Some( live_token ) = std::fs::read_to_string( live_creds_path )
    .ok()
    .and_then( | content | crate::account::session_token( &content, "accessToken" ) )
  else
  {
    return Vec::new();
  };
  accounts
    .iter()
    .filter( | acct |
    {
      let path = credential_store.join( format!( "{}.credentials.json", acct.name ) );
      std::fs::read_to_string( &path )
        .ok()
        .and_then( | s | crate::account::session_token( &s, "accessToken" ) )
        .is_some_and( | token | token == live_token )
    } )
    .map( | acct | acct.name.clone() )
    .collect()
}

// ── Handler ───────────────────────────────────────────────────────────────────

/// `.accounts` — list all saved accounts with field-presence control.
///
/// Without `name::`: lists every account in the credential store as an indented
/// key-value block, with a blank line between accounts when any field is shown.
/// With `name::EMAIL`: shows that single account's block only.
/// Field-presence params (`active`, `sub`, `tier`, `expires`, `email`) are all default-on.
/// `format::json` always includes all fields regardless of presence params.
///
/// # Errors
///
/// Returns `ErrorData` if `name::` is invalid (exit 1),
/// the named account is not found (exit 2), or the credential store is unreadable.
///
/// Storage unavailable (HOME/PRO unset) returns advisory "(no accounts configured)"
/// with exit 0 — same graceful behavior as an empty credential store.
// Fix(BUG-268):
// Root cause: require_credential_store()?; propagated Err (exit 2) when HOME and PRO are
//   both unset. .accounts is a graceful-read command; storage unavailability means the same
//   thing as an empty store — show advisory, not an error.
// Pitfall: require_credential_store() failing is NOT the same as list() returning [] —
//   they are different code paths. The graceful fallback must be at require_credential_store()
//   level, not at list() level.
#[ inline ]
#[ allow( clippy::too_many_lines ) ]
pub( crate ) fn accounts_routine( cmd : VerifiedCommand, _ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  let opts             = OutputOptions::from_cmd( &cmd )?;
  let trace            = crate::output::parse_int_flag( &cmd, "trace", 0 )? != 0;
  let Ok( credential_store ) = require_credential_store() else
  {
    if trace { eprintln!( "{}accounts  credential store: not found", trace_ts() ) }
    let content = match opts.format
    {
      OutputFormat::Json  => "[]\n".to_string(),
      OutputFormat::Text
      | OutputFormat::Table => "(no accounts configured)\n".to_string(),
    };
    return Ok( OutputData::new( content, "text" ) );
  };
  if trace { eprintln!( "{}accounts  reading store: {}", trace_ts(), credential_store.display() ) }

  let raw_name = match cmd.arguments.get( "name" )
  {
    Some( Value::String( s ) ) => s.clone(),
    _                          => String::new(),
  };
  let name_arg = if raw_name.is_empty()
  {
    raw_name.clone()
  }
  else if raw_name.contains( ',' )
  {
    // Comma-list for batch owner:: ops — defer per-component resolution to dispatch.
    raw_name.clone()
  }
  else
  {
    resolve_account_name( &raw_name, &credential_store )?
  };

  let all_accounts = crate::account::list( &credential_store )
    .map_err( |e| io_err_to_error_data( &e, "accounts" ) )?;

  let accounts : Vec< _ > = if name_arg.is_empty() || name_arg.contains( ',' ) || cmd.arguments.contains_key( "assignee" )
  {
    // Comma-list and assignee:: dispatch handle their own account filtering/validation.
    all_accounts.iter().collect()
  }
  else
  {
    let found : Vec< _ > = all_accounts.iter().filter( |a| a.name == name_arg ).collect();
    if found.is_empty()
    {
      return Err( ErrorData::new(
        ErrorCode::InternalError,
        format!( "account '{name_arg}' not found" ),
      ) );
    }
    found
  };

  // ── Mutation dispatch ──────────────────────────────────────────────────────
  use super::cmd_args::is_dry;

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
  // Fix(audit-next-removed): .accounts silently accepted next:: while .usage exits 1 with
  // a migration message — the registry description promises "kept for migration error" on both.
  // Root cause: the next:: check lived only in usage params parsing (src/usage/params.rs:134);
  // accounts_routine() never read the key, so the REMOVED param no-opped here.
  // Pitfall: a param registered on two commands needs its rejection enforced in BOTH routines —
  // registration-level parity (Feature 037) does not propagate runtime checks.
  if cmd.arguments.contains_key( "next" )
  {
    return Err( ErrorData::new(
      ErrorCode::ArgumentTypeMismatch,
      "next:: parameter has been removed; use sort:: instead (valid values: `name`, `renew`, `renews`)".to_string(),
    ) );
  }

  // ── assignee:: dispatch (Feature 065) ──────────────────────────────────────
  // Fix(BUG-630): delegate to the shared `owner_dispatch::assignee_dispatch`, used
  //   identically by `.usage` — see that function's own Fix(BUG-630) doc comment.
  if let Some( Value::String( av ) ) = cmd.arguments.get( "assignee" )
  {
    let av = if av == "0"
    {
      // Sentinel "0" expands to current machine identity ($USER@$HOSTNAME).
      claude_profile_core::account::current_identity()
    }
    else
    {
      av.clone()
    };
    let force = crate::output::parse_int_flag( &cmd, "force", 0 )? != 0;
    return crate::owner_dispatch::assignee_dispatch(
      trace, force, is_dry( &cmd ), &av, &raw_name, &credential_store, "accounts",
    );
  }

  // owner:: param — explicit ownership assignment (Feature 063 + 064).
  let owner_value = match cmd.arguments.get( "owner" )
  {
    Some( unilang::types::Value::String( s ) ) if !s.is_empty() => Some( s.clone() ),
    Some( unilang::types::Value::String( _ ) ) =>
      return Err( ErrorData::new( ErrorCode::ArgumentTypeMismatch,
        "owner:: value must be non-empty — use owner::0 to clear ownership".into() ) ),
    _ => None,
  };

  // ── owner:: explicit ownership assignment/release (Feature 063 + 064) ────────
  if let Some( ref ov ) = owner_value
  {
    let is_sentinel = ov.as_str() == "0";
    let force       = crate::output::parse_int_flag( &cmd, "force", 0 )? != 0;
    let is_dry_run  = is_dry( &cmd );

    if raw_name.is_empty()
    {
      // No name:: → batch-clear (owner::0 only; owner::VALUE requires name::).
      if !is_sentinel
      {
        return Err( ErrorData::new(
          ErrorCode::ArgumentTypeMismatch,
          "owner::USER@MACHINE requires name:: to specify the target account".to_string(),
        ) );
      }
      return crate::owner_dispatch::owner_batch_clear( trace, force, is_dry_run, &all_accounts, &credential_store, "accounts" );
    }

    return crate::owner_dispatch::owner_named_dispatch( trace, force, is_dry_run, is_sentinel, ov, &raw_name, &name_arg, &credential_store, "accounts" );
  }

  // ── lock:: / reserve:: boolean field dispatch (Feature 070) ───────────────────
  // Ungated (AC-02) — unlike owner::, both batch directions are valid (Test Matrix T04).
  for ( param_name, writer ) in
  [
    ( "lock",    crate::account::write_claim_lock as fn( &str, &std::path::Path, bool ) -> Result< (), std::io::Error > ),
    ( "reserve", crate::account::write_reserve    as fn( &str, &std::path::Path, bool ) -> Result< (), std::io::Error > ),
  ]
  {
    if let Some( Value::String( v ) ) = cmd.arguments.get( param_name )
    {
      let value      = v == "1";
      let is_dry_run = is_dry( &cmd );
      if raw_name.is_empty()
      {
        return crate::owner_dispatch::bool_field_batch_set( trace, is_dry_run, value, &all_accounts, &credential_store, "accounts", param_name, writer );
      }
      return crate::owner_dispatch::bool_field_named_dispatch( trace, is_dry_run, value, &raw_name, &name_arg, &credential_store, "accounts", param_name, writer );
    }
  }

  // ── Legacy field-toggle rejection (Feature 037 — removed; use cols:: instead) ─
  // Params remain registered so the framework routes to this routine; the routine
  // rejects them explicitly to provide a helpful migration message.
  const REMOVED_TOGGLES : &[ ( &str, &str ) ] = &[
    ( "current",      "-current" ),
    ( "sub",          "-sub" ),
    ( "tier",         "-tier" ),
    ( "expires",      "-expires" ),
    ( "email",        "-email" ),
    ( "display_name", "+display_name" ),
    ( "host",         "+host" ),
    ( "role",         "+role" ),
    ( "billing",      "+billing" ),
    ( "model",        "+model" ),
    ( "uuid",         "+uuid" ),
    ( "capabilities", "+capabilities" ),
    ( "org_uuid",     "+org_uuid" ),
    ( "org_name",     "+org_name" ),
  ];
  for ( param, suggestion ) in REMOVED_TOGGLES
  {
    if cmd.arguments.contains_key( *param )
    {
      return Err( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "parameter '{param}' removed — use 'cols::{suggestion}' instead" ),
      ) );
    }
  }

  // ── Parse cols:: modifier string into IdentityCols ────────────────────────────
  let cols_raw = match cmd.arguments.get( "cols" )
  {
    Some( Value::String( s ) ) if !s.is_empty() => s.clone(),
    _ => String::new(),
  };
  let cols = if cols_raw.is_empty()
  {
    IdentityCols::default_set()
  }
  else
  {
    IdentityCols::parse( &cols_raw )?
  };

  // Compute owner strings for display (skipped when cols.owner is false to avoid I/O).
  let owners : Vec< String > = if cols.owner
  {
    accounts.iter().map( |a| crate::account::read_owner( &credential_store, &a.name ) ).collect()
  }
  else
  {
    Vec::new()
  };

  // Detect which accounts match the live session token (graceful: none when creds absent).
  let live_creds = crate::ClaudePaths::new()
    .map_or_else( || std::path::PathBuf::from( "/dev/null" ), |p| p.credentials_file() );
  let current_names = detect_current_accounts( &all_accounts, &live_creds, &credential_store );
  let current_name  = current_names.first().cloned();

  let content = match opts.format
  {
    OutputFormat::Json => render_accounts_json( &accounts, current_name.as_deref() ),
    OutputFormat::Text =>
    {
      render_accounts_text( &accounts, &owners, &cols, current_name.as_deref() )
    }
    OutputFormat::Table =>
    {
      render_accounts_table( &accounts, &owners, &cols, current_name.as_deref() )
    }
  };
  // Fix(BUG-582): `Current:` marks only the first match, so name every match under the listing.
  // Root cause: detection returned the first token match, trusting Feature 016's "at most one
  //   account matches", so a second slot holding the live session went unreported.
  // Pitfall: JSON is exempt, like `.usage`'s json; a warning line there would break parsers.
  let content = if opts.format == OutputFormat::Json
  {
    content
  }
  else
  {
    let holders : Vec< &str > = current_names.iter().map( String::as_str ).collect();
    content + &crate::usage::shared_session_warning( &holders )
  };
  // Fix(audit-accounts-no-color): no_color:: is registered for .accounts and documented in
  //   its parameter list, but was never parsed — `format::table no_color::1` leaked the
  //   ✓/🔒 glyphs with no plain fallback.
  // Root cause: only OutputOptions (format::) was extracted from the command; no_color::
  //   had no read site in this routine.
  // Pitfall: Json is exempt — machine format; a string-level replace would corrupt user
  //   data inside JSON values (mirrors `.usage`'s Tsv/Json exemption).
  let no_color = crate::output::parse_int_flag( &cmd, "no_color", 0 )? != 0;
  let content = if no_color && opts.format != OutputFormat::Json
  {
    crate::usage::apply_no_color( content )
  }
  else
  {
    content
  };
  Ok( OutputData::new( content, "text" ) )
}

// ── Unified group dispatcher ──────────────────────────────────────────────────

/// `.accounts` / `.usage` — single handler for the account-view command group.
///
/// CV020 (Representation Absorption): `.accounts` and `.usage` are both read-oriented
/// views of account data registered with this one routine. Dispatch axis is the command
/// name carried by `VerifiedCommand`; the per-command logic lives in the private helpers.
///
/// # Errors
///
/// Propagates any `ErrorData` returned by the dispatched sub-handler.
#[ inline ]
pub fn accounts_view_routine( cmd : VerifiedCommand, ctx : ExecutionContext ) -> Result< OutputData, ErrorData >
{
  if cmd.definition.name().to_string() == ".usage"
  {
    crate::usage::usage_routine( cmd, ctx )
  }
  else
  {
    accounts_routine( cmd, ctx )
  }
}
