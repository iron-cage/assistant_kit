//! `claude_quota` — Anthropic API quota HTTP transports.
//!
//! Provides rate-limit header types and OAuth usage endpoint types as library
//! types (always available), with network functions gated behind the `enabled` feature.
//!
//! # Feature Flags
//!
//! | Feature   | Adds                                                    | Extra dep |
//! |-----------|---------------------------------------------------------|-----------|
//! | (none)    | `RateLimitData`, `OauthUsageData`, `OauthAccountData`, `MembershipRaw`, `ClaudeCliRolesData`, `PeriodUsage`, `QuotaError` | — |
//! | (none)    | `parse_headers`, `parse_oauth_usage`, `parse_oauth_account`, `parse_claude_cli_roles`, `select_membership_index`, `iso_to_unix_secs` | — |
//! | `enabled` | `fetch_rate_limits(token)`, `fetch_oauth_usage(token)`, `fetch_oauth_account(token)`, `fetch_claude_cli_roles(token)` | `ureq` |
//!
//! # Testability
//!
//! [`parse_headers`] accepts `Fn(&str) -> Option<String>` so unit tests pass a
//! `HashMap`-backed closure — no live network, no `ureq` in dev-dependencies.
//! [`parse_oauth_usage`] operates on a raw `&str` body for the same reason.
//! The `fetch_*` transports themselves are testable through [`BASE_URL_ENV`]:
//! point it at a real loopback HTTP server and every fetch hits that server
//! with the production path, headers, and body (`tests/base_url_seam_test.rs`).

use std::fmt;

// ── Constants ─────────────────────────────────────────────────────────────────

/// Anthropic messages endpoint used for quota checks.
pub const API_URL : &str = "https://api.anthropic.com/v1/messages";

/// OAuth beta header value — must match the Claude binary's OAuth implementation.
///
/// # Pitfall
///
/// This string is not documented in public Anthropic API docs; it was discovered
/// via `strings $(which claude)`. If live tests fail with "OAuth authentication is
/// currently not supported", the Claude binary was updated. Re-run
/// `strings $(which claude) | grep oauth` to find the new value.
pub const ANTHROPIC_BETA    : &str = "oauth-2025-04-20";

/// Anthropic API version header value.
pub const ANTHROPIC_VERSION : &str = "2023-06-01";

/// Env var overriding the API origin (scheme + host + port) — the test seam
/// for all `fetch_*` transports.
///
/// Unset (production): every fetch targets the hardcoded `api.anthropic.com`
/// endpoint constants unchanged. Set to a local listener origin (e.g.
/// `http://127.0.0.1:41623`): each endpoint's path/query is grafted onto that
/// origin, so a real local HTTP server observes the same paths, headers, and
/// bodies the live API would. `https_only` is relaxed ONLY when the override
/// is plaintext loopback — see [`fetch_rate_limits`] and the agent builder.
pub const BASE_URL_ENV : &str = "CLAUDE_QUOTA_BASE_URL";

// ── RateLimitData ─────────────────────────────────────────────────────────────

/// Rate-limit utilization data parsed from Anthropic API response headers.
///
/// # Fix(BUG-004)
///
/// Root cause: the API only reports per-window detail headers (`5h-*`/`7d-*`)
/// for whichever window is the current `representative-claim`; the other
/// window's headers are absent from an otherwise-healthy HTTP 200. The window
/// fields are therefore `Option`, not unconditionally present.
/// Pitfall: `status` remains the one field confirmed always present — do not
/// make it `Option` too; that would hide genuine `MissingHeader` failures.
#[ derive( Debug ) ]
pub struct RateLimitData
{
  /// 5-hour session window utilization (0.0–1.0). `None` when the 5-hour
  /// window is not the current representative claim.
  pub utilization_5h : Option< f64 >,
  /// 5-hour session window reset time (Unix timestamp, seconds). `None` when
  /// the 5-hour window is not the current representative claim.
  pub reset_5h       : Option< u64 >,
  /// 7-day all-model utilization (0.0–1.0). `None` when the 7-day window is
  /// not the current representative claim.
  pub utilization_7d : Option< f64 >,
  /// 7-day all-model reset time (Unix timestamp, seconds). `None` when the
  /// 7-day window is not the current representative claim.
  pub reset_7d       : Option< u64 >,
  /// Rate-limit status: `allowed`, `allowed_warning`, or `rejected`. Always
  /// present regardless of which window is the representative claim.
  pub status         : String,
}

// ── QuotaError ────────────────────────────────────────────────────────────────

/// Errors produced by the quota HTTP transport.
#[ derive( Debug ) ]
pub enum QuotaError
{
  /// HTTP transport failure (network error, TLS error, etc.).
  HttpTransport( String ),
  /// The server answered with a non-success HTTP status (>= 400).
  ///
  /// Fix(audit-stringly-http-status)
  /// Root cause: HTTP failures were folded into `HttpTransport`'s free-text
  /// message, so consumers had to sniff `"401"`/`"429"` substrings out of
  /// arbitrary transport prose — a raw byte count or URL fragment could
  /// false-match.
  /// Pitfall: the `Display` form `HTTP NNN` is a stable contract consumed by
  /// retry/refresh predicates; match on this variant (or the anchored prefix
  /// `"HTTP "`), never on a bare code substring.
  HttpStatus( u16 ),
  /// A required rate-limit header was absent from the API response.
  MissingHeader( String ),
  /// A required rate-limit header was present but could not be parsed.
  MalformedHeader( String ),
  /// The OAuth usage JSON response was absent or a required field was missing/malformed.
  /// The inner `String` names the missing or malformed field (e.g. `"utilization"`).
  ResponseParse( String ),
}

impl fmt::Display for QuotaError
{
  #[ inline ]
  fn fmt( &self, f : &mut fmt::Formatter< '_ > ) -> fmt::Result
  {
    match self
    {
      Self::HttpTransport( msg ) =>
        write!( f, "HTTP transport error: {msg}" ),
      Self::HttpStatus( code ) =>
        write!( f, "HTTP {code}" ),
      Self::MissingHeader( name ) =>
        write!( f, "rate-limit header missing: {name}" ),
      Self::MalformedHeader( ctx ) =>
        write!( f, "rate-limit header malformed: {ctx}" ),
      Self::ResponseParse( field ) =>
        write!( f, "OAuth usage response parse error: missing or malformed field '{field}'" ),
    }
  }
}

impl std::error::Error for QuotaError {}

// ── parse_headers ─────────────────────────────────────────────────────────────

/// Parse rate-limit utilization headers using a closure-based header accessor.
///
/// Accepts `Fn(&str) -> Option<String>` (owned) so callers can pass either a live
/// `|name| resp.header(name).map(str::to_string)` or a test `HashMap`-backed
/// closure — no network access required for unit tests.
///
/// The owned-return design avoids lifetime coupling between the header-accessor
/// return value and either the header-name input or the live HTTP response object.
///
/// Only `status` is unconditionally required. The four window-specific headers
/// (`5h-*`/`7d-*`) are each independently optional: the API reports detailed
/// headers only for whichever window is the current `representative-claim`,
/// omitting the other window's pair entirely — see `# Fix(BUG-004)` below.
///
/// # Fix(BUG-004)
///
/// Root cause: every header, including the two window-specific pairs, was
/// fetched via a hard-failing `require()`, so a real, healthy HTTP 200 whose
/// representative claim is one window (and therefore omits the other
/// window's headers) was indistinguishable from a malformed response.
/// Pitfall: absence and corruption must stay distinct failure modes — a
/// present-but-unparseable window header still returns `MalformedHeader`;
/// only a genuinely absent window header returns `None` instead of erroring.
///
/// # Errors
///
/// Returns [`QuotaError::MissingHeader`] if `status` is absent, or
/// [`QuotaError::MalformedHeader`] if a present header (required or optional)
/// cannot be parsed.
#[ inline ]
// The rate-limit locals mirror their header names and differ only by window suffix
// (utilization_5h / utilization_7d); renaming them apart would break that correspondence.
#[ allow( clippy::similar_names ) ]
pub fn parse_headers< F >( get : F ) -> Result< RateLimitData, QuotaError >
where
  F : Fn( &str ) -> Option< String >,
{
  let require = |name : &str| -> Result< String, QuotaError >
  {
    get( name ).ok_or_else( || QuotaError::MissingHeader( name.to_string() ) )
  };

  // Absent → None; present-but-unparseable → Err(MalformedHeader) via the
  // `.map(...).transpose()?` below. Never hard-errors on absence alone —
  // that tolerance is this fix's entire point.
  let utilization_5h = get( "anthropic-ratelimit-unified-5h-utilization" )
    .map( |v| v.parse::< f64 >().map_err( |e| QuotaError::MalformedHeader( format!( "5h-utilization: {e}" ) ) ) )
    .transpose()?;
  let reset_5h = get( "anthropic-ratelimit-unified-5h-reset" )
    .map( |v| v.parse::< u64 >().map_err( |e| QuotaError::MalformedHeader( format!( "5h-reset: {e}" ) ) ) )
    .transpose()?;
  let utilization_7d = get( "anthropic-ratelimit-unified-7d-utilization" )
    .map( |v| v.parse::< f64 >().map_err( |e| QuotaError::MalformedHeader( format!( "7d-utilization: {e}" ) ) ) )
    .transpose()?;
  let reset_7d = get( "anthropic-ratelimit-unified-7d-reset" )
    .map( |v| v.parse::< u64 >().map_err( |e| QuotaError::MalformedHeader( format!( "7d-reset: {e}" ) ) ) )
    .transpose()?;
  let status = require( "anthropic-ratelimit-unified-status" )?;

  Ok( RateLimitData
  {
    utilization_5h,
    reset_5h,
    utilization_7d,
    reset_7d,
    status,
  } )
}

// ── resolved_url ─────────────────────────────────────────────────────────────

/// Resolve an endpoint URL against the optional [`BASE_URL_ENV`] override.
///
/// Env unset: returns `url` unchanged. Env set: swaps scheme+host for the
/// override origin while preserving the endpoint's path — a seam test's local
/// server receives `GET /api/oauth/usage` exactly as the live API would.
#[ cfg( feature = "enabled" ) ]
fn resolved_url( url : &str ) -> String
{
  let Ok( base ) = std::env::var( BASE_URL_ENV ) else { return url.to_string(); };
  let path_start = url.find( "://" )
    .map( | i | i + 3 )
    .and_then( | host | url[ host.. ].find( '/' ).map( | p | host + p ) );
  match path_start
  {
    Some( p ) => format!( "{}{}", base.trim_end_matches( '/' ), &url[ p.. ] ),
    None => base,
  }
}

/// True only when [`BASE_URL_ENV`] points at a plaintext loopback origin —
/// the sole case where the agent's `https_only` guard is relaxed.
///
/// A non-loopback `http://` override stays rejected: these requests carry a
/// live OAuth token, and the seam must never silently downgrade transport
/// security toward a remote host.
#[ cfg( feature = "enabled" ) ]
fn loopback_http_override() -> bool
{
  let Ok( base ) = std::env::var( BASE_URL_ENV ) else { return false; };
  let Some( rest ) = base.strip_prefix( "http://" ) else { return false; };
  let host = rest.split( [ ':', '/' ] ).next().unwrap_or( "" );
  host == "localhost" || host.starts_with( "127." )
}

// ── http_agent ───────────────────────────────────────────────────────────────

/// Build an HTTP agent with explicit timeouts on every request phase.
///
/// # Fix(BUG-172)
///
/// Root cause: bare ureq convenience functions use the global agent whose
/// `timeout_recv_body` defaults to `None` (indefinite), causing ~75–99s hangs when
/// a server TCP-connects but stalls the response body.
/// Pitfall: all new HTTP call sites must use this helper, not bare ureq calls.
///
/// # Fix(audit-http-stall-gaps)
///
/// Root cause: only connect and body-receive were bounded — a server that
/// accepted the TCP connection but stalled before sending response *headers*
/// (or stalled the request send) hung the fetch indefinitely, since
/// `timeout_recv_body` starts counting only after headers arrive.
/// Pitfall: per-phase timeouts never cover phases you didn't name;
/// `timeout_global` is the backstop that bounds the whole call regardless of
/// which phase stalls. `https_only` additionally refuses accidental plaintext
/// `http://` URLs — these requests carry a live OAuth token. The single
/// exception: a plaintext *loopback* [`BASE_URL_ENV`] override (seam tests
/// against a local server) — see [`loopback_http_override`].
#[ cfg( feature = "enabled" ) ]
#[ inline ]
fn http_agent() -> ureq::Agent
{
  let config = ureq::Agent::config_builder()
    .https_only( !loopback_http_override() )
    .timeout_global( Some( core::time::Duration::from_secs( 30 ) ) )
    .timeout_recv_response( Some( core::time::Duration::from_secs( 10 ) ) )
    .timeout_recv_body( Some( core::time::Duration::from_secs( 10 ) ) )
    .timeout_connect( Some( core::time::Duration::from_secs( 5 ) ) )
    .http_status_as_error( false )
    .build();
  ureq::Agent::new_with_config( config )
}

// ── fetch_rate_limits ─────────────────────────────────────────────────────────

/// Fetch rate-limit utilization data from the Anthropic API.
///
/// Makes a lightweight `POST /v1/messages` (`max_tokens: 1`) using the provided
/// OAuth access token. The aggregate `status` header is returned on **all**
/// responses, including HTTP error codes — `http_status_as_error(false)` on
/// the agent ensures 4xx/5xx responses return `Ok(resp)` so headers are always
/// accessible. The two per-window header pairs (`5h-*`/`7d-*`) are each
/// conditional on that window being the current representative claim — see
/// [`parse_headers`]'s `# Fix(BUG-004)`.
///
/// # Fix(issue-oauth-beta-stale)
///
/// Root cause: the `anthropic-beta` value `oauth-2023-09-22` was stale; the API
/// rejected it with 401 ("OAuth authentication is currently not supported"), so
/// rate-limit headers were never returned.
/// Pitfall: the beta string is not in public docs — confirm via
/// `strings $(which claude) | grep oauth` whenever Claude Code updates.
///
/// # Errors
///
/// Returns [`QuotaError::HttpTransport`] on network failure, or parsing errors
/// from [`parse_headers`] if `status` is absent or a present header is malformed.
#[ cfg( feature = "enabled" ) ]
#[ inline ]
pub fn fetch_rate_limits( token : &str ) -> Result< RateLimitData, QuotaError >
{
  let body = r#"{"model":"claude-haiku-4-5-20251001","max_tokens":1,"messages":[{"role":"user","content":"quota"}]}"#;

  let resp = http_agent()
    .post( &resolved_url( API_URL ) )
    .header( "Authorization",     &format!( "Bearer {token}" ) )
    .header( "anthropic-beta",    ANTHROPIC_BETA )
    .header( "anthropic-version", ANTHROPIC_VERSION )
    .header( "Content-Type",      "application/json" )
    .send( body )
    .map_err( |e| QuotaError::HttpTransport( e.to_string() ) )?;

  // The aggregate `status` header is present on ALL responses, including HTTP
  // error codes; http_status_as_error(false) on the agent ensures 4xx/5xx
  // responses return Ok(resp) so it's always accessible regardless of HTTP
  // status. The two per-window pairs are conditional — see parse_headers().
  parse_headers( |name|
    resp.headers().get( name )
      .and_then( |v| v.to_str().ok() )
      .map( str::to_string )
  )
}

// ── OauthUsageData / PeriodUsage ──────────────────────────────────────────────

/// OAuth usage URL — GET endpoint returning per-period quota buckets.
pub const OAUTH_USAGE_URL : &str = "https://api.anthropic.com/api/oauth/usage";

/// Per-period quota bucket from the OAuth usage endpoint.
///
/// `utilization` is 0.0–100.0 (consumed percent).
/// `resets_at` is an ISO-8601 UTC string (may be `None` if the server returns `null`).
#[ derive( Debug ) ]
pub struct PeriodUsage
{
  /// Consumed quota as a percentage (0.0–100.0).
  pub utilization : f64,
  /// ISO-8601 UTC reset timestamp, e.g. `"2026-05-20T04:00:00+00:00"`. `None` when server returns `null`.
  pub resets_at   : Option< String >,
}

/// Response from `GET /api/oauth/usage` — three period buckets.
///
/// Each field is `None` when the server returns `null` (e.g. for non-subscription accounts).
#[ derive( Debug ) ]
pub struct OauthUsageData
{
  /// 5-hour session quota bucket.
  pub five_hour        : Option< PeriodUsage >,
  /// 7-day all-model quota bucket.
  pub seven_day        : Option< PeriodUsage >,
  /// 7-day Sonnet-only quota bucket.
  pub seven_day_sonnet : Option< PeriodUsage >,
}

// ── iso_to_unix_secs ──────────────────────────────────────────────────────────

/// Convert an ISO-8601 UTC timestamp to Unix seconds.
///
/// Parses `"YYYY-MM-DDTHH:MM:SS[.ffffff][+HH:MM|Z]"` using hand-rolled Gregorian
/// calendar arithmetic — no external dependencies.
///
/// Only the date part (`YYYY-MM-DD`) and the time part (`HH:MM:SS`) are used;
/// fractional seconds and UTC offset are ignored (offset is assumed to be `+00:00`
/// for quota-reset purposes — all Anthropic timestamps are UTC).
///
/// Returns `None` on any parse failure (wrong format, non-numeric fields, etc.).
#[ inline ]
#[ must_use ]
pub fn iso_to_unix_secs( s : &str ) -> Option< u64 >
{
  // Require at least "YYYY-MM-DDTHH:MM:SS" (19 chars)
  if s.len() < 19 { return None; }

  // Split on 'T'
  let t_pos = s.find( 'T' )?;
  let date_part = &s[ ..t_pos ];
  let time_part = &s[ t_pos + 1 .. ];

  // Parse date: "YYYY-MM-DD" — .get() guards: fixed byte offsets panic
  // mid-char on multibyte input (e.g. fullwidth digits); return None instead.
  if date_part.len() < 10 { return None; }
  let year  = date_part.get( 0..4 )?.parse::< u64 >().ok()?;
  let month = date_part.get( 5..7 )?.parse::< u64 >().ok()?;
  let day   = date_part.get( 8..10 )?.parse::< u64 >().ok()?;
  if !( 1..=12 ).contains( &month ) || !( 1..=31 ).contains( &day ) { return None; }

  // Parse time: "HH:MM:SS" — ignore fractional seconds and timezone
  if time_part.len() < 8 { return None; }
  let hour = time_part.get( 0..2 )?.parse::< u64 >().ok()?;
  let min  = time_part.get( 3..5 )?.parse::< u64 >().ok()?;
  let sec  = time_part.get( 6..8 )?.parse::< u64 >().ok()?;
  if hour > 23 || min > 59 || sec > 59 { return None; }

  // Days from 1970-01-01 to YYYY-01-01
  let is_leap = |y : u64| ( y % 4 == 0 && y % 100 != 0 ) || y % 400 == 0;
  let mut days : u64 = 0;
  for y in 1970..year
  {
    days += if is_leap( y ) { 366 } else { 365 };
  }

  // Days for completed months in this year
  let days_in_month = [ 31u64, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 ];
  for m in 1..month
  {
    let extra = u64::from( m == 2 && is_leap( year ) );
    days += days_in_month[ usize::try_from( m - 1 ).unwrap_or( 0 ) ] + extra;
  }

  days += day - 1;

  Some( days * 86_400 + hour * 3_600 + min * 60 + sec )
}

// ── parse_oauth_usage ─────────────────────────────────────────────────────────

/// Parse the body of `GET /api/oauth/usage` into [`OauthUsageData`].
///
/// Uses string-needle scanning (no `serde_json`) so it is always available
/// regardless of feature flags.
///
/// # Errors
///
/// Returns [`QuotaError::ResponseParse`] if the body does not contain the
/// expected top-level keys, or a present period object is missing the required
/// `"utilization"` field or contains a non-numeric value.
#[ inline ]
pub fn parse_oauth_usage( body : &str ) -> Result< OauthUsageData, QuotaError >
{
  // Body must contain at least one of the three period keys.
  // Invalid JSON (e.g. "not json") will fail to find any needle → ResponseParse.
  if !body.contains( "\"five_hour\"" )
    && !body.contains( "\"seven_day\"" )
    && !body.contains( "\"seven_day_sonnet\"" )
  {
    return Err( QuotaError::ResponseParse( "five_hour/seven_day/seven_day_sonnet".to_string() ) );
  }

  let five_hour        = parse_period( body, "five_hour" )?;
  let seven_day        = parse_period( body, "seven_day" )?;
  let seven_day_sonnet = parse_period( body, "seven_day_sonnet" )?;

  // Phase 2: limits-array fallback — runs only when Phase 1 returned None.
  // Handles post-2026-06-25 API format where `seven_day_sonnet` is permanently null.
  // When Anthropic re-enables per-model `limits` entries, this auto-populates the field.
  let seven_day_sonnet = seven_day_sonnet
    .or_else( || scan_limits_for_kind( body, &[ "weekly_sonnet", "sonnet" ] ) );

  Ok( OauthUsageData { five_hour, seven_day, seven_day_sonnet } )
}

/// Extract a `{...}` object block from the start of `s` using brace counting.
///
/// `s` must start with `'{'`. Returns the slice `s[..end]` including both braces,
/// or `None` if the input doesn't start with `'{'` or has unmatched braces.
///
/// Fix(BUG-002)
/// Root cause: the brace-depth scan counted every `{`/`}` character in `s`,
/// including ones inside a quoted field value, with no string-literal
/// tracking — an in-string `}` desynchronized `depth`, truncating the
/// returned slice before the object's real closing brace.
/// Pitfall: brace-depth counting alone is not sufficient to find a JSON
/// object's boundary — without also tracking string-literal state (quote
/// toggling with backslash-escape lookahead), a bracket character inside a
/// quoted field value is misread as a structural delimiter.
fn extract_object_block( s : &str ) -> Option< &str >
{
  if !s.starts_with( '{' ) { return None; }
  let mut depth       = 0_i32;
  let mut in_string   = false;
  let mut escape_next = false;
  for ( i, c ) in s.char_indices()
  {
    if escape_next
    {
      escape_next = false;
      continue;
    }
    match c
    {
      '\\' if in_string => escape_next = true,
      '"' => in_string = !in_string,
      '{' if !in_string => depth += 1,
      '}' if !in_string =>
      {
        depth -= 1;
        if depth == 0 { return Some( &s[ ..=i ] ); }
      }
      _ => {}
    }
  }
  None
}

/// Locate `"key"` used as a JSON object key and return the text after its colon.
///
/// Tolerates whitespace between the closing quote and the colon (`"key" : value`)
/// and requires the colon to actually follow — a quoted occurrence of `key` as a
/// *value* (no colon after it) is skipped instead of being misread as the key.
///
/// Fix(audit-needle-colon-coupling)
/// Root cause: every scanner searched for the fused needle `"key":`, so a body
/// serialized with whitespace before the colon — valid JSON — made required
/// fields invisible, and a string *value* equal to `"key":`-shaped text could
/// false-match.
/// Pitfall: needle scanning must anchor on the quoted key token and then parse
/// the separator; fusing the colon into the needle couples the parser to one
/// serializer's spacing.
fn after_key< 'a >( block : &'a str, key : &str ) -> Option< &'a str >
{
  let quoted = format!( "\"{key}\"" );
  let mut search = block;
  loop
  {
    let pos  = search.find( quoted.as_str() )?;
    let rest = &search[ pos + quoted.len() .. ];
    if let Some( value ) = rest.trim_start().strip_prefix( ':' )
    {
      return Some( value );
    }
    search = rest;
  }
}

/// Extract a single period bucket from the usage JSON body.
///
/// Finds the `"key"` field, inspects the value:
/// - `null` → `None`
/// - `{...}` block → parse `utilization` (required) and `resets_at` (optional)
///
/// Returns `Err(ResponseParse)` if `utilization` is missing or non-numeric,
/// or if the JSON structure is unexpected.
fn parse_period( body : &str, key : &str ) -> Result< Option< PeriodUsage >, QuotaError >
{
  let value_start = after_key( body, key )
    .ok_or_else( || QuotaError::ResponseParse( key.to_string() ) )?
    .trim_start();

  // null → None
  if value_start.starts_with( "null" )
  {
    return Ok( None );
  }

  // Must be an object starting with '{'
  if !value_start.starts_with( '{' )
  {
    return Err( QuotaError::ResponseParse( format!( "{key}: expected object or null" ) ) );
  }

  let block = extract_object_block( value_start )
    .ok_or_else( || QuotaError::ResponseParse( format!( "{key}: unclosed object" ) ) )?;

  // Parse `utilization` (required f64)
  let utilization = parse_f64_in_block( block, "utilization" )
    .ok_or_else( || QuotaError::ResponseParse( format!( "{key}.utilization" ) ) )?;

  // Parse `resets_at` (optional string; may be null)
  let resets_at = parse_optional_string_in_block( block, "resets_at" );

  Ok( Some( PeriodUsage { utilization, resets_at } ) )
}

/// Find and parse a `f64` value for `"key":` inside a JSON object fragment.
///
/// Returns `None` if the key is absent or the value is not a valid `f64`.
fn parse_f64_in_block( block : &str, key : &str ) -> Option< f64 >
{
  let value = after_key( block, key )?.trim_start();

  // Reject string values (start with '"')
  if value.starts_with( '"' ) { return None; }

  // Collect leading numeric characters: digits, '.', '-', 'e', 'E', '+'
  let end = value
    .find( |c : char| !c.is_ascii_digit() && c != '.' && c != '-' && c != 'e' && c != 'E' && c != '+' )
    .unwrap_or( value.len() );
  value[ ..end ].parse::< f64 >().ok()
}

/// Find and parse an optional string value for `"key":` inside a JSON object fragment.
///
/// Returns `None` if the key is absent, the value is `null`, or parsing fails.
fn parse_optional_string_in_block( block : &str, key : &str ) -> Option< String >
{
  let value = after_key( block, key )?.trim_start();

  // null → None
  if value.starts_with( "null" ) { return None; }

  // String value — extract until closing '"' (simple, no escape handling needed for timestamps)
  if let Some( inner ) = value.strip_prefix( '"' )
  {
    let end = inner.find( '"' )?;
    return Some( inner[ ..end ].to_string() );
  }

  None
}

/// Scan the `"limits":[...]` array for a quota boundary whose `"kind"` or `"scope"` field
/// value contains any of the given needles.
///
/// Returns the first match as a [`PeriodUsage`]:
/// - `utilization` = `"percent"` value cast to `f64` (both fields measure consumed %, 0–100)
/// - `resets_at`   = `"resets_at"` string value (`None` when absent or `null`)
///
/// Returns `None` when the `limits` key is absent, the array is empty, or no entry matches.
fn scan_limits_for_kind( body : &str, kind_needles : &[ &str ] ) -> Option< PeriodUsage >
{
  let after = after_key( body, "limits" )?.trim_start();
  if !after.starts_with( '[' ) { return None; }

  // Walk the array: extract each {...} object block
  let mut rest = after[ 1.. ].trim_start(); // skip '['
  loop
  {
    rest = rest.trim_start();
    if rest.starts_with( ']' ) || rest.is_empty() { break; }
    if rest.starts_with( ',' ) { rest = &rest[ 1.. ]; continue; }

    let block = extract_object_block( rest )?;
    rest      = &rest[ block.len().. ];

    // Check if "kind" or "scope" value contains any needle
    let kind_val  = parse_optional_string_in_block( block, "kind"  ).unwrap_or_default();
    let scope_val = parse_optional_string_in_block( block, "scope" ).unwrap_or_default();
    let matched   = kind_needles
      .iter()
      .any( |n| kind_val.contains( *n ) || scope_val.contains( *n ) );
    if !matched { continue; }

    // Extract percent as utilization (cast — same scale: 0–100 consumed %)
    let utilization = parse_f64_in_block( block, "percent" )?;
    let resets_at   = parse_optional_string_in_block( block, "resets_at" );
    return Some( PeriodUsage { utilization, resets_at } );
  }
  None
}

// ── fetch_oauth_usage ─────────────────────────────────────────────────────────

/// Fetch OAuth usage data from the Anthropic API.
///
/// Makes a `GET /api/oauth/usage` request using the provided OAuth access token.
///
/// # Errors
///
/// Returns [`QuotaError::HttpTransport`] on network failure, or
/// [`QuotaError::ResponseParse`] if the response body cannot be parsed.
#[ cfg( feature = "enabled" ) ]
#[ inline ]
pub fn fetch_oauth_usage( token : &str ) -> Result< OauthUsageData, QuotaError >
{
  let mut resp = http_agent()
    .get( &resolved_url( OAUTH_USAGE_URL ) )
    .header( "Authorization", &format!( "Bearer {token}" ) )
    .call()
    .map_err( |e| QuotaError::HttpTransport( e.to_string() ) )?;

  let status = resp.status().as_u16();
  if status >= 400
  {
    return Err( QuotaError::HttpStatus( status ) );
  }

  let body = resp
    .body_mut()
    .read_to_string()
    .map_err( |e| QuotaError::HttpTransport( e.to_string() ) )?;

  parse_oauth_usage( &body )
}

// ── OauthAccountData ──────────────────────────────────────────────────────────

/// OAuth account URL — GET endpoint returning account identity and org membership.
pub const OAUTH_ACCOUNT_URL : &str = "https://api.anthropic.com/api/oauth/account";

/// Account identity and subscription state parsed from `GET /api/oauth/account`.
///
/// User-level identity fields (`tagged_id`, `uuid`, `email_address`, `full_name`,
/// `display_name`) come from the top level of the endpoint 002 response.
/// Billing fields are populated from the priority-selected membership
/// (see [`select_membership_index`]). The full membership list is preserved for
/// `.account.inspect` display.
///
/// # Pitfall
///
/// `credentials.json` `subscriptionType` is written at OAuth-token-creation time and
/// goes stale after subscription changes. `billing_type` from this endpoint is the
/// authoritative current state — prefer it over the cached credential field.
#[ derive( Debug ) ]
pub struct OauthAccountData
{
  /// Stable user identifier (e.g. `"user_01ABCDEFGhijklmnopqrstuvwx"`).
  pub tagged_id       : String,
  /// User UUID.
  pub uuid            : String,
  /// Primary email address.
  pub email_address   : String,
  /// Full name from the account profile.
  pub full_name       : String,
  /// Display name from the account profile.
  pub display_name    : String,
  /// Current subscription status: `"stripe_subscription"` = active, `"none"` = cancelled.
  pub billing_type    : String,
  /// Whether the account has Claude Max capability (`"claude_max"` in org capabilities array).
  pub has_max         : bool,
  /// Raw capability strings from the selected membership's org `capabilities` array.
  pub capabilities    : Vec< String >,
  /// Rate-limit tier from the selected membership (e.g. `"default_claude_max_20x"`).
  pub rate_limit_tier : String,
  /// ISO-8601 UTC org creation timestamp — Stripe billing cycle anchor date.
  pub org_created_at  : String,
  /// All memberships from endpoint 002 — used by `.account.inspect` for full display.
  pub memberships     : Vec< MembershipRaw >,
}

/// One membership entry parsed from `GET /api/oauth/account`.
///
/// Used by [`select_membership_index`] to pick the billing-relevant membership,
/// and by `.account.inspect` to display all memberships with a selection indicator.
#[ derive( Debug ) ]
pub struct MembershipRaw
{
  /// Zero-based position in the `memberships` array.
  pub index          : usize,
  /// Billing status: `"stripe_subscription"` or `"none"`.
  pub billing_type   : String,
  /// Whether `"claude_max"` appears in this membership's org `capabilities` array.
  pub has_max        : bool,
  /// Raw capability strings from this membership's org `capabilities` array.
  pub capabilities   : Vec< String >,
  /// ISO-8601 UTC org creation timestamp (billing cycle anchor), or empty string if absent.
  pub org_created_at   : String,
  /// Rate-limit tier string (e.g. `"default_claude_max_20x"`), or empty string if absent.
  pub rate_limit_tier  : String,
}

/// Return the index of the highest-priority membership in `memberships`.
///
/// Priority (descending):
/// 1. `billing_type == "stripe_subscription"` **and** `has_max == true`
/// 2. `billing_type == "stripe_subscription"` (any)
/// 3. `0` (index fallback — always valid because memberships is non-empty)
///
/// # Panics
///
/// Does not panic; returns `0` for an empty slice.
#[ inline ]
#[ must_use ]
pub fn select_membership_index( memberships : &[ MembershipRaw ] ) -> usize
{
  // Priority 1: stripe + max
  if let Some( m ) = memberships.iter().find( |m| m.billing_type == "stripe_subscription" && m.has_max )
  {
    return m.index;
  }
  // Priority 2: stripe any
  if let Some( m ) = memberships.iter().find( |m| m.billing_type == "stripe_subscription" )
  {
    return m.index;
  }
  // Priority 3: fallback to first
  0
}

/// Extract all string elements from a JSON array field inside a block.
///
/// Finds `"key": [...]` inside `block` and returns each quoted string token.
/// Returns an empty `Vec` if the key is absent or the array is empty.
fn parse_string_array( block : &str, key : &str ) -> Vec< String >
{
  let Some( found ) = after_key( block, key ) else { return vec![]; };
  let rest = found.trim_start();
  let Some( arr_start ) = rest.find( '[' ) else { return vec![]; };
  let inner = &rest[ arr_start + 1 .. ];
  let Some( arr_end ) = inner.find( ']' ) else { return vec![]; };
  let array_content = &inner[ ..arr_end ];
  let mut caps = Vec::new();
  let mut scan = array_content;
  while let Some( start ) = scan.find( '"' )
  {
    scan = &scan[ start + 1 .. ];
    let Some( end ) = scan.find( '"' ) else { break; };
    let token = &scan[ ..end ];
    if !token.is_empty() { caps.push( token.to_string() ); }
    scan = &scan[ end + 1 .. ];
  }
  caps
}

/// Parse all membership objects from the `"memberships"` array of a JSON body.
///
/// Iterates membership `{...}` objects using brace-balanced scanning, extracts the
/// nested `"organization":` block from each, and returns one [`MembershipRaw`] per entry.
///
/// Returns `Err(ResponseParse)` if the `"memberships":` key or its opening `[` is absent,
/// or if no membership objects with an `"organization"` block are found.
fn parse_membership_list( body : &str ) -> Result< Vec< MembershipRaw >, QuotaError >
{
  let after_label = after_key( body, "memberships" )
    .ok_or_else( || QuotaError::ResponseParse( "memberships".to_string() ) )?;
  let arr_offset  = after_label
    .find( '[' )
    .ok_or_else( || QuotaError::ResponseParse( "memberships: no array".to_string() ) )?;
  let array_body = &after_label[ arr_offset + 1 .. ];

  let mut memberships = Vec::new();
  let mut pos = 0_usize;
  let mut idx = 0_usize;

  loop
  {
    let rest = &array_body[ pos .. ];
    // Find next '{' or stop at ']' (end of memberships array)
    let close_pos = rest.find( ']' ).unwrap_or( rest.len() );
    let obj_pos   = match rest.find( '{' )
    {
      Some( p ) if p < close_pos => p,
      _                          => break,
    };
    let obj_slice     = &rest[ obj_pos .. ];
    let Some( membership_block ) = extract_object_block( obj_slice ) else { break };

    // Extract the nested "organization": { ... } block
    if let Some( after_org ) = after_key( membership_block, "organization" )
    {
      if let Some( org_block ) = extract_object_block( after_org.trim_start() )
      {
        let billing_type   = parse_optional_string_in_block( org_block, "billing_type" )
          .unwrap_or_default();
        let org_created_at = parse_optional_string_in_block( org_block, "created_at" )
          .unwrap_or_default();
        let capabilities    = parse_string_array( org_block, "capabilities" );
        // Fix(audit-claude-max-substring)
        // Root cause: `org_block.contains( "\"claude_max\"" )` matched the quoted
        // token anywhere in the organization object — a string *value* elsewhere
        // (or a future field named claude_max) would false-flag Max capability.
        // Pitfall: capability presence is membership in the `capabilities` array,
        // not a substring of the serialized block — test against the parsed list.
        let has_max         = capabilities.iter().any( | c | c == "claude_max" );
        let rate_limit_tier = parse_optional_string_in_block( org_block, "rate_limit_tier" )
          .unwrap_or_default();
        memberships.push( MembershipRaw { index: idx, billing_type, has_max, capabilities, org_created_at, rate_limit_tier } );
      }
    }

    pos += obj_pos + membership_block.len();
    idx += 1;
  }

  if memberships.is_empty()
  {
    return Err( QuotaError::ResponseParse( "memberships: empty or missing organization".to_string() ) );
  }
  Ok( memberships )
}

/// Extract a `[...]` array block from the start of `s` using bracket counting
/// with string-literal tracking (same discipline as [`extract_object_block`]).
///
/// `s` must start with `'['`. Returns the slice including both brackets, or
/// `None` if the input doesn't start with `'['` or has unmatched brackets.
fn extract_array_block( s : &str ) -> Option< &str >
{
  if !s.starts_with( '[' ) { return None; }
  let mut depth       = 0_i32;
  let mut in_string   = false;
  let mut escape_next = false;
  for ( i, c ) in s.char_indices()
  {
    if escape_next
    {
      escape_next = false;
      continue;
    }
    match c
    {
      '\\' if in_string => escape_next = true,
      '"' => in_string = !in_string,
      '[' if !in_string => depth += 1,
      ']' if !in_string =>
      {
        depth -= 1;
        if depth == 0 { return Some( &s[ ..=i ] ); }
      }
      _ => {}
    }
  }
  None
}

/// Split `body` into the regions before and after the `memberships` array.
///
/// User-level identity scans run over these two regions only, so a same-named
/// field inside a membership's `organization` block (`uuid`, `created_at`, …)
/// can never shadow the top-level user field, regardless of key order in the
/// serialized response.
fn identity_scan_regions( body : &str ) -> ( &str, &str )
{
  let Some( key_pos ) = body.find( "\"memberships\"" ) else { return ( body, "" ) };
  let tail = &body[ key_pos .. ];
  let Some( arr_off ) = tail.find( '[' ) else { return ( &body[ ..key_pos ], "" ) };
  match extract_array_block( &tail[ arr_off .. ] )
  {
    Some( arr ) => ( &body[ ..key_pos ], &tail[ arr_off + arr.len() .. ] ),
    None        => ( &body[ ..key_pos ], "" ),
  }
}

/// Parse the body of `GET /api/oauth/account` into [`OauthAccountData`].
///
/// Extracts user-level identity fields (`tagged_id`, `uuid`, `email_address`,
/// `full_name`, `display_name`) from the body top level, then iterates ALL membership
/// objects using brace-balanced scanning, applies [`select_membership_index`] to pick
/// the billing-relevant entry, and populates billing fields from the selected
/// membership's `organization` block.
///
/// # Errors
///
/// Returns [`QuotaError::ResponseParse`] if `memberships`, a valid `organization` block,
/// or `billing_type` are absent.
///
/// # Fix(BUG-237)
///
/// Root cause: `str::find("\"organization\":")` on the full memberships string
/// always resolved to `memberships[0]`'s organization block, so a paid
/// subscription at any later index was misclassified as no subscription.
/// Pitfall: needle-scanning ignores array structure — iterate brace-balanced
/// membership blocks and select by priority; never scan across element
/// boundaries.
///
/// # Fix(BUG-295)
///
/// Root cause: identity fields were fetched from a fabricated
/// `/api/oauth/userinfo` endpoint (HTTP 404) — they actually live at the top
/// level of this endpoint's response.
/// Pitfall: never infer endpoint URLs from naming symmetry; confirm each
/// against a live probe or `strings $(which claude)`.
///
/// # Fix(audit-identity-shadowing)
///
/// Root cause: identity fields were needle-scanned over the FULL body, so the
/// first `"uuid"`/`"created_at"` hit could come from inside a membership's
/// `organization` block whenever the serializer emitted `memberships` before
/// the user fields.
/// Pitfall: top-level and nested keys share names in this response — scan
/// identity fields only outside the memberships array span
/// ([`identity_scan_regions`]).
#[ inline ]
pub fn parse_oauth_account( body : &str ) -> Result< OauthAccountData, QuotaError >
{
  // User-level identity from body top-level — memberships span masked out.
  let ( before_mem, after_mem ) = identity_scan_regions( body );
  let identity = | key : &str | -> String
  {
    parse_optional_string_in_block( before_mem, key )
      .or_else( || parse_optional_string_in_block( after_mem, key ) )
      .unwrap_or_default()
  };
  let tagged_id     = identity( "tagged_id" );
  let uuid          = identity( "uuid" );
  let email_address = identity( "email_address" );
  let full_name     = identity( "full_name" );
  let display_name  = identity( "display_name" );

  let memberships = parse_membership_list( body )?;
  let sel         = select_membership_index( &memberships );
  let m           = &memberships[ sel ];
  if m.billing_type.is_empty()
  {
    return Err( QuotaError::ResponseParse( "organization.billing_type".to_string() ) );
  }
  Ok( OauthAccountData
  {
    tagged_id,
    uuid,
    email_address,
    full_name,
    display_name,
    billing_type    : m.billing_type.clone(),
    has_max         : m.has_max,
    capabilities    : m.capabilities.clone(),
    rate_limit_tier : m.rate_limit_tier.clone(),
    org_created_at  : m.org_created_at.clone(),
    memberships,
  } )
}

/// Fetch account identity and subscription state from the Anthropic OAuth account endpoint.
///
/// Makes a `GET /api/oauth/account` request using the provided OAuth access token.
///
/// # Errors
///
/// Returns [`QuotaError::HttpTransport`] on network failure, or
/// [`QuotaError::ResponseParse`] if the response body cannot be parsed.
#[ cfg( feature = "enabled" ) ]
#[ inline ]
pub fn fetch_oauth_account( token : &str ) -> Result< OauthAccountData, QuotaError >
{
  let mut resp = http_agent()
    .get( &resolved_url( OAUTH_ACCOUNT_URL ) )
    .header( "Authorization",     &format!( "Bearer {token}" ) )
    .header( "anthropic-version", ANTHROPIC_VERSION )
    .call()
    .map_err( |e| QuotaError::HttpTransport( e.to_string() ) )?;

  let status = resp.status().as_u16();
  if status >= 400
  {
    return Err( QuotaError::HttpStatus( status ) );
  }

  let body = resp
    .body_mut()
    .read_to_string()
    .map_err( |e| QuotaError::HttpTransport( e.to_string() ) )?;

  parse_oauth_account( &body )
}

// ── ClaudeCliRolesData ────────────────────────────────────────────────────────

/// Claude CLI roles URL — GET endpoint returning org and workspace identity.
pub const CLAUDE_CLI_ROLES_URL : &str = "https://api.anthropic.com/api/oauth/claude_cli/roles";

/// Org identity snapshot parsed from `GET /api/oauth/claude_cli/roles`.
///
/// Personal accounts have empty `workspace_uuid` and `workspace_name` (API returns `null`).
/// Enterprise accounts have non-null workspace fields.
#[ derive( Debug ) ]
pub struct ClaudeCliRolesData
{
  /// Organisation UUID.
  pub organization_uuid : String,
  /// Organisation display name.
  pub organization_name : String,
  /// User's role within the organisation (e.g., `"admin"`, `"member"`).
  pub organization_role : String,
  /// Workspace UUID — empty string for personal accounts (API returns `null`).
  pub workspace_uuid    : String,
  /// Workspace display name — empty string for personal accounts (API returns `null`).
  pub workspace_name    : String,
}

/// Parse the body of `GET /api/oauth/claude_cli/roles` into [`ClaudeCliRolesData`].
///
/// Uses string-needle scanning (no `serde_json`) so it is always available
/// regardless of feature flags.
///
/// Nullable fields (`workspace_uuid`, `workspace_name`) become empty strings when
/// the server returns `null`.
///
/// # Errors
///
/// Returns [`QuotaError::ResponseParse`] if `organization_uuid` or `organization_name`
/// are absent or the body is not valid JSON.
#[ inline ]
pub fn parse_claude_cli_roles( body : &str ) -> Result< ClaudeCliRolesData, QuotaError >
{
  let organization_uuid = parse_optional_string_in_block( body, "organization_uuid" )
    .ok_or_else( || QuotaError::ResponseParse( "organization_uuid".to_string() ) )?;
  let organization_name = parse_optional_string_in_block( body, "organization_name" )
    .ok_or_else( || QuotaError::ResponseParse( "organization_name".to_string() ) )?;
  let organization_role = parse_optional_string_in_block( body, "organization_role" )
    .unwrap_or_default();
  let workspace_uuid    = parse_optional_string_in_block( body, "workspace_uuid" )
    .unwrap_or_default();
  let workspace_name    = parse_optional_string_in_block( body, "workspace_name" )
    .unwrap_or_default();

  Ok( ClaudeCliRolesData
  {
    organization_uuid,
    organization_name,
    organization_role,
    workspace_uuid,
    workspace_name,
  } )
}

/// Fetch org identity from the Claude CLI roles endpoint.
///
/// Makes a `GET /api/oauth/claude_cli/roles` request using the provided OAuth access token.
///
/// # Errors
///
/// Returns [`QuotaError::HttpTransport`] on network failure, or
/// [`QuotaError::ResponseParse`] if the response body cannot be parsed.
#[ cfg( feature = "enabled" ) ]
#[ inline ]
pub fn fetch_claude_cli_roles( token : &str ) -> Result< ClaudeCliRolesData, QuotaError >
{
  let mut resp = http_agent()
    .get( &resolved_url( CLAUDE_CLI_ROLES_URL ) )
    .header( "Authorization",     &format!( "Bearer {token}" ) )
    .header( "anthropic-version", ANTHROPIC_VERSION )
    .call()
    .map_err( |e| QuotaError::HttpTransport( e.to_string() ) )?;

  let status = resp.status().as_u16();
  if status >= 400
  {
    return Err( QuotaError::HttpStatus( status ) );
  }

  let body = resp
    .body_mut()
    .read_to_string()
    .map_err( |e| QuotaError::HttpTransport( e.to_string() ) )?;

  parse_claude_cli_roles( &body )
}

// ── ModelInfo ─────────────────────────────────────────────────────────────────

/// A Claude model entry from the `/v1/models` API or the embedded static catalog.
///
/// String fields use `&'static str` so that [`STATIC_MODELS`] is a `const`.
/// Entries created by [`fetch_models`] are heap-allocated and leaked once per
/// process — acceptable for a short-lived CLI tool.
#[ derive( Debug, Clone, Copy ) ]
pub struct ModelInfo
{
  /// Stable model identifier (e.g. `"claude-opus-4-8"`).
  pub id               : &'static str,
  /// Human-readable display name.
  pub display_name     : &'static str,
  /// ISO-8601 creation timestamp; `None` for static catalog entries.
  pub created_at       : Option< &'static str >,
  /// Maximum tokens accepted in the context window; `None` when unknown.
  pub max_input_tokens : Option< u64 >,
  /// Maximum tokens that can be generated; `None` when unknown.
  pub max_tokens       : Option< u64 >,
  /// Capability tags (e.g. `"extended-thinking"`); empty slice when none or unknown.
  pub capabilities     : &'static [ &'static str ],
}

/// Static model catalog embedded at compile time.
///
/// Derived from `contract/claude_code/docs/model/readme.md`.
/// Use [`fetch_models`] for a live, authoritative listing.
pub const STATIC_MODELS : &[ ModelInfo ] = &[
  // Real limits, not the conservative ones the older rows carry: the v2.1.283 binary's
  // model catalog lists 1M context and 128k max output (default and upper).
  ModelInfo
  {
    id               : "claude-opus-5-5",
    display_name     : "Claude Opus 5.5",
    created_at       : None,
    max_input_tokens : Some( 1_000_000 ),
    max_tokens       : Some( 128_000 ),
    capabilities     : &[],
  },
  ModelInfo
  {
    id               : "claude-opus-4-8",
    display_name     : "Claude Opus 4.8",
    created_at       : None,
    max_input_tokens : Some( 200_000 ),
    max_tokens       : Some( 32_000 ),
    capabilities     : &[ "extended-thinking" ],
  },
  ModelInfo
  {
    id               : "claude-sonnet-5",
    display_name     : "Claude Sonnet 5",
    created_at       : None,
    max_input_tokens : Some( 200_000 ),
    max_tokens       : Some( 64_000 ),
    capabilities     : &[],
  },
  ModelInfo
  {
    id               : "claude-haiku-4-5-20251001",
    display_name     : "Claude Haiku 4.5",
    created_at       : None,
    max_input_tokens : Some( 200_000 ),
    max_tokens       : Some( 32_000 ),
    capabilities     : &[],
  },
  ModelInfo
  {
    id               : "claude-opus-4-5-20251101",
    display_name     : "Claude Opus 4.5",
    created_at       : None,
    max_input_tokens : Some( 200_000 ),
    max_tokens       : Some( 32_000 ),
    capabilities     : &[ "extended-thinking" ],
  },
  ModelInfo
  {
    id               : "claude-sonnet-4-5-20250929",
    display_name     : "Claude Sonnet 4.5",
    created_at       : None,
    max_input_tokens : Some( 200_000 ),
    max_tokens       : Some( 64_000 ),
    capabilities     : &[],
  },
];

/// URL for the Anthropic models list endpoint.
pub const MODELS_URL : &str = "https://api.anthropic.com/v1/models";

/// Parse the `data` array from a `GET /v1/models` JSON response body.
///
/// Returns one [`ModelInfo`] per object in `data[]`. String fields are
/// heap-allocated and leaked to produce `&'static str` — acceptable for a
/// short-lived CLI process.
#[ cfg( feature = "enabled" ) ]
fn parse_models_response( body : &str ) -> Vec< ModelInfo >
{
  let mut models = Vec::new();

  let Some( found ) = after_key( body, "data" ) else { return models };
  let after = found.trim_start();
  if !after.starts_with( '[' ) { return models; }

  let mut rest = &after[ 1 .. ]; // skip '['
  loop
  {
    rest = rest.trim_start();
    if rest.starts_with( ']' ) || rest.is_empty() { break; }
    if !rest.starts_with( '{' ) { break; }

    // String-aware brace balancing — a '}' inside a display_name string must not
    // truncate the block (same BUG-002 class extract_object_block already guards).
    let Some( block ) = extract_object_block( rest ) else { break };
    let end = block.len();

    if let Some( id_owned ) = parse_optional_string_in_block( block, "id" )
    {
      let dn_owned = parse_optional_string_in_block( block, "display_name" )
        .unwrap_or_else( || id_owned.clone() );
      let ca_owned = parse_optional_string_in_block( block, "created_at" );

      // Leak: one-time cost per process invocation for CLI tool.
      let id_s : &'static str           = Box::leak( id_owned.into_boxed_str() );
      let dn_s : &'static str           = Box::leak( dn_owned.into_boxed_str() );
      let ca_s : Option< &'static str > = ca_owned
        .map( | s | Box::leak( s.into_boxed_str() ) as &'static str );

      models.push( ModelInfo
      {
        id               : id_s,
        display_name     : dn_s,
        created_at       : ca_s,
        max_input_tokens : None,
        max_tokens       : None,
        capabilities     : &[],
      } );
    }

    rest = &rest[ end .. ];
    rest = rest.trim_start();
    if rest.starts_with( ',' ) { rest = &rest[ 1 .. ]; }
  }

  models
}

/// Fetch the list of available Claude models from the Anthropic API.
///
/// Makes a `GET /v1/models?limit=1000` request using the provided OAuth access
/// token. Returns [`ModelInfo`] entries for each model in the `data[]` array.
/// `max_input_tokens`, `max_tokens`, and `capabilities` are `None`/empty because
/// the listing endpoint does not return those fields.
///
/// # Errors
///
/// Returns [`QuotaError::HttpTransport`] on network or HTTP ≥ 400 errors.
/// Returns [`QuotaError::ResponseParse`] if the response body has no `data` array.
#[ cfg( feature = "enabled" ) ]
#[ inline ]
pub fn fetch_models( token : &str ) -> Result< Vec< ModelInfo >, QuotaError >
{
  let url  = format!( "{}?limit=1000", resolved_url( MODELS_URL ) );
  let mut resp = http_agent()
    .get( &url )
    .header( "Authorization",     &format!( "Bearer {token}" ) )
    .header( "anthropic-version", ANTHROPIC_VERSION )
    .header( "anthropic-beta",    ANTHROPIC_BETA )
    .call()
    .map_err( | e | QuotaError::HttpTransport( e.to_string() ) )?;

  let status = resp.status().as_u16();
  if status >= 400
  {
    return Err( QuotaError::HttpStatus( status ) );
  }

  let body = resp
    .body_mut()
    .read_to_string()
    .map_err( | e | QuotaError::HttpTransport( e.to_string() ) )?;

  let models = parse_models_response( &body );
  if models.is_empty()
  {
    return Err( QuotaError::ResponseParse( "data".to_string() ) );
  }
  Ok( models )
}
