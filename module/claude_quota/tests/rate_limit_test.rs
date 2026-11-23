//! Unit tests: rate-limit header parsing and `QuotaError` display.
//!
//! Tests use the closure interface `parse_headers(|name| map.get(name).map(|s| s.to_string()))`
//! to avoid any dependency on `ureq::Response` or a live network.
//!
//! ## Test Matrix
//!
//! | ID  | Scenario                                        | Expected                              | Status |
//! |-----|-------------------------------------------------|---------------------------------------|--------|
//! | T01 | All 5 headers valid                             | Ok(RateLimitData) with correct fields | ✅     |
//! | T02 | `5h-utilization` header absent                  | Err(MissingHeader) naming the header  | ✅     |
//! | T03 | `7d-reset` header absent                        | Err(MissingHeader) naming the header  | ✅     |
//! | T04 | `5h-utilization` = `"not_a_float"`              | Err(MalformedHeader) with context     | ✅     |
//! | T05 | `5h-reset` = `"abc"`                            | Err(MalformedHeader) with context     | ✅     |
//! | T06 | `QuotaError::MissingHeader("x")` Display        | string contains "x"                   | ✅     |
//! | T07 | `QuotaError::HttpTransport("refused")` Display  | string contains "refused"             | ✅     |
//! | T08 | Field access on `RateLimitData`                 | `utilization_5h` = 0.42, status = "allowed" | ✅ |
//! | T09 | `QuotaError` implements `std::error::Error`     | all 5 variants pass trait bound       | ✅     |
//! | T10 | `5h-reset` header absent                        | Err(MissingHeader) naming the header  | ✅     |
//! | T11 | `7d-utilization` header absent                  | Err(MissingHeader) naming the header  | ✅     |
//! | T12 | `status` header absent                          | Err(MissingHeader) naming the header  | ✅     |
//! | T13 | `7d-utilization` = `"not_a_float"`              | Err(MalformedHeader) with context     | ✅     |
//! | T14 | `7d-reset` = `"not_a_u64"`                      | Err(MalformedHeader) with context     | ✅     |
//! | T15 | `QuotaError::MalformedHeader("ctx")` Display    | string contains "ctx"                 | ✅     |
//! | T16 | `ANTHROPIC_BETA` constant canary                | equals "oauth-2025-04-20"             | ✅     |
//! | ET-01 | `QuotaError::HttpStatus(429)` Display         | exactly `"HTTP 429"` (stable contract) | ✅    |
//! | T17 | `bug_reproducer(BUG-004)`: only 7d headers + status present (`representative-claim: seven_day`) | Ok(RateLimitData) with 5h fields `None`, 7d fields `Some` | ✅ |
//! | T18 | `bug_reproducer(BUG-004)`: only 5h headers + status present (`representative-claim: five_hour`) | Ok(RateLimitData) with 7d fields `None`, 5h fields `Some` | ✅ |
//!
//! ## Corner Cases Covered
//!
//! - ✅ All 5 headers present (happy path)
//! - ✅ `status` absent (T12) — the one unconditionally required header
//! - ✅ Each window-specific header absent individually, while its sibling pair is present (T02, T03, T10, T11) — now `Ok(None)`, not `Err(MissingHeader)`, per BUG-004
//! - ✅ An entire window's pair absent together, matching a real `representative-claim` response (T17, T18)
//! - ✅ Float headers malformed — 5h-utilization (T04), 7d-utilization (T13)
//! - ✅ u64 headers malformed — 5h-reset (T05), 7d-reset (T14)
//! - ✅ All 5 `QuotaError` variants: Display (T06, T07, T15, ET-01) and `std::error::Error` bound (T09)
//! - ✅ `RateLimitData` field accessibility (T08)
//! - ✅ `ANTHROPIC_BETA` constant value canary (T16) — not in public docs; drift check
//! - N/A: status empty string — parses as Ok(status: "") by design; no range constraint
//! - N/A: utilization out of range (e.g. 1.5) — no range validation in spec; design choice

use std::collections::HashMap;
use claude_quota::{ parse_headers, RateLimitData, QuotaError, ANTHROPIC_BETA };

fn get( m : &HashMap< &str, &str >, name : &str ) -> Option< String >
{
  m.get( name ).map( |s| (*s).to_string() )
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn full_map() -> HashMap< &'static str, &'static str >
{
  let mut m = HashMap::new();
  m.insert( "anthropic-ratelimit-unified-5h-utilization", "0.42" );
  m.insert( "anthropic-ratelimit-unified-5h-reset",       "1700000000" );
  m.insert( "anthropic-ratelimit-unified-7d-utilization", "0.10" );
  m.insert( "anthropic-ratelimit-unified-7d-reset",       "1700086400" );
  m.insert( "anthropic-ratelimit-unified-status",         "allowed" );
  m
}

// ── T01 ───────────────────────────────────────────────────────────────────────

/// T01: All 5 headers present and valid — parse succeeds with correct field values.
#[ test ]
// Locals mirror `RateLimitData`'s own field names (`utilization_5h`/`utilization_7d`),
// same justification as `parse_headers`'s own `#[allow(clippy::similar_names)]` in lib.rs.
#[ allow( clippy::similar_names ) ]
fn t01_all_headers_valid_returns_ok_with_correct_fields()
{
  let m = full_map();
  let result = parse_headers( |name| get( &m, name ) );
  let data = result.expect( "T01: expected Ok, got Err" );
  let utilization_5h = data.utilization_5h.expect( "T01: utilization_5h should be Some" );
  assert!(
    ( utilization_5h - 0.42 ).abs() < f64::EPSILON,
    "T01: utilization_5h should be 0.42, got {utilization_5h}",
  );
  assert_eq!( data.reset_5h,       Some( 1_700_000_000_u64 ), "T01: reset_5h" );
  let utilization_7d = data.utilization_7d.expect( "T01: utilization_7d should be Some" );
  assert!(
    ( utilization_7d - 0.10 ).abs() < f64::EPSILON,
    "T01: utilization_7d should be 0.10, got {utilization_7d}",
  );
  assert_eq!( data.reset_7d,       Some( 1_700_086_400_u64 ), "T01: reset_7d" );
  assert_eq!( data.status,         "allowed",     "T01: status" );
}

// ── T02 ───────────────────────────────────────────────────────────────────────

/// T02: `5h-utilization` header absent (sibling 5h-reset still present) —
/// returns `Ok` with `utilization_5h: None`, per BUG-004: window-specific
/// headers are independently optional, not jointly required.
#[ test ]
fn t02_missing_5h_utilization_returns_none_not_error()
{
  let mut m = full_map();
  m.remove( "anthropic-ratelimit-unified-5h-utilization" );
  let result = parse_headers( |name| get( &m, name ) );
  let data = result.expect( "T02: BUG-004 — absent window header must not error" );
  assert!( data.utilization_5h.is_none(), "T02: utilization_5h should be None" );
  assert_eq!( data.reset_5h, Some( 1_700_000_000_u64 ), "T02: sibling header unaffected" );
}

// ── T03 ───────────────────────────────────────────────────────────────────────

/// T03: `7d-reset` header absent (sibling 7d-utilization still present) —
/// returns `Ok` with `reset_7d: None`, per BUG-004.
#[ test ]
fn t03_missing_7d_reset_returns_none_not_error()
{
  let mut m = full_map();
  m.remove( "anthropic-ratelimit-unified-7d-reset" );
  let result = parse_headers( |name| get( &m, name ) );
  let data = result.expect( "T03: BUG-004 — absent window header must not error" );
  assert!( data.reset_7d.is_none(), "T03: reset_7d should be None" );
  assert!( ( data.utilization_7d.expect( "sibling present" ) - 0.10 ).abs() < f64::EPSILON, "T03: sibling header unaffected" );
}

// ── T04 ───────────────────────────────────────────────────────────────────────

/// T04: `5h-utilization` = `"not_a_float"` — returns `MalformedHeader` with context.
#[ test ]
fn t04_malformed_5h_utilization_returns_malformed_header_error()
{
  let mut m = full_map();
  m.insert( "anthropic-ratelimit-unified-5h-utilization", "not_a_float" );
  let result = parse_headers( |name| get( &m, name ) );
  match result
  {
    Err( QuotaError::MalformedHeader( ref s ) ) =>
      assert!( s.contains( "5h" ) || s.contains( "utilization" ), "T04: context should mention header, got: {s}" ),
    other => panic!( "T04: expected MalformedHeader, got: {other:?}" ),
  }
}

// ── T05 ───────────────────────────────────────────────────────────────────────

/// T05: `5h-reset` = `"abc"` — returns `MalformedHeader` with context.
#[ test ]
fn t05_malformed_5h_reset_returns_malformed_header_error()
{
  let mut m = full_map();
  m.insert( "anthropic-ratelimit-unified-5h-reset", "abc" );
  let result = parse_headers( |name| get( &m, name ) );
  match result
  {
    Err( QuotaError::MalformedHeader( ref s ) ) =>
      assert!( s.contains( "5h" ) || s.contains( "reset" ), "T05: context should mention header, got: {s}" ),
    other => panic!( "T05: expected MalformedHeader, got: {other:?}" ),
  }
}

// ── T06 ───────────────────────────────────────────────────────────────────────

/// T06: `QuotaError::MissingHeader("x")` Display contains the header name.
#[ test ]
fn t06_missing_header_display_contains_header_name()
{
  let err = QuotaError::MissingHeader( "x".to_string() );
  let s = err.to_string();
  assert!( s.contains( 'x' ), "T06: Display should contain 'x', got: {s}" );
}

// ── T07 ───────────────────────────────────────────────────────────────────────

/// T07: `QuotaError::HttpTransport("refused")` Display contains the message.
#[ test ]
fn t07_http_transport_display_contains_message()
{
  let err = QuotaError::HttpTransport( "refused".to_string() );
  let s = err.to_string();
  assert!( s.contains( "refused" ), "T07: Display should contain 'refused', got: {s}" );
}

// ── T08 ───────────────────────────────────────────────────────────────────────

/// T08: Fields on `RateLimitData` are accessible and hold expected values.
#[ test ]
fn t08_rate_limit_data_fields_accessible()
{
  let data = RateLimitData
  {
    utilization_5h : Some( 0.42 ),
    reset_5h       : Some( 100 ),
    utilization_7d : Some( 0.10 ),
    reset_7d       : Some( 200 ),
    status         : "allowed".to_string(),
  };
  assert!( ( data.utilization_5h.expect( "Some" ) - 0.42 ).abs() < f64::EPSILON );
  assert_eq!( data.status, "allowed" );
}

// ── T09 ───────────────────────────────────────────────────────────────────────

/// T09: `QuotaError` implements `std::error::Error`.
///
/// Verifies that all five variants are boxable as `Box<dyn Error>`, enabling
/// callers to use the `?` operator in functions returning `Box<dyn Error>`.
#[ test ]
fn t09_quota_error_implements_std_error()
{
  fn assert_error< E : std::error::Error >( _e : E ) {}
  assert_error( QuotaError::MissingHeader(  "h".to_string() ) );
  assert_error( QuotaError::MalformedHeader( "h: bad".to_string() ) );
  assert_error( QuotaError::HttpTransport(  "refused".to_string() ) );
  assert_error( QuotaError::HttpStatus( 429 ) );
  assert_error( QuotaError::ResponseParse( "utilization".to_string() ) );
}

// ── T10 ───────────────────────────────────────────────────────────────────────

/// T10: `5h-reset` header absent (sibling 5h-utilization still present) —
/// returns `Ok` with `reset_5h: None`, per BUG-004.
///
/// Completes the optional-window matrix: T02 covers 5h-utilization, T03
/// covers 7d-reset; this verifies the 5h-reset field is independently
/// optional too.
#[ test ]
fn t10_missing_5h_reset_returns_none_not_error()
{
  let mut m = full_map();
  m.remove( "anthropic-ratelimit-unified-5h-reset" );
  let result = parse_headers( |name| get( &m, name ) );
  let data = result.expect( "T10: BUG-004 — absent window header must not error" );
  assert!( data.reset_5h.is_none(), "T10: reset_5h should be None" );
}

// ── T11 ───────────────────────────────────────────────────────────────────────

/// T11: `7d-utilization` header absent (sibling 7d-reset still present) —
/// returns `Ok` with `utilization_7d: None`, per BUG-004.
///
/// Completes the optional-window matrix for the second 7-day field.
#[ test ]
fn t11_missing_7d_utilization_returns_none_not_error()
{
  let mut m = full_map();
  m.remove( "anthropic-ratelimit-unified-7d-utilization" );
  let result = parse_headers( |name| get( &m, name ) );
  let data = result.expect( "T11: BUG-004 — absent window header must not error" );
  assert!( data.utilization_7d.is_none(), "T11: utilization_7d should be None" );
}

// ── T12 ───────────────────────────────────────────────────────────────────────

/// T12: `status` header absent — returns `MissingHeader` naming that header.
///
/// Completes the missing-header matrix for the fifth and final required header.
#[ test ]
fn t12_missing_status_returns_missing_header_error()
{
  let mut m = full_map();
  m.remove( "anthropic-ratelimit-unified-status" );
  let result = parse_headers( |name| get( &m, name ) );
  match result
  {
    Err( QuotaError::MissingHeader( ref s ) ) =>
      assert!( s.contains( "status" ), "T12: error should name 'status', got: {s}" ),
    other => panic!( "T12: expected MissingHeader, got: {other:?}" ),
  }
}

// ── T13 ───────────────────────────────────────────────────────────────────────

/// T13: `7d-utilization` = `"not_a_float"` — returns `MalformedHeader` with context.
///
/// Completes the malformed-header matrix for the second float field.
/// T04 covers 5h-utilization; this covers 7d-utilization.
#[ test ]
fn t13_malformed_7d_utilization_returns_malformed_header_error()
{
  let mut m = full_map();
  m.insert( "anthropic-ratelimit-unified-7d-utilization", "not_a_float" );
  let result = parse_headers( |name| get( &m, name ) );
  match result
  {
    Err( QuotaError::MalformedHeader( ref s ) ) =>
      assert!( s.contains( "7d" ) || s.contains( "utilization" ), "T13: context should mention header, got: {s}" ),
    other => panic!( "T13: expected MalformedHeader, got: {other:?}" ),
  }
}

// ── T14 ───────────────────────────────────────────────────────────────────────

/// T14: `7d-reset` = `"not_a_u64"` — returns `MalformedHeader` with context.
///
/// Completes the malformed-header matrix for the second u64 field.
/// T05 covers 5h-reset; this covers 7d-reset.
#[ test ]
fn t14_malformed_7d_reset_returns_malformed_header_error()
{
  let mut m = full_map();
  m.insert( "anthropic-ratelimit-unified-7d-reset", "not_a_u64" );
  let result = parse_headers( |name| get( &m, name ) );
  match result
  {
    Err( QuotaError::MalformedHeader( ref s ) ) =>
      assert!( s.contains( "7d" ) || s.contains( "reset" ), "T14: context should mention header, got: {s}" ),
    other => panic!( "T14: expected MalformedHeader, got: {other:?}" ),
  }
}

// ── T15 ───────────────────────────────────────────────────────────────────────

/// T15: `QuotaError::MalformedHeader("ctx")` Display contains the context string.
///
/// Completes the Display coverage matrix: T06 covers `MissingHeader`, T07 covers
/// `HttpTransport`; this verifies the third variant formats its context string.
#[ test ]
fn t15_malformed_header_display_contains_context()
{
  let err = QuotaError::MalformedHeader( "ctx".to_string() );
  let s = err.to_string();
  assert!( s.contains( "ctx" ), "T15: Display should contain 'ctx', got: {s}" );
}

// ── T16 ───────────────────────────────────────────────────────────────────────

/// T16: `ANTHROPIC_BETA` constant equals the expected OAuth beta string.
///
/// This is a canary test: the beta string is not in public Anthropic API docs
/// and was discovered via `strings $(which claude) | grep oauth`. If the Claude
/// binary updates and the beta string changes, live tests will fail with
/// "OAuth authentication is currently not supported" — this test makes that
/// failure loud and immediate rather than silently wrong.
///
/// To update: run `strings $(which claude) | grep oauth` to find the new value,
/// then update `ANTHROPIC_BETA` in `src/lib.rs` and this test together.
#[ test ]
fn t16_anthropic_beta_constant_has_expected_value()
{
  assert_eq!(
    ANTHROPIC_BETA,
    "oauth-2025-04-20",
    "T16: ANTHROPIC_BETA has drifted — re-run `strings $(which claude) | grep oauth` to find new value",
  );
}

// ── ET-01 ─────────────────────────────────────────────────────────────────────

/// ET-01: `QuotaError::HttpStatus` Display is exactly `HTTP NNN` — a stable,
/// machine-matchable contract consumed by retry/refresh predicates.
///
/// # Root Cause
/// HTTP failures were folded into `HttpTransport`'s free-text message, forcing
/// consumers to sniff `"401"`/`"429"` substrings out of arbitrary transport
/// prose — a byte count or URL fragment could false-match.
///
/// # Why Not Caught
/// No test pinned the rendered form of an HTTP-status failure; consumers
/// matched whatever the current format happened to be.
///
/// # Fix Applied
/// Dedicated `HttpStatus(u16)` variant with Display `HTTP {code}`
/// (Fix(audit-stringly-http-status)); fetchers return it for status >= 400.
///
/// # Prevention
/// Exact-equality assertion — any format drift breaks this test before it
/// breaks the predicates matching on the `HTTP ` prefix.
///
/// # Pitfall
/// Consumers must anchor on this exact form (`HTTP 401`), never on a bare
/// code substring.
#[ test ]
fn et01_http_status_display_is_stable_contract()
{
  assert_eq!( QuotaError::HttpStatus( 429 ).to_string(), "HTTP 429" );
  assert_eq!( QuotaError::HttpStatus( 401 ).to_string(), "HTTP 401" );
  let parse = QuotaError::ResponseParse( "utilization".to_string() ).to_string();
  assert!( parse.contains( "utilization" ), "ResponseParse Display names the field: {parse}" );
}

// ── T17 ───────────────────────────────────────────────────────────────────────

/// T17: `bug_reproducer(BUG-004)` — only the 7-day window's headers (plus
/// `status`) are present, matching a real `representative-claim: seven_day`
/// response. Must return `Ok` with the 5-hour fields `None`, not
/// `Err(MissingHeader)`.
///
/// # Root Cause
/// `parse_headers()` fetched all 5 headers via a hard-failing `require()`,
/// treating "absent because this window isn't the representative claim"
/// identically to "absent because the response is malformed."
///
/// # Why Not Caught
/// Every pre-existing test constructed a header map with all 5 headers
/// present together; no test modeled the real API's actual behavior of
/// omitting an entire window's pair when it isn't the representative claim.
///
/// # Fix Applied
/// `utilization_5h`/`reset_5h`/`utilization_7d`/`reset_7d` became `Option`;
/// `parse_headers()` now reads them via a plain `get(name)` + `.map(...).transpose()?`
/// instead of `require()`, so absence yields `None` instead of `Err`.
///
/// # Prevention
/// T18 pins the symmetric case (5h present, 7d absent) so the fix cannot be
/// narrowed to "just handle 5h-absent" and silently regress the 7d direction.
///
/// # Pitfall
/// A present-but-unparseable window header must still error — this test only
/// covers absence; T04/T05/T13/T14 continue to cover malformed-but-present.
#[ test ]
fn t17_representative_claim_seven_day_omits_5h_headers()
{
  let mut m = HashMap::new();
  m.insert( "anthropic-ratelimit-unified-status",         "allowed" );
  m.insert( "anthropic-ratelimit-unified-7d-utilization", "0.24" );
  m.insert( "anthropic-ratelimit-unified-7d-reset",       "1795708800" );
  let result = parse_headers( |name| get( &m, name ) );
  let data = result.expect( "T17: BUG-004 — representative_claim=seven_day response must parse" );
  assert!( data.utilization_5h.is_none(), "T17: utilization_5h should be None" );
  assert!( data.reset_5h.is_none(), "T17: reset_5h should be None" );
  assert!( ( data.utilization_7d.expect( "T17: utilization_7d should be Some" ) - 0.24 ).abs() < f64::EPSILON );
  assert_eq!( data.reset_7d, Some( 1_795_708_800_u64 ), "T17: reset_7d" );
  assert_eq!( data.status, "allowed", "T17: status" );
}

// ── T18 ───────────────────────────────────────────────────────────────────────

/// T18: `bug_reproducer(BUG-004)` — only the 5-hour window's headers (plus
/// `status`) are present, matching a real `representative-claim: five_hour`
/// response. Symmetric counterpart to T17 — must return `Ok` with the 7-day
/// fields `None`.
///
/// # Root Cause
/// Same as T17 — see that test's `# Root Cause`.
///
/// # Why Not Caught
/// Same as T17 — see that test's `# Why Not Caught`.
///
/// # Fix Applied
/// Same code change as T17 — see that test's `# Fix Applied`.
///
/// # Prevention
/// Exists specifically so T17 alone cannot be satisfied by a fix narrowed to
/// "5h absent is OK" while leaving 7d-absent still hard-erroring.
///
/// # Pitfall
/// See T17's `# Pitfall`.
#[ test ]
fn t18_representative_claim_five_hour_omits_7d_headers()
{
  let mut m = HashMap::new();
  m.insert( "anthropic-ratelimit-unified-status",         "allowed" );
  m.insert( "anthropic-ratelimit-unified-5h-utilization", "0.08" );
  m.insert( "anthropic-ratelimit-unified-5h-reset",       "1700003600" );
  let result = parse_headers( |name| get( &m, name ) );
  let data = result.expect( "T18: BUG-004 — representative_claim=five_hour response must parse" );
  assert!( data.utilization_7d.is_none(), "T18: utilization_7d should be None" );
  assert!( data.reset_7d.is_none(), "T18: reset_7d should be None" );
  assert!( ( data.utilization_5h.expect( "T18: utilization_5h should be Some" ) - 0.08 ).abs() < f64::EPSILON );
  assert_eq!( data.reset_5h, Some( 1_700_003_600_u64 ), "T18: reset_5h" );
  assert_eq!( data.status, "allowed", "T18: status" );
}
