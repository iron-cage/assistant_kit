//! M2 + AF1 — fixture-backed integration test proving the weight band is derived
//! from a fixture's real size, and changes when that size changes.
//!
//! See `docs/feature/001_context_report.md`'s own Testing section: fixtures live
//! here, not in a consumer, and are reproducible rather than reading whatever a
//! session happens to exist on the developer's machine.

use std::path::PathBuf;

use claude_context_report_core::{ fold_transcript, FoldOptions };
use tempfile::TempDir;

/// Placeholder conversation id for this file's fixtures.
const SESSION : &str = "aaaa0002-0000-4000-8000-000000000002";

/// A `mode` line padded with a `pad` field so its trimmed byte length is exactly
/// `target_len` — lets the test pick a size that lands in a specific, known
/// [`claude_context_report_core::Bands`] position without hand-counting characters.
fn padded_line( target_len : usize ) -> String
{
  let prefix = format!( r#"{{"sessionId":"{SESSION}","version":"2.1.220","type":"mode","mode":"normal","pad":""# );
  let suffix = "\"}";
  let fill_len = target_len.saturating_sub( prefix.len() + suffix.len() );
  let filler = "x".repeat( fill_len );
  let out = format!( "{prefix}{filler}{suffix}" );
  assert_eq!( out.len(), target_len, "padding helper must hit the exact target length" );
  out
}

fn write_fixture( dir : &TempDir, content : &str ) -> PathBuf
{
  let path = dir.path().join( "session.jsonl" );
  std::fs::write( &path, content ).expect( "write fixture" );
  path
}

/// M2 + AF1 — a fixture's own byte size determines its weight band, and changing
/// that size changes the band (forecloses a constant-output implementation).
///
/// ## Purpose
/// Task 564's own anti-faking check: the weight glyph must track real input size,
/// not render the same band regardless of what is folded.
///
/// ## Coverage
/// Default bands are `[256, 1024, 4096, 16384]`. One fixture line padded to exactly
/// 300 bytes (band 2: `256 < 300 <= 1024`); the identical line re-padded to exactly
/// 5000 bytes (band 4: `4096 < 5000 <= 16384`).
///
/// ## Validation Strategy
/// Asserts the exact predicted band for each size, and that the two differ — a
/// stub returning a constant `Weight` would pass the first assertion only by luck
/// and fail the inequality.
///
/// ## Related Requirements
/// task 564 Acceptance Criteria M2, AF1
#[ test ]
fn m2_af1_fixture_byte_size_determines_and_changes_the_weight_band()
{
  let small_dir = TempDir::new().expect( "temp dir" );
  let small_path = write_fixture( &small_dir, &padded_line( 300 ) );
  let small = fold_transcript( &small_path, &FoldOptions::default() ).expect( "fold small" );
  assert_eq!( small.blocks.len(), 1 );
  assert_eq!( small.blocks[ 0 ].bytes, 300 );
  assert_eq!( small.blocks[ 0 ].weight.position(), 2 );

  let large_dir = TempDir::new().expect( "temp dir" );
  let large_path = write_fixture( &large_dir, &padded_line( 5000 ) );
  let large = fold_transcript( &large_path, &FoldOptions::default() ).expect( "fold large" );
  assert_eq!( large.blocks.len(), 1 );
  assert_eq!( large.blocks[ 0 ].bytes, 5000 );
  assert_eq!( large.blocks[ 0 ].weight.position(), 4 );

  assert_ne!( small.blocks[ 0 ].weight.position(), large.blocks[ 0 ].weight.position() );
}
