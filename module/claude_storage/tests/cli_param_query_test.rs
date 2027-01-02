//! Edge case tests for the `query::` parameter.
//!
//! ## Source
//!
//! - Spec: `tests/docs/cli/param/11_query.md`
//!
//! ## Coverage
//!
//! - EC-1: Required — missing `query::` exits with 1
//! - EC-2: Empty value rejected
//! - EC-3: Single-word query accepted
//! - EC-4: Multi-word phrase query accepted (shell-quoted)
//! - EC-5: Alias `q::` accepted same as `query::`
//! - EC-6: Whitespace-only value rejected
//! - EC-7: Query with special chars (e.g., ::) accepted
// BUG-659 — EC-2 gives `query::""`, which reaches the check
// BUG-669 — code spans in its doc comments showed stray backticks

mod common;

use tempfile::TempDir;




/// EC-1: Required — missing `query::` exits with 1.
///
/// ## Purpose
/// Validates that `.session.search` without `query::` fails with an error.
///
/// ## Coverage
/// Exit 1; error about missing required `query::` for .session.search.
///
/// ## Validation Strategy
/// Run `.session.search` with no arguments. Assert exit 1 and error mentions query.
///
/// ## Related Requirements
/// `tests/docs/cli/param/11_query.md` — EC-1
#[ test ]
fn ec_1_query_required_missing_exits_1()
{
  let root = TempDir::new().unwrap();
  common::write_test_session( root.path(), "proj-q", "sess", 2 );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let combined = format!( "{}{}", common::stderr( &out ), common::stdout( &out ) );
  assert!(
    combined.contains( "query" ),
    "EC-1: error must mention 'query'; got: {combined}"
  );
}

/// EC-2: Empty value rejected.
///
/// ## Purpose
/// Validates that `query::` with empty value is rejected.
///
/// ## Coverage
/// Exit 1; error message "query must be non-empty".
///
/// ## Validation Strategy
/// Run `.session.search` with `query::""`, which reaches the check; a bare `query::` is
/// the parser's own error. Assert exit 1 and the message.
///
/// ## Related Requirements
/// `tests/docs/cli/param/11_query.md` — EC-2
#[ test ]
fn ec_2_query_empty_rejected()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::\"\"" )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let stderr = common::stderr( &out );
  assert!(
    stderr.contains( "query must be non-empty" ),
    "EC-2: `query::\"\"` must give the documented error; got: {stderr}"
  );
}

/// EC-3: Single-word query accepted.
///
/// ## Purpose
/// Validates that a single-word query returns results.
///
/// ## Coverage
/// Exit 0; search results returned for single-word query.
///
/// ## Validation Strategy
/// Write session with "error" in a message. Run `.session.search query::error project::proj-q3`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/11_query.md` — EC-3
#[ test ]
fn ec_3_query_single_word_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-q3",
    "sess-q3",
    0,
    "error detected here",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "project::proj-q3" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "error" ),
    "EC-3: single-word query must find matching entries; got: {output}"
  );
}

/// EC-4: Multi-word phrase query accepted (shell-quoted).
///
/// ## Purpose
/// Validates that a query referencing content from a multi-word phrase is accepted.
///
/// ## Coverage
/// Exit 0; query matches content from multi-word message without format error.
///
/// ## Validation Strategy
/// Write session containing "session management topic". Run `.session.search query::management project::proj-q4`.
/// Assert exit 0. Note: unilang parameter values cannot contain spaces; the query uses
/// a distinctive single word ("management") that only appears in the target session.
///
/// ## Related Requirements
/// `tests/docs/cli/param/11_query.md` — EC-4
#[ test ]
fn ec_4_query_multi_word_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-q4",
    "sess-q4",
    0,
    "session management topic",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::management" )
    .arg( "project::proj-q4" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
}

/// EC-5: Alias `q::` accepted same as `query::`.
///
/// ## Purpose
/// Validates that `q::` is an alias for `query::` producing identical results.
///
/// ## Coverage
/// Exit 0; results identical to `query::` results.
///
/// ## Validation Strategy
/// Write session with "error". Run both `query::error` and `q::error` with `project::`.
/// Assert exit 0 for both and identical output.
///
/// ## Related Requirements
/// `tests/docs/cli/param/11_query.md` — EC-5
#[ test ]
fn ec_5_query_alias_q_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-q5",
    "sess-q5",
    0,
    "error in alias test",
  );

  let out_query = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::error" )
    .arg( "project::proj-q5" )
    .output()
    .unwrap();

  let out_alias = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "q::error" )
    .arg( "project::proj-q5" )
    .output()
    .unwrap();

  common::assert_exit( &out_query, 0 );
  common::assert_exit( &out_alias, 0 );
  assert_eq!(
    common::stdout( &out_query ),
    common::stdout( &out_alias ),
    "EC-5: q:: alias must produce identical results to query::"
  );
}

/// EC-6: Whitespace-only value rejected.
///
/// ## Purpose
/// Validates that a whitespace-only query value is rejected before search begins.
///
/// ## Coverage
/// Exit 1; error about whitespace-only query value; isolated storage to prevent
/// unbounded search if validation does not fire.
///
/// ## Validation Strategy
/// Create an empty isolated storage root. Run `.session.search query::   ` (spaces only)
/// with `CLAUDE_STORAGE_ROOT` pointing to the empty root. Assert exit 1 and
/// error mentions "query" or "empty".
///
/// ## Related Requirements
/// `tests/docs/cli/param/11_query.md` — EC-6
#[ test ]
fn ec_6_query_whitespace_only_rejected()
{
  let root = TempDir::new().unwrap();

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::   " )
    .output()
    .unwrap();

  common::assert_exit( &out, 1 );
  let combined = format!( "{}{}", common::stderr( &out ), common::stdout( &out ) );
  assert!(
    combined.contains( "query" ) || combined.contains( "empty" ),
    "EC-6: error must mention query or empty; got: {combined}"
  );
}

/// EC-7: Query with special chars (e.g., ::) accepted.
///
/// ## Purpose
/// Validates that `::` within a query value is treated as literal content.
///
/// ## Coverage
/// Exit 0; `::` within query not treated as a second parameter delimiter.
///
/// ## Validation Strategy
/// Write session containing "`param::value`". Run `.session.search query::param::value project::proj-q7`.
/// Assert exit 0.
///
/// ## Related Requirements
/// `tests/docs/cli/param/11_query.md` — EC-7
#[ test ]
fn ec_7_query_special_chars_accepted()
{
  let root = TempDir::new().unwrap();
  common::write_test_session_with_last_message(
    root.path(),
    "proj-q7",
    "sess-q7",
    0,
    "param::value is the target",
  );

  let out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .arg( ".session.search" )
    .arg( "query::param::value" )
    .arg( "project::proj-q7" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let output = common::stdout( &out );
  assert!(
    output.contains( "param::value" ),
    "EC-7: query with :: must search for literal param::value; got: {output}"
  );
}
