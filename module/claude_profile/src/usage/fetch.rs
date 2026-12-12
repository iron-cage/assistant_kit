// Items are pub for test_bridge re-export; lints suppressed — internal API.
#![ allow( clippy::missing_inline_in_public_items, clippy::must_use_candidate ) ]
//! Account quota fetch pipeline.
//!
//! Enumerates saved accounts, fetches live OAuth usage data for each, and
//! provides numeric JSON-field parsing helpers used by the refresh pipeline.

use unilang::data::{ ErrorCode, ErrorData };
use super::types::AccountQuota;
use super::format::{ token_exp_label, is_http_code };
use super::fetch_cache::{ read_cached_quota, read_cached_error };
use claude_profile_core::account::{ trace_ts, AccountBackend };

// ── Token reader ──────────────────────────────────────────────────────────────

/// Read the OAuth access token from a named account credentials file.
///
/// Returns `Err(reason)` on I/O failure or missing `accessToken` field;
/// the reason is stored inline per-account and does not abort the full fetch.
pub(super) fn read_token( credential_store : &std::path::Path, name : &str ) -> Result< String, String >
{
  let path = credential_store.join( format!( "{name}.credentials.json" ) );
  claude_profile_core::account::read_access_token_from_file( &path )
}

/// Determine whether a stored account's token matches the live session token (AC-02).
///
/// Shared by the anthropic path and the R1 redirect branch: `switch_account` installs
/// any account's credentials file as the live one regardless of backend, so stored-vs-live
/// token equality identifies the installed account for both backends. Never call this for
/// non-owned accounts — G1 deliberately avoids reading foreign credential files at all.
fn is_token_current( credential_store : &std::path::Path, name : &str, live_token : Option< &String > ) -> bool
{
  live_token.is_some_and( | live |
  {
    read_token( credential_store, name ).is_ok_and( | stored | stored == *live )
  } )
}

/// Read the live session's own `accessToken` (BUG-582: never an MCP entry's) — `None` on any read
/// or parse error, so that no stored account then counts as current.
pub( crate ) fn read_live_token( live_creds_file : &std::path::Path ) -> Option< String >
{
  std::fs::read_to_string( live_creds_file )
    .ok()
    .and_then( | s | crate::account::session_token( &s, "accessToken" ) )
}

/// Upper bound, in seconds, on how stale an occupied-elsewhere account's newest recorded
/// fetch attempt may be before G1b stops skipping it (task 592).
///
/// Must exceed the watchdog's own tick cadence, so that an occupying host which *is*
/// refreshing this account keeps G1b's skip in effect here: `watchdog.sh`'s default
/// `period::180 jitter::30` (`watchdog.sh:13-14`) fires ticks every `period ± jitter`
/// = 150-210 s (the deadline formula at `watchdog.sh:592`), and its unconditional
/// per-tick `clp .usage only_active::1 get::status` call (`watchdog.sh:668-671`, never
/// reduced by `stalest::`) keeps a healthy occupying host's active account's attempt
/// timestamp advancing every tick. Cross-host visibility is bounded by that same
/// cadence: every tick both pulls (`watchdog.sh:598`) and syncs (`tick_sync()`,
/// `watchdog.sh:297-323`), so the worst case is one more reader-side tick (≤ 210 s)
/// after the writer's push, not a slower separate sync schedule.
///
/// `600` s (10 min) clears that ≈ 210 s worst case with roughly 3× margin for jitter,
/// an occasional slow tick, and the clock skew `docs/feature/033_quota_cache.md`'s
/// cross-host freshness bound already allows for — while staying far below the
/// hours-old staleness (3-4 h) that triggered this task when the occupying hosts'
/// watchdogs were idle (an ops fix, not something this bound can or should cover).
///
/// A constant, not a `.usage` parameter: no Test Matrix case needs a caller-supplied
/// value, and `max_age::` already has an established, narrower meaning — eligibility
/// for the `stalest::` reduction, `0` = no cap — that this unconditional G1b bound
/// must not silently inherit.
pub( crate ) const G1B_STALENESS_BOUND_SECS : u64 = 600;

/// Age in seconds of `name`'s newest recorded fetch attempt — the newest of
/// `fetched_at`, `last_error_at` and `last_attempt_at` (BUG-591's three ranking
/// instants) — or `u64::MAX` with no usable cache entry.
///
/// Shared by G1b (this module, below) and `select_stalest` (`stalest.rs`) so the two
/// read the bound through the same condition and can't drift (task 592, C5) — the same
/// discipline `passes_fetch_gates` already established for the rest of the fetch gates.
pub( crate ) fn newest_attempt_age_secs(
  credential_store : &std::path::Path,
  name             : &str,
  now_secs         : u64,
) -> u64
{
  claude_profile_core::account::read_quota_cache( credential_store, name )
    .and_then( | entry |
    {
      use claude_profile_core::account::parse_iso_utc_secs as parse;
      let ok      = parse( &entry.fetched_at );
      let fail    = entry.last_error_at.as_deref().and_then( parse );
      let attempt = entry.last_attempt_at.as_deref().and_then( parse );
      // Newest of the three instants — each one is an attempt that has already run.
      ok.max( fail ).max( attempt )
    } )
    .map_or( u64::MAX, | then | now_secs.saturating_sub( then ) )
}

/// Whether `fetch_quota_for_list` takes `acct` past R1, G1, the solo gate and G1b, the gates
/// that skip an account however `stalest::K` selected it. `select_stalest` ranks only accounts
/// this passes, so no stalest slot goes to an account the loop would skip (BUG-583).
///
/// Same order as the loop: R1 (redirect backend), G1 (not owned, decided before any token
/// read), the solo gate (`solo::1` and not the live session here), then G1b (occupied on
/// another machine, unless it's the live session here or its newest attempt is past
/// `G1B_STALENESS_BOUND_SECS` — task 592).
pub( crate ) fn passes_fetch_gates(
  acct               : &crate::account::Account,
  credential_store   : &std::path::Path,
  occupied_elsewhere : &std::collections::HashSet< String >,
  live_token         : Option< &String >,
  solo               : bool,
  now_secs           : u64,
) -> bool
{
  if acct.backend == AccountBackend::Redirect { return false; }
  let owner = claude_profile_core::account::read_owner( credential_store, &acct.name );
  if !claude_profile_core::account::is_owned( &owner ) { return false; }
  let is_current = is_token_current( credential_store, &acct.name, live_token );
  if solo && !is_current { return false; }
  if is_current || !occupied_elsewhere.contains( &acct.name ) { return true; }
  // Fix(task 592): an occupied-elsewhere account is admitted once its newest attempt is
  //   past the bound — the fetch loop's G1b will let it through to the GET path below, so
  //   a stalest slot spent on it is no longer wasted (mirrors BUG-583's own rationale).
  newest_attempt_age_secs( credential_store, &acct.name, now_secs ) > G1B_STALENESS_BOUND_SECS
}

/// Prepend `row` to `results` only when no entry with the same `name` is already present.
///
/// Enforces the at-most-one-row-per-name invariant for the synthetic current-session row
/// injected by `fetch_all_quota`. Unconditional `results.insert(0, row)` creates a
/// duplicate when `row.name` matches an existing stored account (BUG-218).
pub fn inject_synthetic_if_new( results : &mut Vec< AccountQuota >, row : AccountQuota )
{
  // Fix(BUG-218): Guard insertion so the synthetic row is only added when absent.
  // Root cause: unconditional insert(0) duplicated the active account when it was
  //   already fetched into `results` as a named stored account.
  // Pitfall: any future caller that passes a synthetic row must ensure `row.name`
  //   exactly matches the stored account name — case-sensitive equality is the guard.
  if !results.iter().any( |r| r.name == row.name )
  {
    results.insert( 0, row );
  }
}

/// Fetch live quota data for a pre-built account list.
///
/// Per-account failures are stored inline in `AccountQuota::result`; only
/// fatal errors propagate as `ErrorData`.
///
/// `live_creds_file` is read once to extract the live `accessToken`; any failure
/// (absent file, parse error) silently sets `is_current = false` for all accounts.
///
/// If no supplied account's token matches the live token, a synthetic entry is prepended
/// (AC-09): `is_current: true`, name from `~/.claude.json` email or `(current session)`.
/// Pitfall: this case is easy to miss when only testing the normal single-account path.
///
/// When `stagger` is `true`, each account fetch is preceded by a pseudo-random sleep
/// of 200–1500 ms (thunder-herd mitigation for live monitor mode).
///
/// When `trace` is `true`, every saved account gets timestamped diagnostic lines on stderr. An
/// account that skips the API (redirect backend, not owned, solo, occupied elsewhere, stale,
/// cache-first, locally expired token) gets one line naming why. On the live path one line names
/// the credentials file the token is read from, one names the `GET`, and one follows once the
/// final result is determined (including any `billing_type` override — see AC-31); an unreadable
/// token prints a single `cannot read token` line in place of the last two.
///
/// When `stale_selected` is `Some`, only the named accounts take the HTTP path; every
/// other account renders from cache via `approximate_quota` (stale-first fetch
/// reduction — `stalest::K`, task 499). `None` = no reduction (full-fleet fetch).
// implicit_hasher: pub only for the test bridge — generic BuildHasher flexibility
// has no consumer; every caller passes the default-hasher set from select_stalest.
#[ allow( clippy::too_many_lines, clippy::implicit_hasher ) ]
pub fn fetch_quota_for_list(
  accounts         : &[ crate::account::Account ],
  credential_store : &std::path::Path,
  live_creds_file  : &std::path::Path,
  stagger          : bool,
  trace            : bool,
  solo             : bool,
  stale_selected   : Option< &std::collections::HashSet< String > >,
) -> Vec< AccountQuota >
{
  // Read the live session token once (graceful degradation on any error).
  let live_token = read_live_token( live_creds_file );

  // Compute once — which account names are active on OTHER machines.
  let occupied_elsewhere = crate::account::other_machines_active( credential_store );

  // Class B pre-flight baseline — computed once for all per-account expiry checks.
  let now_secs = std::time::SystemTime::now().duration_since( std::time::UNIX_EPOCH ).unwrap_or_default().as_secs();
  let mut results = Vec::with_capacity( accounts.len() );
  for acct in accounts
  {
    // Per-account stagger delay — prevents simultaneous API bursts in live mode.
    if stagger
    {
      let nanos = u64::from(
        std::time::SystemTime::now()
          .duration_since( std::time::UNIX_EPOCH )
          .unwrap_or_default()
          .subsec_nanos()
      );
      std::thread::sleep( core::time::Duration::from_millis( 200 + nanos % 1301 ) ); // 200..=1500 ms
    }

    // R1: Redirect-backend accounts have no Anthropic quota to fetch — Feature 071.
    // Checked before G1 (ownership): ownership gating exists to protect Anthropic quota
    // from cross-machine races, which is moot for a backend with no Anthropic quota at
    // all. acct.backend is already in scope from list(), so no extra disk read is needed.
    if acct.backend == AccountBackend::Redirect
    {
      // Fix(BUG-587): name the redirect row in the fetch stage, like every other skip here.
      // Root cause: R1 continued before any trace statement, so under trace::1 a redirect
      //   account showed up in the refresh and touch stages but never in fetch.
      // Pitfall: each early exit in this loop traces itself; a new `continue` is silent
      //   until it gets its own line.
      if trace { eprintln!( "{}fetch  {}  skipped (reason: redirect backend)", trace_ts(), acct.name ); }
      let ( host, role ) = read_profile_metadata( credential_store, &acct.name );
      let renewal_at     = read_renewal_at( credential_store, &acct.name );
      // Fix(BUG-537): resolve is_current via the same AC-02 live-token comparison as the
      //   anthropic path — switch_account installs a redirect account's credentials file
      //   as the live one, so token equality correctly identifies it and ✓ becomes reachable.
      //   Local file read only — no HTTP, consistent with this branch's no-fetch guarantee.
      // Root cause: this branch continues before the shared is_current computation and
      //   hardcoded false; a switched-to redirect account could never show ✓.
      // Pitfall: do not apply the same change to the G1 not-owned branch below — G1
      //   deliberately avoids reading foreign credential files at all; its false stands.
      results.push( AccountQuota
      {
        fallback_reason : None,
        touched_at_secs : None,
        name                  : acct.name.clone(),
        is_current            : is_token_current( credential_store, &acct.name, live_token.as_ref() ),
        is_active             : acct.is_active,
        is_occupied_elsewhere : occupied_elsewhere.contains( &acct.name ),
        expires_at_ms         : acct.expires_at_ms,
        result                : Err( super::types::REDIRECT_NO_QUOTA_REASON.to_string() ),
        account               : None,
        host,
        role,
        renewal_at,
        cached                : false,
        cache_age_secs        : None,
        org_created_at        : None,
        is_owned              : true,
        owner                 : String::new(),
        claim_lock            : acct.claim_lock,
        reserve               : acct.reserve,
        inference_provider    : acct.inference_provider.clone(),
        tags                  : acct.tags.clone(),
      } );
      continue;
    }

    // G1: Non-owned accounts bypass token read + HTTP; read cache directly.
    // Root cause prevented: token read + API call on a foreign-machine account causes
    //   credential mutations and quota exhaustion without the owner's knowledge.
    // Pitfall: always check ownership before any read_token() or HTTP call.
    let owner = claude_profile_core::account::read_owner( credential_store, &acct.name );
    if !claude_profile_core::account::is_owned( &owner )
    {
      if trace { eprintln!( "{}fetch  {}  skipped (reason: not owned)", trace_ts(), acct.name ); }
      let ( host, role )                        = read_profile_metadata( credential_store, &acct.name );
      let renewal_at                            = read_renewal_at( credential_store, &acct.name );
      let ( result, cached, cache_age_secs, org_created_at ) = match read_cached_quota( credential_store, &acct.name, now_secs )
      {
        Some( ( data, age, oca ) ) => ( Ok( data ), true, Some( age ), oca ),
        None                       => ( Err( "not owned".to_string() ), false, None, None ),
      };
      // Fix(BUG-557): carry the persisted failure verdict onto this cache-rendered row —
      //   `account` is None here by construction, so `is_no_subscription`'s live conjunct
      //   can never fire and a dead account would otherwise render 🟢 on its last healthy
      //   numbers. Guarded on `cached`: with no cache there is no verdict to carry, and
      //   `result` is already the Err that speaks for itself.
      let fallback_reason = if cached { read_cached_error( credential_store, &acct.name ) } else { None };
      results.push( AccountQuota
      {
        fallback_reason,
        touched_at_secs : None,
        name                  : acct.name.clone(),
        is_current            : false,
        is_active             : acct.is_active,
        is_occupied_elsewhere : occupied_elsewhere.contains( &acct.name ),
        expires_at_ms         : acct.expires_at_ms,
        result,
        account               : None,
        host,
        role,
        renewal_at,
        cached,
        cache_age_secs,
        // Fix(BUG-327): G1-not-owned branch surfaces cache-backed org_created_at.
        //   Root cause: renews_label() had no non-live source for org_created_at.
        //   Pitfall: `account` stays None exactly as before — no live account fetch here.
        org_created_at,
        is_owned              : false,
        owner                 : owner.clone(),
        claim_lock            : acct.claim_lock,
        reserve               : acct.reserve,
        inference_provider    : acct.inference_provider.clone(),
        tags                  : acct.tags.clone(),
      } );
      continue;
    }

    // Determine whether this account's stored token matches the live session.
    let is_current = is_token_current( credential_store, &acct.name, live_token.as_ref() );

    // Solo gate: skip HTTP for non-current accounts when solo::1 — use cached/approximated data.
    // Fires after G1 (non-owned already handled above) and after is_current is resolved.
    // Pitfall: is_current requires a token read, but no HTTP is attempted; the read here is
    //   token-comparison only, not credential-consuming in the network sense.
    if solo && !is_current
    {
      let aq       = approximate_quota( acct, credential_store, is_current, occupied_elsewhere.contains( &acct.name ), now_secs );
      let age_hint = aq.cache_age_secs.unwrap_or( 0 );
      if trace
      {
        eprintln!( "{}fetch  {}  solo-skip: approximated (age: {}s)", trace_ts(), acct.name, age_hint );
      }
      results.push( aq );
      continue;
    }

    // G1b: skip HTTP for owned accounts occupied elsewhere, while their newest recorded
    // attempt is inside G1B_STALENESS_BOUND_SECS — use cached/approximated data. Past the
    // bound, fall through to the ordinary stale/cache-first/expiry-preflight/GET path below,
    // exactly as a non-occupied account would.
    // Fix(BUG-305): occupied_elsewhere set was computed at line 74 but only used to stamp the
    //   is_occupied_elsewhere field. No gate prevented HTTP calls for these accounts.
    //   Root cause: G1 (not-owned) and solo gate existed; occupancy was recorded but not gated.
    //   Pitfall: G1b must fire AFTER is_current is resolved (token-comparison read is needed)
    //   and AFTER the solo gate (solo preempts G1b when both conditions overlap).
    // Fix(task 592): an unconditional skip left an occupied account's row only as fresh as the
    //   occupying host's own refreshes, with no way for this host to ever correct it.
    //   Root cause: G1b had no age bound, so an idle occupying host (watchdog down) meant the
    //   row stayed stale however old it got — see G1B_STALENESS_BOUND_SECS's doc for the bound.
    //   Pitfall: read the age through newest_attempt_age_secs, the same helper select_stalest
    //   uses — a second copy of this comparison reintroduces the drift BUG-583 already fixed.
    if !is_current && occupied_elsewhere.contains( &acct.name )
    {
      let attempt_age = newest_attempt_age_secs( credential_store, &acct.name, now_secs );
      if attempt_age <= G1B_STALENESS_BOUND_SECS
      {
        if trace
        {
          eprintln!(
            "{}fetch  {}  skipped (reason: occupied elsewhere) (age: {attempt_age}s)",
            trace_ts(), acct.name,
          );
        }
        let aq = approximate_quota( acct, credential_store, is_current, true, now_secs );
        results.push( aq );
        continue;
      }
    }

    // BUG-583 — select_stalest ranks only what passes_fetch_gates admits, so no gate above skips a pick
    // Stale gate: with stalest::K, only the K selected accounts take the HTTP path;
    // the rest render from cache (task 499). Fires after G1/solo/G1b (those gates
    // decide per-account safety and preempt reduction) and BEFORE cache-first, so a
    // selected account's fetch is never silently downgraded by an unrelated guard
    // ordering change. Non-selected rows reuse the same degradation path as G1b.
    if let Some( selected ) = stale_selected
    {
      if !selected.contains( &acct.name )
      {
        if trace { eprintln!( "{}fetch  {}  stale-skip: not in stalest set (cache-rendered)", trace_ts(), acct.name ); }
        let aq = approximate_quota( acct, credential_store, is_current, occupied_elsewhere.contains( &acct.name ), now_secs );
        results.push( aq );
        continue;
      }
    }

    // Cache-first guard: use recently-fetched cache without hitting the live API.
    // Prevents API flooding from rapid-succession .usage invocations — test suites and
    // polling scripts commonly invoke .usage every few seconds. Window tightened to 30s
    // for fresher data — note this permits live calls ~4x more often than the prior 120s
    // setting, which had been calibrated against the observed /oauth/usage burst-rate limit.
    // Pitfall: cache-first fires AFTER the G1/G1b/solo gates, so non-owned and
    // occupied-elsewhere accounts are already handled above; `is_current` is resolved.
    const CACHE_FRESH_SECS : u64 = 30;
    if let Some( ( data, age, org_created_at ) ) = read_cached_quota( credential_store, &acct.name, now_secs )
      .filter( |( _, age, _ )| *age <= CACHE_FRESH_SECS )
    {
      if trace { eprintln!( "{}{}  cache-first ({}s old, skipping API)", trace_ts(), acct.name, age ); }
      let ( host, role ) = read_profile_metadata( credential_store, &acct.name );
      let renewal_at     = read_renewal_at( credential_store, &acct.name );
      // Fix(BUG-557): see the G1 branch above — this row is unconditionally cache-backed,
      //   so the verdict must be restored from disk or it is lost for the whole invocation.
      let fallback_reason = read_cached_error( credential_store, &acct.name );
      results.push( AccountQuota
      {
        fallback_reason,
        touched_at_secs : None,
        name                  : acct.name.clone(),
        is_current,
        is_active             : acct.is_active,
        is_occupied_elsewhere : occupied_elsewhere.contains( &acct.name ),
        expires_at_ms         : acct.expires_at_ms,
        result                : Ok( data ),
        account               : None,
        host,
        role,
        renewal_at,
        cached                : true,
        cache_age_secs        : Some( age ),
        // Fix(BUG-327): cache-first branch surfaces cache-backed org_created_at — this is
        //   the primary MRE branch: a warm cache from a prior successful fetch previously
        //   showed "~Renews = ?" despite holding usable countdown data.
        org_created_at,
        is_owned              : true,
        owner,
        claim_lock            : acct.claim_lock,
        reserve               : acct.reserve,
        inference_provider    : acct.inference_provider.clone(),
        tags                  : acct.tags.clone(),
      } );
      continue;
    }

    // Fix(BUG-233): skip both API calls for locally-expired tokens — guaranteed 401 otherwise.
    // Root cause: no pre-flight expiry check; both thread spawn + main-thread HTTP always fired.
    // Pitfall: expires_at_ms is in milliseconds; now_secs is in seconds — divide before comparing.
    let ( result, account ) = if acct.expires_at_ms / 1000 <= now_secs
    {
      if trace { eprintln!( "{}{}  token expired (local) — skipping API calls", trace_ts(), acct.name ); }
      ( Err( "token expired (local)".to_string() ), None )
    }
    else
    {
      if trace
      {
        let creds_path = credential_store.join( format!( "{}.credentials.json", acct.name ) );
        eprintln!( "{}{}  reading {}", trace_ts(), acct.name, creds_path.display() );
      }
      match read_token( credential_store, &acct.name )
      {
        Ok( token ) =>
        {
          // Spawn account fetch in parallel with usage fetch — keeps latency additive-free.
          let token_for_account = token.clone();
          let account_handle = std::thread::spawn( move ||
          {
            claude_quota::fetch_oauth_account( &token_for_account )
          } );

          if trace
          {
            // Fix(audit-trace-slice-boundary)
            // Root cause: `&token[ ..20 ]` panics when byte 20 falls mid-character; the
            //   length guard alone cannot prevent that — a corrupt credentials file with
            //   multi-byte content would crash the whole fetch sweep just for a trace line.
            // Pitfall: walk back to a char boundary instead of falling back to the full
            //   token — the fallback would leak the entire secret into trace output.
            let mut end = 20.min( token.len() );
            while !token.is_char_boundary( end ) { end -= 1; }
            let prefix = &token[ ..end ];
            eprintln!(
              "{}{}  GET {}  token={}...  exp={}",
              trace_ts(),
              acct.name,
              claude_quota::OAUTH_USAGE_URL,
              prefix,
              token_exp_label( acct.expires_at_ms ),
            );
          }
          let r = claude_quota::fetch_oauth_usage( &token ).map_err( |e| e.to_string() );
          let account_data = account_handle.join().ok().and_then( core::result::Result::ok );
          // Fix(BUG-233): billing_type=="none" → cancelled subscription → usage result irrelevant.
          // Root cause: usage fetch returns 429 for cancelled accounts; displaying "rate limited (429)"
          //   is semantically wrong. Override here makes display-layer error_label logic redundant.
          // Pitfall: override only when account fetch SUCCEEDED (account_data is Some); when account
          //   fetch fails (None), usage result stands — subscription state is unknown.
          // Fix(BUG-236): guard also requires r.is_err() — billing_type="none" alone is not
          //   sufficient to conclude "no subscription"; it can appear on non-stripe accounts
          //   (team/enterprise) where the usage API still returns HTTP 200 with valid quota data.
          // Root cause: BUG-233 assumed billing_type="none" ↔ cancelled ↔ usage returns 429.
          //   That holds for genuinely cancelled accounts but not for all billing arrangements.
          // Pitfall: only override when BOTH signals agree (billing says no-sub AND usage errored);
          //   a successful usage response (r=Ok) must be preserved regardless of billing_type.
          // Fix(BUG-557): the reason is now the shared `NO_SUBSCRIPTION_REASON` const, and the
          //   verdict is persisted here rather than dying with `account_data` at process exit.
          // Root cause: this was the *only* place in the program that ever learned an account
          //   was permanently dead, and it wrote nothing to disk — `write_quota_cache` is
          //   reachable only from the `Ok` arm below, so every later cache-rendered
          //   invocation re-derived "healthy" from the last successful snapshot.
          // Pitfall: persist only on this Class-A branch, where both signals agree. A bare
          //   transient error must never reach `write_quota_cache_error` — it would pin a
          //   permanent verdict on a passing condition that the cache-fallback arm below
          //   already renders correctly.
          let r = if account_data.as_ref().is_some_and( |a| a.billing_type == "none" ) && r.is_err()
          {
            claude_profile_core::account::write_quota_cache_error(
              credential_store, &acct.name, super::types::NO_SUBSCRIPTION_REASON,
            );
            Err( super::types::NO_SUBSCRIPTION_REASON.to_string() )
          }
          else { r };
          // Fix(BUG-234): trace the final stored result, not the raw API response.
          // Root cause: trace preceded Class A override — for billing_type="none", raw=Ok but stored=Err.
          // Pitfall: always emit result trace AFTER all result-modifying overrides.
          if trace
          {
            match &r
            {
              Ok( _ )  => eprintln!( "{}{}  result: OK", trace_ts(), acct.name ),
              Err( e ) => eprintln!( "{}{}  result: Err({})", trace_ts(), acct.name, e ),
            }
          }
          ( r, account_data )
        }
        Err( e ) =>
        {
          if trace { eprintln!( "{}{}  cannot read token: {}", trace_ts(), acct.name, e ); }
          ( Err( e ), None )
        }
      }
    };
    // Fix(BUG-591): stamp every failed live attempt, once the result above is final.
    // Root cause: only the Class-A branch wrote anything on failure, so a 429, 5xx, 401/403,
    //   local expiry or unreadable token left select_stalest's attempt key at the last
    //   success, and stalest::K re-picked this account on every tick.
    // Pitfall: the stamp is scheduling state — it must never feed `fallback_reason` or
    //   `last_error`, which would render a passing failure as a permanent one.
    if result.is_err()
    {
      claude_profile_core::account::write_quota_cache_attempt( credential_store, &acct.name );
    }
    // Read host/role from {name}.json — best-effort, empty on missing/parse error.
    let ( host, role ) = read_profile_metadata( credential_store, &acct.name );
    let renewal_at = read_renewal_at( credential_store, &acct.name );
    // Cache write on success; cache read on failure (Feature 033).
    // Fix(BUG-335): cache-fallback Ok conversion (the `Some((data,age))` arm below) discarded
    //   `e`, leaving no way for any render surface to show why a row is stale.
    //   Root cause: the tuple carried (result, cached, cache_age_secs) only — no field existed
    //   to carry the pre-conversion error reason forward.
    //   Pitfall: only THIS arm populates `Some(reason)` — live success and the no-cache-available
    //   sub-arm must stay `None`, since no fallback actually occurred on those paths.
    let ( result, cached, cache_age_secs, fallback_reason, cache_org_created_at ) = match result
    {
      Ok( ref data ) =>
      {
        let h5 = data.five_hour.as_ref().map( |p| ( p.utilization, p.resets_at.as_deref() ) );
        let d7 = data.seven_day.as_ref().map( |p| ( p.utilization, p.resets_at.as_deref() ) );
        let sn = data.seven_day_sonnet.as_ref().map( |p| ( p.utilization, p.resets_at.as_deref() ) );
        claude_profile_core::account::write_quota_cache( credential_store, &acct.name, h5, d7, sn );
        // Fix(BUG-327): persist org_created_at alongside the quota cache write so the 3
        //   non-live branches can surface it on later invocations without a fresh
        //   account-details fetch. Root cause: no call site ever wrote this field to cache.
        //   Pitfall: `ref acc` borrows `account` (does not move it) — the outer `account`
        //   variable is still needed unmoved at this function's final AccountQuota push.
        // TSK-500: conditional write — the value practically never changes, and an
        //   unconditional stamp would re-dirty the tracked file on every sweep,
        //   breaking the zero-tracked-writes property of a successful fetch.
        if let Some( ref acc ) = account
        {
          claude_profile_core::account::write_cache_string_if_changed(
            credential_store, &acct.name, "org_created_at", &acc.org_created_at,
          );
        }
        // Feature 040: append measurement to history ring buffer (AC-01).
        {
          let now_secs = std::time::SystemTime::now()
            .duration_since( std::time::UNIX_EPOCH )
            .map_or( 0, |d| d.as_secs() );
          let hh5 = data.five_hour.as_ref().map( |p| ( p.utilization, p.resets_at.as_deref().unwrap_or( "" ) ) );
          let hd7 = data.seven_day.as_ref().map( |p| ( p.utilization, p.resets_at.as_deref().unwrap_or( "" ) ) );
          let hsn = data.seven_day_sonnet.as_ref().map( |p| ( p.utilization, p.resets_at.as_deref().unwrap_or( "" ) ) );
          claude_profile_core::account::write_history_entry( credential_store, &acct.name, now_secs, hh5, hd7, hsn );
        }
        ( result, false, None, None, None )
      }
      // Fix(BUG-296): auth errors (401, 403) must not fall back to cache — they indicate
      //   credential rejection and must remain Err so should_refresh() can trigger refresh.
      // Root cause: Err(ref _e) matched all errors; cache masking converted 401 Err to
      //   Ok(cached_data), bypassing the 401/403 guard in refresh_predicate.rs:34.
      // Pitfall: only transient errors (5xx, network, timeout) are legitimate cache-fallback
      //   candidates; auth errors are definitive rejections that need credential action.
      // Fix(audit-bare-status-substring): anchored is_http_code() — a transport error whose
      //   free text happens to contain "401" (byte count, timestamp) must still fall back
      //   to cache; see format.rs::is_http_code for root cause and matched forms.
      Err( ref e ) if !is_http_code( e, 401 ) && !is_http_code( e, 403 ) =>
      {
        match read_cached_quota( credential_store, &acct.name, now_secs )
        {
          // Fix(BUG-327): cache-fallback-within-live-fetch branch surfaces cache-backed
          //   org_created_at. Root cause: `account` stays None on this path (the live fetch
          //   errored before any account data existed), so the post-match `account.as_ref()`
          //   read below can never recover it — only the cache tuple carries it here.
          //   Pitfall: merged with the Ok-branch's account-sourced value below via `.or()`,
          //   since only one of the two sources is ever populated for a given account.
          Some( ( data, age, oca ) ) => ( Ok( data ), true, Some( age ), Some( e.clone() ), oca ),
          None                       => ( result, false, None, None, None ),
        }
      }
      Err( _ ) => ( result, false, None, None, None ),
    };
    // Fix(BUG-327): live-fetch branch populates org_created_at directly from the same
    //   `account` the struct-literal field below consumes; computed BEFORE the literal
    //   since `account` is moved by the `account,` shorthand field there. Merged with
    //   `cache_org_created_at` for the Err-fallback sub-branch, where `account` stays None.
    let org_created_at = account.as_ref().map( |a| a.org_created_at.clone() ).or( cache_org_created_at );
    results.push( AccountQuota
    {
      name                  : acct.name.clone(),
      is_current,
      is_active             : acct.is_active,
      fallback_reason,
      touched_at_secs : None,
      is_occupied_elsewhere : occupied_elsewhere.contains( &acct.name ),
      expires_at_ms         : acct.expires_at_ms,
      result,
      account,
      host,
      role,
      renewal_at,
      cached,
      cache_age_secs,
      org_created_at,
      is_owned              : true,
      owner,
      claim_lock            : acct.claim_lock,
      reserve               : acct.reserve,
      inference_provider    : acct.inference_provider.clone(),
      tags                  : acct.tags.clone(),
    } );
  }

  inject_synthetic_row_if_needed( &mut results, live_token, live_creds_file );
  results
}

/// Enumerate all saved accounts and fetch their live quota data.
///
/// Calls `account::list()` to enumerate the credential store, then delegates
/// to `fetch_quota_for_list()` for the HTTP fetch loop.
/// Signature kept stable — callers that need a pre-filtered account list should
/// call `fetch_quota_for_list()` directly.
#[ cfg_attr( not( unix ), allow( dead_code ) ) ]
pub( crate ) fn fetch_all_quota(
  credential_store : &std::path::Path,
  live_creds_file  : &std::path::Path,
  stagger          : bool,
  trace            : bool,
  solo             : bool,
) -> Result< Vec< AccountQuota >, ErrorData >
{
  let accounts = crate::account::list( credential_store )
    .map_err( |e| ErrorData::new(
      ErrorCode::InternalError,
      format!( "cannot read credential store: {e}" ),
    ) )?;
  Ok( fetch_quota_for_list( &accounts, credential_store, live_creds_file, stagger, trace, solo, None ) )
}

/// Prepend a synthetic current-session row when no stored account matches the live token.
///
/// Reads `~/.claude.json` for the email address to use as the row name; falls back to
/// `"(current session)"` if the file is absent or `emailAddress` is empty.
/// No-op when `live_token` is `None` or any row in `results` is already current.
fn inject_synthetic_row_if_needed(
  results         : &mut Vec< AccountQuota >,
  live_token      : Option< String >,
  live_creds_file : &std::path::Path,
)
{
  if results.iter().any( |r| r.is_current ) { return; }
  let Some( token ) = live_token else { return; };
  let synthetic_name = live_creds_file.parent()
    .and_then( |p| p.parent() )
    .map( |home| home.join( ".claude.json" ) )
    .and_then( |p| std::fs::read_to_string( p ).ok() )
    .and_then( |s| crate::account::parse_string_field( &s, "emailAddress" ) )
    .filter( |e| !e.is_empty() )
    .unwrap_or_else( || "(current session)".to_string() );
  let expires_at_ms = parse_u64_field( live_creds_file, "expiresAt" ).unwrap_or( 0 );
  let result        = claude_quota::fetch_oauth_usage( &token ).map_err( |e| e.to_string() );
  let account       = claude_quota::fetch_oauth_account( &token ).ok();
  // Fix(BUG-327): synthetic-row live fetch populates org_created_at directly from `account`.
  let org_created_at = account.as_ref().map( |a| a.org_created_at.clone() );
  inject_synthetic_if_new( results, AccountQuota
  {
    fallback_reason : None,
    touched_at_secs : None,
    name                  : synthetic_name,
    is_current            : true,
    is_active             : false,
    is_occupied_elsewhere : false,
    expires_at_ms,
    result,
    account,
    host                  : String::new(),
    role                  : String::new(),
    renewal_at            : None,
    cached                : false,
    cache_age_secs        : None,
    org_created_at,
    is_owned              : true,
    owner                 : String::new(),
    claim_lock            : false,
    reserve               : false,
    inference_provider    : String::new(),
    tags                  : Vec::new(),
  } );
}

// ── Solo-gate approximation helper ───────────────────────────────────────────

/// Return cache-backed `AccountQuota` for an account bypassed by the solo gate.
///
/// Reads quota cache and history from the credential store, runs polynomial
/// approximation (Feature 040) for each period independently when ≥2 history
/// entries exist, and returns `AccountQuota` with `cached=true`.
/// When no cache entry exists the result field is `Err("no cache")`.
///
/// This is the sole permitted source of non-live data when `solo::1` is active —
/// no caller may read cache files directly for solo-skipped accounts.
fn approximate_quota(
  acct                  : &crate::account::Account,
  credential_store      : &std::path::Path,
  is_current            : bool,
  is_occupied_elsewhere : bool,
  now_secs              : u64,
) -> AccountQuota
{
  let ( host, role ) = read_profile_metadata( credential_store, &acct.name );
  let renewal_at     = read_renewal_at( credential_store, &acct.name );
  let owner          = claude_profile_core::account::read_owner( credential_store, &acct.name );
  let ( result, cached, cache_age_secs, org_created_at ) = match read_cached_quota( credential_store, &acct.name, now_secs )
  {
    Some( ( data, age, oca ) ) => ( Ok( data ), true, Some( age ), oca ),
    None                       => ( Err( "no cache".to_string() ), false, None, None ),
  };
  // Fix(BUG-557): see the G1 branch in `fetch_quota_for_list` — this is the third
  //   `account: None` + `result: Ok(cached)` construction site (solo-skip / stale-skip /
  //   G1b occupied-elsewhere), and the one the `stalest::K` reducer routes most rows
  //   through, so it is where a dead account stayed 🟢 for days at a time.
  let fallback_reason = if cached { read_cached_error( credential_store, &acct.name ) } else { None };
  AccountQuota
  {
    fallback_reason,
    touched_at_secs : None,
    name                  : acct.name.clone(),
    is_current,
    is_active             : acct.is_active,
    is_occupied_elsewhere,
    expires_at_ms         : acct.expires_at_ms,
    result,
    account               : None,
    host,
    role,
    renewal_at,
    cached,
    cache_age_secs,
    // Fix(BUG-327): approximate_quota (solo-skip / G1b occupied-elsewhere) surfaces
    //   cache-backed org_created_at.
    org_created_at,
    is_owned              : true,
    owner,
    claim_lock            : acct.claim_lock,
    reserve               : acct.reserve,
    inference_provider    : acct.inference_provider.clone(),
    tags                  : acct.tags.clone(),
  }
}

// ── Profile metadata reader ───────────────────────────────────────────────────

/// Read `host` and `role` from `{name}.json` in the credential store.
///
/// Returns `(String::new(), String::new())` when the file is absent or unparseable —
/// profile metadata is always optional (AC-09 from `docs/feature/029_account_host_metadata.md`).
fn read_profile_metadata( credential_store : &std::path::Path, name : &str ) -> ( String, String )
{
  let path = credential_store.join( format!( "{name}.json" ) );
  let Ok( text ) = std::fs::read_to_string( &path ) else { return ( String::new(), String::new() ) };
  let host = crate::account::parse_string_field( &text, "host" ).unwrap_or_default();
  let role = crate::account::parse_string_field( &text, "role" ).unwrap_or_default();
  ( host, role )
}

/// Read `_renewal_at` from `{name}.json` in the credential store.
///
/// Returns `None` when the file is absent or `_renewal_at` is missing/unparseable.
/// The field is written by `.account.renewal` and must survive round-trips through `save()`.
fn read_renewal_at( credential_store : &std::path::Path, name : &str ) -> Option< String >
{
  let path = credential_store.join( format!( "{name}.json" ) );
  let text = std::fs::read_to_string( &path ).ok()?;
  crate::account::parse_string_field( &text, "_renewal_at" )
}

// ── Numeric JSON field parsers ────────────────────────────────────────────────

/// Parse a raw numeric JSON field from a string without an external JSON parser.
///
/// Finds `"key":` by string scan and parses the immediately following run of
/// ASCII digits as `u64`. Returns `None` on a missing key or non-numeric value.
/// Works for both flat (`{"key":N}`) and nested (`{"outer":{"key":N}}`) JSON.
pub fn parse_u64_from_str( s : &str, key : &str ) -> Option< u64 >
{
  let needle = format!( "\"{key}\":" );
  let start  = s.find( &needle )? + needle.len();
  let rest   = s[ start.. ].trim_start();
  let end    = rest.find( |c : char| !c.is_ascii_digit() ).unwrap_or( rest.len() );
  rest[ ..end ].parse().ok()
}

/// Parse a raw numeric JSON field from a file without an external JSON parser.
///
/// Reads the file at `path` then delegates to `parse_u64_from_str`. Returns `None`
/// on any I/O error, missing key, or non-numeric value.
fn parse_u64_field( path : &std::path::Path, key : &str ) -> Option< u64 >
{
  let s = std::fs::read_to_string( path ).ok()?;
  parse_u64_from_str( &s, key )
}
