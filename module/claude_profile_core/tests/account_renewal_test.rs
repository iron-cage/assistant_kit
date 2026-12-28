//! Unit tests for `account::parse_from_now_delta` — numeric overflow guard (BUG-607).
//!
//! ## Purpose
//!
//! Verify `parse_from_now_delta` returns `Err` instead of panicking/wrapping when a
//! structurally-valid duration component's unit conversion (`* 86400`/`* 3600`/`* 60`)
//! or its accumulation into `total_secs` would overflow `i64`.
//!
//! ## Test Matrix
//!
//! | Test | Scenario | Expected |
//! |------|----------|----------|
//! | `parse_from_now_delta_accepts_ordinary_values` | `+1d12h30m` (non-regression) | `Ok(129_000)` |
//! | `mre_bug607_day_multiply_overflow` | `+999999999999999d` — single multiply overflows | `Err` containing "overflow" |
//! | `mre_bug607_accumulation_overflow_without_single_multiply_overflow` | `69444444444444d1111111111111111h` — each multiply fits i64 alone, only the sum overflows | `Err` containing "overflow" |

use claude_profile_core::account::parse_from_now_delta;

/// Non-regression: ordinary-magnitude values still compute the same sum as before the fix.
#[ test ]
fn parse_from_now_delta_accepts_ordinary_values()
{
  assert_eq!( parse_from_now_delta( "+1d12h30m" ), Ok( 86_400 + 12 * 3600 + 30 * 60 ) );
  assert_eq!( parse_from_now_delta( "-30m" ), Ok( -1800 ) );
}

/// Reproduces silent overflow in `parse_from_now_delta`'s `d`-unit multiply (BUG-607).
///
/// # Root Cause
/// `parse_from_now_delta` (`src/account/renewal.rs:168`, pre-fix) computed
/// `total_secs += num * 86400` with bare `i64` operators. `num` is checked only by
/// `.parse::<i64>()` at line 160 — a value like `999_999_999_999_999` parses into `i64`
/// just fine (well under `i64::MAX`), but multiplying it by `86400` overflows `i64`,
/// wrapping silently in release and panicking under the `-C debug-assertions` profile
/// this workspace's test suite runs under.
///
/// # Why Not Caught
/// No test in this crate exercised `parse_from_now_delta` at all before this file —
/// its only coverage was indirect, through `claude_profile`'s CLI-layer tests
/// (`arn25`–`arn27` in `account_renewal_test_b.rs`), none of which pass a day count
/// anywhere near the overflow threshold; every existing case stays in the single- or
/// double-digit range.
///
/// # Fix Applied
/// Replaced the three bare `num * <unit_secs>` multiplies and the `total_secs +=`
/// accumulation with `checked_mul`/`checked_add`, returning
/// `Err("from_now:: numeric overflow".to_string())` on `None` — reusing the exact
/// error message already used for the digit-parse-failure case at line 161 for
/// message consistency, and mirroring the `checked`/`try_from` guard pattern this
/// crate already established in `quota_cache.rs::parse_iso_utc_secs` for the same
/// defect shape.
///
/// # Prevention
/// Any unit-conversion multiply on a user-supplied magnitude must use
/// `checked_mul`/`checked_add`, never bare operators — "the string parsed as `i64`"
/// is not the same guarantee as "the converted value fits in `i64`."
///
/// # Pitfall
/// A digit-string length/range check at parse time says nothing about overflow in a
/// later unit conversion — each arithmetic step that can overflow needs its own guard.
#[ doc = "bug_reproducer(BUG-607)" ]
#[ test ]
fn mre_bug607_day_multiply_overflow()
{
  let err = parse_from_now_delta( "+999999999999999d" )
    .expect_err( "a day count this large must overflow the *86400 conversion, not wrap or panic" );
  assert!( err.contains( "overflow" ), "error must name the overflow, got: {err}" );
}

/// Reproduces silent overflow in `parse_from_now_delta`'s `total_secs` accumulation,
/// distinct from `mre_bug607_day_multiply_overflow` — here each individual unit
/// multiply fits in `i64` on its own; only the running sum overflows (BUG-607).
///
/// # Root Cause
/// Same defect class as the sibling MRE above, but exercising the `total_secs +=`
/// accumulation path specifically rather than a single multiply: two components can
/// each individually convert within `i64` range and still overflow once added
/// together, which a guard on the multiply alone would not catch.
///
/// # Why Not Caught
/// Same gap as above — no test exercised any multi-component `from_now::` string
/// anywhere near `i64`'s range; existing coverage used single-digit multi-unit
/// strings like `+1d12h30m`.
///
/// # Fix Applied
/// Same fix as above — `total_secs.checked_add(component)` returns `Err` on overflow
/// instead of wrapping.
///
/// # Prevention
/// Same as above — the accumulation step needs its own guard, independent of whether
/// any single multiply already has one.
///
/// # Pitfall
/// A composite value built from several individually-valid parts is not itself
/// automatically valid — the combining step is a separate arithmetic operation with
/// its own overflow risk.
#[ doc = "bug_reproducer(BUG-607)" ]
#[ test ]
fn mre_bug607_accumulation_overflow_without_single_multiply_overflow()
{
  // Each component's own multiply fits comfortably under i64::MAX (~9.22e18) alone:
  //   69_444_444_444_444d  * 86400 ≈ 6.00e18
  //   1_111_111_111_111_111h * 3600 ≈ 4.00e18
  // but their sum (≈1.00e19) exceeds i64::MAX — this must still be rejected.
  let err = parse_from_now_delta( "+69444444444444d1111111111111111h" )
    .expect_err( "a sum exceeding i64::MAX must overflow even when each component fits alone" );
  assert!( err.contains( "overflow" ), "error must name the overflow, got: {err}" );
}
