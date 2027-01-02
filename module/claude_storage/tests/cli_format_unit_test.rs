//! Unit tests for `src/cli/format.rs` — timestamp rendering, neutralising
//! session text for the terminal, and display-column measuring and eliding.
//!
//! Relocated out of a `#[ cfg( test ) ]` module in the source file: every test
//! in this crate lives under `tests/`. `claude_storage::cli::format` is
//! `#[ doc( hidden ) ] pub` for exactly this purpose (see `src/cli/mod.rs`).
// BUG-650 — `terminal_safe`, `visible_controls` and the timestamp fallbacks
// BUG-651 — `display_width`, `ellipsize` and `ellipsize_start`

use claude_storage::cli::format::
{
  display_width, ellipsize, ellipsize_start, format_clock, format_timestamp, terminal_safe, visible_controls,
};
use chrono::{ DateTime, Local, Utc };

/// `format_clock` must convert to local time, not slice raw UTC digits.
///
/// ## Root Cause
///
/// `format_clock` extracted `HH:MM` by slicing the raw UTC timestamp string
/// directly, never converting off the wire format — so the displayed clock
/// was silently mislabeled as local time while actually being UTC, correct
/// only for readers in UTC+0. See the `Fix(issue-time-not-local)` comment
/// at `src/cli/format.rs:365`.
///
/// ## Why Not Caught
///
/// No test existed for `format_clock` at all before this fix — the function
/// had zero coverage, so a hardcoded raw-UTC-slice bug had nothing to catch
/// it.
///
/// ## Fix Applied
///
/// `format_clock` now parses the timestamp as RFC 3339 via `chrono`,
/// converts `with_timezone( &Local )`, then formats — a genuine timezone
/// conversion instead of a raw string slice. This test computes its
/// expected value via that same `chrono` conversion, so the assertion holds
/// regardless of the machine's own timezone — it fails if the conversion is
/// dropped (regressing to a raw UTC slice) or the format string changes,
/// not because of where it runs.
///
/// ## Prevention
///
/// When a function displays a timestamp to a human, always convert through
/// a real timezone-aware type before formatting — never slice fields
/// directly out of a UTC wire-format string, even though the substring
/// looks like a valid clock reading. Caveat: on a runner whose local
/// timezone is UTC, this assertion is trivially true under both the fixed
/// and the pre-fix (raw-slice) code, so it cannot catch a regression back
/// to raw slicing on such a runner specifically. Forcing a non-UTC zone
/// deterministically would need `TZ` env mutation (`std::env::set_var`,
/// `unsafe` on newer toolchains) — not justified for a Non-Blocking gap
/// when every realistic non-UTC machine, including the one this bug was
/// originally reported from, is covered.
///
/// ## Pitfall
///
/// A bare `HH:MM` with no UTC/zone marker reads as local time to any user
/// — never display one without converting first.
// test_kind: bug_reproducer(issue-time-not-local)
#[test]
fn test_format_clock_converts_to_local_timezone()
{
  let ts = "2025-12-02T09:57:02.237Z";
  let expected = ts.parse::< DateTime< Utc > >().unwrap().with_timezone( &Local ).format( "%H:%M" ).to_string();
  assert_eq!( format_clock( ts ), expected );
}

#[test]
fn test_format_clock_falls_back_to_raw_on_unparseable_input()
{
  assert_eq!( format_clock( "not-a-timestamp" ), "not-a-timestamp" );
}

/// `format_timestamp` must convert to local time, not slice raw UTC digits.
///
/// ## Root Cause
///
/// Same root cause as `format_clock`'s own `Fix(issue-time-not-local)` note
/// (`src/cli/format.rs:365`): `format_timestamp` extracted `{date} HH:MM`
/// by slicing the raw UTC timestamp string directly, never converting off
/// the wire format — so the displayed value was silently mislabeled as
/// local time while actually being UTC.
///
/// ## Why Not Caught
///
/// No test existed for `format_timestamp` at all before this fix — same
/// gap as `format_clock`, just for the sibling function.
///
/// ## Fix Applied
///
/// Same fix as `format_clock`: parses via `chrono`, converts
/// `with_timezone( &Local )`, then formats. This test computes its
/// expected value via that same conversion, so the assertion holds
/// regardless of the machine's own timezone.
///
/// ## Prevention
///
/// See `format_clock`'s own test doc comment above for the general rule.
/// Same UTC-runner caveat applies here: this assertion cannot distinguish
/// the fixed code from the pre-fix raw-slice code on a runner whose local
/// timezone happens to be UTC.
///
/// ## Pitfall
///
/// A bare `{date} HH:MM` with no UTC/zone marker reads as local time to
/// any user — never display one without converting first.
// test_kind: bug_reproducer(issue-time-not-local)
#[test]
fn test_format_timestamp_converts_to_local_timezone()
{
  let ts = "2025-12-02T09:57:02.237Z";
  let expected = ts.parse::< DateTime< Utc > >().unwrap().with_timezone( &Local ).format( "%Y-%m-%d %H:%M" ).to_string();
  assert_eq!( format_timestamp( ts ), expected );
}

#[test]
fn test_format_timestamp_falls_back_to_raw_on_unparseable_input()
{
  assert_eq!( format_timestamp( "not-a-timestamp" ), "not-a-timestamp" );
}

/// A malformed timestamp falls back to its own text, neutralised like all
/// other session text (BUG-650).
#[test]
fn test_timestamp_fallbacks_are_neutralised()
{
  assert_eq!( format_clock( "bad\u{1b}[2Jts" ), "badts" );
  assert_eq!( format_timestamp( "bad\u{1b}]0;title\u{7}ts" ), "badts" );
}

// ── terminal_safe (BUG-650) ─────────────────────────────────────────────────

/// Text holding no control character but newline and tab comes back as it
/// is — the case nearly every block takes.
#[test]
fn test_terminal_safe_keeps_plain_text()
{
  let text = "plain\n\tindented — ✅ 完了\n";
  assert_eq!( terminal_safe( text ), text );
}

/// A line redrawn with `\r` keeps what the terminal would show: later text
/// overwrites from column 0, what it doesn't reach stays, and backspace
/// steps one column left.
#[test]
fn test_terminal_safe_settles_carriage_return_redraws()
{
  assert_eq!( terminal_safe( "50%\r100%" ), "100%" );
  assert_eq!( terminal_safe( "abcdef\rXY" ), "XYcdef" );
  assert_eq!( terminal_safe( "done\r\n" ), "done\n" );
  assert_eq!( terminal_safe( "abc\u{8}\u{8}X" ), "aXc" );
}

/// `ESC [ K` erases as a terminal does — to the end of the line (no
/// parameter, or 0), from its start through the cursor (1), or all of it
/// (2) — and leaves the cursor where it was.
#[test]
fn test_terminal_safe_applies_erase_in_line()
{
  assert_eq!( terminal_safe( "50%\r\u{1b}[K100%" ), "100%" );
  assert_eq!( terminal_safe( "abcdef\r\u{1b}[0Kxy" ), "xy" );
  assert_eq!( terminal_safe( "abcdef\rab\u{1b}[1Kz" ), "  zdef" );
  assert_eq!( terminal_safe( "abc\u{1b}[2KX" ), "   X" );
}

/// Escape sequences are dropped whole — CSI, OSC up to `BEL` or `ST`, DCS,
/// nF and two-byte escapes — an unterminated string runs to the end of its
/// line, and a lone `ESC` is dropped alone.
#[test]
fn test_terminal_safe_drops_escape_sequences_whole()
{
  assert_eq!( terminal_safe( "\u{1b}[31mRED\u{1b}[0m" ), "RED" );
  assert_eq!( terminal_safe( "\u{1b}]0;title\u{7}TEXT" ), "TEXT" );
  assert_eq!( terminal_safe( "\u{1b}]8;;https://x.test\u{1b}\\link\u{1b}]8;;\u{1b}\\" ), "link" );
  assert_eq!( terminal_safe( "\u{1b}Pq#0;2;0;0;0\u{1b}\\X" ), "X" );
  assert_eq!( terminal_safe( "\u{1b}7A\u{1b}8" ), "A" );
  assert_eq!( terminal_safe( "\u{1b}(BX" ), "X" );
  assert_eq!( terminal_safe( "\u{1b}]0;unterminated\nNEXT" ), "\nNEXT" );
  assert_eq!( terminal_safe( "A\u{1b}" ), "A" );
}

/// Every other control character — C0, `DEL`, C1 — is dropped and a tab is
/// kept; the result has as many lines as the input.
#[test]
fn test_terminal_safe_drops_other_controls_and_keeps_lines()
{
  assert_eq!( terminal_safe( "a\u{7}b\u{0}c\u{7f}d\u{9b}e\tf" ), "abcde\tf" );

  let text = "one\r\n\u{1b}[2J\nthree\u{7}";
  assert_eq!( terminal_safe( text ), "one\n\nthree" );
  assert_eq!( terminal_safe( text ).lines().count(), text.lines().count() );
}

// ── visible_controls (BUG-650) ──────────────────────────────────────────────

/// The `fields::` view spells each control character out instead of dropping
/// it; newlines and tabs stay the layout they are.
#[test]
fn test_visible_controls_spells_controls_out()
{
  assert_eq!( visible_controls( "plain — ✅" ), "plain — ✅" );
  assert_eq!( visible_controls( "a\nb\tc" ), "a\nb\tc" );
  assert_eq!( visible_controls( "RED\u{1b}[31m\r\u{7}\u{7f}\u{9b}" ), r"RED\u001b[31m\r\u0007\u007f\u009b" );
}

// ── display_width (BUG-651) ─────────────────────────────────────────────────

/// Columns as a terminal counts them: 2 for wide and fullwidth characters, 0
/// for combining marks, joiners, controls and escape sequences, 1 otherwise,
/// and a tab reaches the next multiple of 8.
#[test]
fn test_display_width_counts_terminal_columns()
{
  assert_eq!( display_width( "" ), 0 );
  assert_eq!( display_width( "abc" ), 3 );
  assert_eq!( display_width( "完了" ), 4 );
  assert_eq!( display_width( "✅ ok" ), 5 );
  assert_eq!( display_width( "⚙ ─│…" ), 5 );
  assert_eq!( display_width( "e\u{301}" ), 1 );
  assert_eq!( display_width( "👩\u{200d}💻" ), 4 );
  assert_eq!( display_width( "\u{ad}" ), 1 );
  assert_eq!( display_width( "\u{1b}[31mRED\u{1b}[0m" ), 3 );
  assert_eq!( display_width( "a\u{7}b" ), 2 );
  assert_eq!( display_width( "\t" ), 8 );
  assert_eq!( display_width( "ab\tc" ), 9 );
}

// ── ellipsize / ellipsize_start (BUG-651) ───────────────────────────────────

/// Elision measures display columns, so a wide character is never split and
/// never miscounted, from either end.
#[test]
fn test_ellipsize_cuts_at_display_columns()
{
  assert_eq!( ellipsize( "abc", 3 ), "abc" );
  assert_eq!( ellipsize( "abcdef", 4 ), "abc…" );
  assert_eq!( ellipsize( "表表表", 4 ), "表…" );
  assert_eq!( display_width( &ellipsize( &"表".repeat( 60 ), 61 ) ), 61 );
  assert_eq!( ellipsize_start( "src/cli/tail.rs", 8 ), "…tail.rs" );
  assert_eq!( ellipsize_start( "表表表", 5 ), "…表表" );
}

/// Colour codes are zero-width and never cut; a colour the cut leaves open is
/// reset after the `…`, so it can't run on into the next line.
#[test]
fn test_ellipsize_passes_colour_codes_through()
{
  assert_eq!( ellipsize( "\u{1b}[33mabcdef\u{1b}[0m", 4 ), "\u{1b}[33mabc…\u{1b}[0m" );
  assert_eq!( ellipsize( "\u{1b}[33mab\u{1b}[0mcdef", 4 ), "\u{1b}[33mab\u{1b}[0mc…" );
  assert_eq!( ellipsize( "\u{1b}[33mabc\u{1b}[0m", 3 ), "\u{1b}[33mabc\u{1b}[0m" );
}
