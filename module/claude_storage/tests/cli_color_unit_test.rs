//! Unit tests for `src/cli/color.rs` — the ANSI color-emission decision.
//!
//! Every integration test in this crate spawns the binary via
//! `std::process::Command`, whose piped stdout is never a terminal — so
//! `color::enabled()`'s TTY check already disables color in every one of
//! them, regardless of `NO_COLOR`. That makes the actual ANSI-wrapping branch
//! of `wrap()` unreachable from any integration test; `wrap()` is `pub`
//! (unlike its role-specific callers, which stay `pub( super )`) for exactly
//! this reason — these two tests are the only place that branch is ever
//! exercised.

use claude_storage::cli::color::wrap;

#[ test ]
fn forced_off_returns_plain_text_unchanged()
{
  let out = wrap( "\u{1b}[36m", "plain", false );
  assert_eq!( out, "plain" );
}

#[ test ]
fn forced_on_wraps_text_in_the_given_code_and_resets()
{
  let out = wrap( "\u{1b}[36m", "colored", true );
  assert_eq!( out, "\u{1b}[36mcolored\u{1b}[0m" );
}
