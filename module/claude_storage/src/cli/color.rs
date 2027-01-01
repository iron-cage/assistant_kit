//! Hand-rolled ANSI color helpers for `.project.show`/`.session.show`/`.session.tail` output — no external
//! color crate dependency (see `docs/cli/readme.md` § Local Style Conventions).
//! Colorizing auto-disables when `NO_COLOR` is set or stdout is not a
//! terminal, so every piped/redirected invocation — including every
//! integration test, which spawns the binary via `std::process::Command` —
//! renders plain text.

use std::io::IsTerminal;

const RESET  : &str = "\u{1b}[0m";
const CYAN   : &str = "\u{1b}[36m";
const YELLOW : &str = "\u{1b}[33m";
const RED    : &str = "\u{1b}[31m";
const GREEN  : &str = "\u{1b}[32m";
const DIM    : &str = "\u{1b}[2m";

fn enabled() -> bool
{
  std::env::var_os( "NO_COLOR" ).is_none() && std::io::stdout().is_terminal()
}

/// The color-emission decision, as an explicit, testable function — callers
/// that need to force a specific outcome (tests) pass `enabled` directly
/// instead of going through the env/TTY auto-detection in `enabled()`. `pub`
/// (not `pub(super)`, unlike the role-specific helpers below) specifically so
/// `tests/` — an external consumer of this crate — can call it directly.
// Fix(BUG-615): clippy flagged this as the one genuinely `pub` function in
//   this file (its `pub(super)` siblings never trigger `missing_inline_in_public_items`
//   or `must_use_candidate`, which only fire on fully-public items).
// Root cause: never checked by clippy at this exact finding before the toolchain pin.
// Pitfall: don't add #[inline]/#[must_use] to the pub(super) siblings too —
//   they're not public, so clippy won't ask for it and it'd be a no-op addition.
#[ inline ]
#[ must_use ]
pub fn wrap( code : &str, text : &str, enabled : bool ) -> String
{
  if enabled
  {
    format!( "{code}{text}{RESET}" )
  }
  else
  {
    text.to_string()
  }
}

/// Colorize a role label (e.g. `User:`, `Assistant`).
pub( super ) fn role( text : &str ) -> String
{
  wrap( CYAN, text, enabled() )
}

/// Colorize a field-name label (e.g. `timestamp`, `content.text`).
pub( super ) fn field_name( text : &str ) -> String
{
  wrap( YELLOW, text, enabled() )
}

/// Colorize an error marker (e.g. `Tool error`).
pub( super ) fn error_marker( text : &str ) -> String
{
  wrap( RED, text, enabled() )
}

/// Colorize a role label by who is speaking — the two roles get distinct hues
/// so a turn's author is readable at a glance without reading the word.
pub( super ) fn speaker( entry_type : claude_storage_core::EntryType, text : &str ) -> String
{
  match entry_type
  {
    claude_storage_core::EntryType::User => wrap( GREEN, text, enabled() ),
    claude_storage_core::EntryType::Assistant => wrap( CYAN, text, enabled() ),
  }
}

/// Colorize secondary chrome (rule lines, relative times, continuation hints).
pub( super ) fn muted( text : &str ) -> String
{
  wrap( DIM, text, enabled() )
}

/// Colorize a tool invocation line.
pub( super ) fn tool( text : &str ) -> String
{
  wrap( YELLOW, text, enabled() )
}
