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

  // Fix(unify-accounts-usage-mutation): `mut` — Bucket-B promotions below (only_active::,
  //   desc::, count::, offset::) filter/reorder/paginate this list in place.
  let mut accounts : Vec< _ > = if name_arg.is_empty() || name_arg.contains( ',' ) || cmd.arguments.contains_key( "assignee" )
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
  // Fix(unify-accounts-usage-mutation): assign::/unclaim::/for::/active:: REMOVED-param
  //   rejections, assignee::, owner::, lock::, and reserve:: used to be hand-duplicated
  //   here and in usage::handle_mutation_dispatch() — same logic, same owner_dispatch::*
  //   calls, differing only in the literal "accounts"/"usage" string passed through.
  // Root cause: the two view commands were given independent mutation blocks from the
  //   start instead of one shared function, so a fix to this logic (e.g. BUG-630) had
  //   to be applied twice to land on both commands — exactly the risk that produced the
  //   `next::` parity bug below, which lived in only one of the two copies.
  // Pitfall: do not reintroduce a second copy of this dispatch under any name — call the
  //   shared function so a future fix here lands on both commands at once.
  //
  // `next::` is checked separately (not inside the shared function) and must run BEFORE
  // it: a mutation request combined with the REMOVED `next::` param must still be
  // rejected, never silently completed just because `next::`'s own check never got a
  // turn to run.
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
  let force = crate::output::parse_int_flag( &cmd, "force", 0 )? != 0;
  if let Some( output ) = crate::usage::handle_mutation_dispatch( &cmd, trace, force, &credential_store )?
  {
    return Ok( output );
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

  // ── Live-fetch-only params: explicit "on" value rejected (Fix(unify-accounts-usage-mutation)) ─
  // These params are registered on `.accounts` for command_group parity (identical param SET
  // across both commands, per docs/cli/command_group/readme.md's Representation Absorption
  // Test) but describe behavior only a live quota fetch can provide. Absent or explicit "0"/off
  // is accepted as a no-op — it asks for exactly the behavior `.accounts` already has, so
  // there is nothing to reject; ft01_accounts_accepts_32_params pins every one of these at
  // `::0` and must keep passing. An explicit "on" value used to be silently discarded, which
  // looked like a working flag to any caller who didn't check stderr for an absent trace line.
  // Root cause: Feature 037 registered the full param SET on both commands for the
  //   command_group identity bar, but never decided what `.accounts` should do when one of
  //   the quota-only params is actually turned on — it fell through to a silent no-op.
  // Pitfall: do not add `only_active` to this list — it is promoted to real behavior below
  //   using only local `Account.is_active` data, not gated.
  const LIVE_ONLY_BOOL_PARAMS : &[ &str ] = &[
    "refresh", "touch", "live", "solo", "rotate", "who", "only_valid", "exclude_exhausted", "only_next",
  ];
  for param in LIVE_ONLY_BOOL_PARAMS
  {
    if crate::output::parse_int_flag( &cmd, param, 0 )? != 0
    {
      return Err( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "{param}:: requires a live quota fetch — not available on .accounts; use .usage instead" ),
      ) );
    }
  }
  // Threshold-shaped (not boolean) live-only params — reject only when actually set to a
  // nonzero threshold; `min_5h::0`/`min_7d::0` mean "no filter" and must stay accepted.
  const LIVE_ONLY_THRESHOLD_PARAMS : &[ &str ] = &[ "min_5h", "min_7d", "alert" ];
  for param in LIVE_ONLY_THRESHOLD_PARAMS
  {
    if let Some( Value::Integer( n ) ) = cmd.arguments.get( *param )
    {
      if *n != 0
      {
        return Err( ErrorData::new(
          ErrorCode::ArgumentTypeMismatch,
          format!( "{param}:: requires a live quota fetch — not available on .accounts; use .usage instead" ),
        ) );
      }
    }
  }
  // sort::renew / sort::renews need quota-reset data this view never fetches — reject rather
  // than silently falling back to the existing name order (which would look like the request
  // was honored). sort::name (the default, and account::list()'s own guaranteed order) and
  // any other value are accepted as today — see desc:: reversal below.
  if let Some( Value::String( sort_val ) ) = cmd.arguments.get( "sort" )
  {
    if sort_val == "renew" || sort_val == "renews"
    {
      return Err( ErrorData::new(
        ErrorCode::ArgumentTypeMismatch,
        format!( "sort::{sort_val} requires live quota data — not available on .accounts; use .usage instead (or sort::name, the only strategy .accounts can serve locally)" ),
      ) );
    }
  }

  // ── Bucket-B promotions (Fix(unify-accounts-usage-mutation)) ──────────────────
  // Params needing only local data now produce real behavior instead of being silently
  // ignored — applied in filter → order → window sequence, same shape as .usage's own
  // row-filter pipeline (src/usage/api.rs's "Row filter pipeline" comment).
  if crate::output::parse_int_flag( &cmd, "only_active", 0 )? != 0
  {
    accounts.retain( |a| a.is_active );
  }
  if crate::output::parse_int_flag( &cmd, "desc", 0 )? != 0
  {
    // account::list() already returns name-ascending order (its own sort_by guarantee) —
    // reverse that existing order rather than re-deriving it.
    accounts.reverse();
  }
  // `usize::try_from` (not `as usize`) — the `*n > 0` guard already rules out negative/zero,
  // but clippy's cast_sign_loss/cast_possible_truncation can't see that from the match arm
  // alone; `.ok()`/`.unwrap_or(0)` fall back to "no limit"/"no skip" on the unreachable-in-
  // practice overflow case (`i64::MAX` exceeding `usize::MAX` on a 32-bit target) rather than
  // panicking.
  let count = match cmd.arguments.get( "count" )
  {
    Some( Value::Integer( n ) ) if *n > 0 => usize::try_from( *n ).ok(),
    _ => None,
  };
  let offset = match cmd.arguments.get( "offset" )
  {
    Some( Value::Integer( n ) ) if *n > 0 => usize::try_from( *n ).unwrap_or( 0 ),
    _ => 0,
  };
  if offset > 0 || count.is_some()
  {
    accounts = accounts.into_iter().skip( offset ).take( count.unwrap_or( usize::MAX ) ).collect();
  }
  // set_model:: explicit write — mirrors usage::api's own `Some(sm)` branch exactly (same
  // validate_set_model + set_session_model calls) but never its implicit "derive from the
  // current quota row" else-branch, which needs a fetched, is_current-flagged quota row that
  // .accounts never has.
  if let Some( Value::String( sm ) ) = cmd.arguments.get( "set_model" )
  {
    if !sm.is_empty()
    {
      if let Some( claude_paths ) = crate::ClaudePaths::new()
      {
        let model_id = crate::usage::validate_set_model( sm ).ok().flatten();
        claude_profile_core::account::set_session_model( &claude_paths, model_id );
      }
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
