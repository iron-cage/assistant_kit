//! R1–R8 requirement tests for `fold_transcript` — one independently identifiable
//! test per requirement, against hand-written fixture transcripts.
//!
//! Fixtures use placeholder ids and paths; no line is copied from a real session —
//! matches `claude_storage_core`'s own fixture convention (`tests/context_test.rs`).

use std::path::PathBuf;

use claude_context_report_core::
{
  fold_transcript, Bands, FoldOptions, Force, Layer, PathKind, PathState, RedactionLevel, Src,
};
use tempfile::TempDir;

/// Placeholder conversation id shared by the fixtures.
const SESSION : &str = "aaaa0001-0000-4000-8000-000000000001";

/// Wrap `payload` in the envelope every fixture line shares.
fn line( payload : &str ) -> String
{
  format!( r#"{{"sessionId":"{SESSION}","version":"2.1.220",{payload}}}"# )
}

/// An `attachment` line carrying `payload`.
fn attach( payload : &str ) -> String
{
  line( &format!( r#""type":"attachment","attachment":{{{payload}}}"# ) )
}

/// A temp directory holding one fixture transcript.
struct Fixture
{
  _dir : TempDir,
  path : PathBuf,
}

impl Fixture
{
  /// Write `lines`, newline-joined, as a session file in a fresh temp directory.
  fn new( lines : &[ String ] ) -> Self
  {
    let dir = TempDir::new().expect( "temp dir" );
    let path = dir.path().join( "session.jsonl" );
    std::fs::write( &path, lines.join( "\n" ) ).expect( "write fixture" );
    Self { _dir : dir, path }
  }
}

/// R1 — block rows are emitted in wire order: dense, ascending, never reordered.
///
/// ## Purpose
/// A consumer diffs two reports by diffing rows. If position were assigned by any
/// grouping or sort instead of wire order, two renders of the same session could
/// disagree on which row is which.
///
/// ## Coverage
/// Four distinct envelope kinds in a deliberately non-alphabetical, non-grouped
/// order: a `mode` line, a `user` turn, a catalog attachment, an `assistant` turn.
///
/// ## Validation Strategy
/// Asserts both the position sequence (dense, ascending) and the `Src` sequence
/// match the input order exactly — grouping by `Src` would reorder the latter.
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R1
#[ test ]
fn r1_block_rows_are_in_wire_order()
{
  let fixture = Fixture::new( &[
    line( r#""type":"mode","mode":"normal""# ),
    line( r#""type":"user""# ),
    attach( r#""type":"deferred_tools_delta","addedNames":["WebFetch"]"# ),
    line( r#""type":"assistant""# ),
  ]);

  let report = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold" );

  let positions : Vec< usize > = report.blocks.iter().map( | b | b.position ).collect();
  assert_eq!( positions, vec![ 1, 2, 3, 4 ] );

  let srcs : Vec< Src > = report.blocks.iter().map( | b | b.src ).collect();
  assert_eq!( srcs, vec![ Src::Rem, Src::Usr, Src::Fn, Src::Ast ] );
}

/// R2 — each block gets exactly one `Force` and one `Src` from the closed sets.
///
/// ## Purpose
/// The format spec's `Force`/`Src` columns are closed-set contracts; a block with no
/// assignment, or with a value outside the set, breaks every consumer that switches
/// on them exhaustively.
///
/// ## Coverage
/// A `permission-mode` line (a behavioural constraint) and a tool-roster delta (a
/// capability inventory) — two kinds that must land on different `(Src, Force)` pairs.
///
/// ## Validation Strategy
/// Asserts the exact pair for each, falsifiable against either field disagreeing.
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R2; `docs/format/001_context_report_tables.md`
/// `Src`/`Force` vocabularies
#[ test ]
fn r2_force_and_src_are_assigned_from_the_closed_sets()
{
  let fixture = Fixture::new( &[
    line( r#""type":"permission-mode","permissionMode":"acceptEdits""# ),
    attach( r#""type":"deferred_tools_delta","addedNames":["WebFetch"]"# ),
  ]);

  let report = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold" );

  assert_eq!( ( report.blocks[ 0 ].src, report.blocks[ 0 ].force ), ( Src::Rem, Force::Rule ) );
  assert_eq!( ( report.blocks[ 1 ].src, report.blocks[ 1 ].force ), ( Src::Fn, Force::Catalog ) );
}

/// R3 — every path is attributed to the block row that named it; none is an orphan.
///
/// ## Purpose
/// The path table is a lookup keyed on `Row`; a path with no resolvable owning row
/// breaks that join (`docs/format/001_context_report_tables.md`'s own "two hard
/// rules, both learned from defects").
///
/// ## Coverage
/// A `file` attachment at block position 2, naming one path.
///
/// ## Validation Strategy
/// Asserts exactly one path row is emitted, its `row` equals the attaching block's
/// position, and that position resolves to a real block (never past the end).
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R3
#[ test ]
fn r3_paths_are_attributed_to_their_owning_block_row()
{
  let fixture = Fixture::new( &[
    line( r#""type":"mode","mode":"normal""# ),
    attach( r#""type":"file","filename":"/repo/module/example_core/src/lib.rs""# ),
  ]);

  let report = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold" );

  assert_eq!( report.paths.len(), 1 );
  assert_eq!( report.paths[ 0 ].row, 2 );
  assert_eq!( report.paths[ 0 ].kind, PathKind::File );
  assert!( report.paths[ 0 ].row >= 1 && report.paths[ 0 ].row <= report.blocks.len() );
}

/// R4 — layer rows partition the block table exactly: every row once, no overlap.
///
/// ## Purpose
/// `docs/format/001_context_report_tables.md`: "Layers partition Table 1 exactly."
/// A gap silently drops a row from every rollup view; an overlap double-counts it.
///
/// ## Coverage
/// A user turn, a tool-roster delta, and an assistant turn — three different `Src`
/// values whose layers (`Conversation`, `Injected`, `Conversation`) are not all equal.
///
/// ## Validation Strategy
/// Asserts the union of every layer's `rows` equals `1..=N` with no duplicate, and
/// that the `Conversation` layer specifically holds exactly the conversation rows.
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R4
#[ test ]
fn r4_layers_partition_every_block_row_exactly_once()
{
  let fixture = Fixture::new( &[
    line( r#""type":"user""# ),
    attach( r#""type":"deferred_tools_delta","addedNames":["WebFetch"]"# ),
    line( r#""type":"assistant""# ),
  ]);

  let report = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold" );

  let mut covered : Vec< usize > = report.layers.iter().flat_map( | l | l.rows.clone() ).collect();
  covered.sort_unstable();
  let expected : Vec< usize > = ( 1 ..= report.blocks.len() ).collect();
  assert_eq!( covered, expected, "layers must partition every row exactly once" );

  let conversation = report.layers.iter().find( | l | l.layer == Layer::Conversation ).expect( "conversation layer present" );
  assert_eq!( conversation.rows, vec![ 1, 3 ] );
}

/// R5 — the requested redaction level changes every string field, not only paths.
///
/// ## Purpose
/// `docs/invariant/001_no_private_data.md`: "Path tokenisation is applied to every
/// string column, not just the path table" — a path mentioned inside `Carries` must
/// be tokenised the same as one in the path table.
///
/// ## Coverage
/// The same fixture (one `file` attachment under `/repo`) folded three times, once
/// per `RedactionLevel`.
///
/// ## Validation Strategy
/// Asserts three different, exactly-predicted outputs for the path row, plus that
/// `Off`'s raw path and `Strict`'s placeholder both also appear inside `Carries`.
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R5; `docs/invariant/001_no_private_data.md`
#[ test ]
fn r5_redaction_level_changes_every_path_bearing_field()
{
  let fixture = Fixture::new( &[ attach( r#""type":"file","filename":"/repo/secret/notes.txt""# ) ] );

  let off = fold_transcript( &fixture.path, &FoldOptions { redaction : RedactionLevel::Off, ..FoldOptions::default() } )
    .expect( "fold off" );
  let strict = fold_transcript( &fixture.path, &FoldOptions { redaction : RedactionLevel::Strict, ..FoldOptions::default() } )
    .expect( "fold strict" );
  let paths_level = fold_transcript
  (
    &fixture.path,
    &FoldOptions { redaction : RedactionLevel::Paths, repo_root : Some( PathBuf::from( "/repo" ) ), ..FoldOptions::default() },
  )
    .expect( "fold paths" );

  assert_eq!( off.paths[ 0 ].path, "/repo/secret/notes.txt" );
  assert_eq!( strict.paths[ 0 ].path, "{path}" );
  assert_eq!( paths_level.paths[ 0 ].path, "{repo}/secret/notes.txt" );

  assert!( off.blocks[ 0 ].carries.contains( "/repo/secret/notes.txt" ) );
  assert!( strict.blocks[ 0 ].carries.contains( "{path}" ) );
}

/// R6 — the legend states the bands and redaction level actually used, not a default.
///
/// ## Purpose
/// `docs/format/001_context_report_tables.md`: "a report without it is not a
/// conforming report" — and a legend echoing the wrong bands is worse than none,
/// since it looks conforming while misleading every glyph in the report.
///
/// ## Coverage
/// Deliberately non-default bands, passed through `FoldOptions`.
///
/// ## Validation Strategy
/// Asserts the legend's `bands`/`redaction`/`unit` match what was actually passed in
/// — not `Bands::default()`, which this test never uses.
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R6
#[ test ]
fn r6_legend_states_the_bands_and_redaction_level_actually_used()
{
  let fixture = Fixture::new( &[ line( r#""type":"mode","mode":"normal""# ) ] );
  let custom_bands = Bands::new( [ 10, 20, 30, 40 ] );
  assert_ne!( custom_bands, Bands::default(), "test must use non-default bands to be meaningful" );
  let options = FoldOptions { bands : custom_bands, redaction : RedactionLevel::Paths, repo_root : None };

  let report = fold_transcript( &fixture.path, &options ).expect( "fold" );

  assert_eq!( report.legend.bands, custom_bands );
  assert_eq!( report.legend.redaction, RedactionLevel::Paths );
  assert_eq!( report.legend.unit, "bytes" );
}

/// R7 — an unmodelled kind is counted and still gets its own row, never dropped.
///
/// ## Purpose
/// Mirrors the degradation policy `claude_storage_core` already applies: a schema
/// that has fallen behind the harness's wire format must say so, not silently
/// under-report by discarding what it cannot classify.
///
/// ## Coverage
/// One unmodelled envelope `type` and one unmodelled attachment `type`.
///
/// ## Validation Strategy
/// Asserts both are tallied by name in `unmodelled`, and that each still produced a
/// block row (count unchanged, not silently dropped to fewer rows than lines).
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R7
#[ test ]
fn r7_unmodelled_kinds_are_counted_and_reported_not_dropped()
{
  let fixture = Fixture::new( &[
    line( r#""type":"totally_new_envelope_kind""# ),
    attach( r#""type":"totally_new_attachment_kind","foo":"bar""# ),
  ]);

  let report = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold" );

  assert_eq!( report.unmodelled.get( "totally_new_envelope_kind" ), Some( &1 ) );
  assert_eq!( report.unmodelled.get( "totally_new_attachment_kind" ), Some( &1 ) );
  assert_eq!( report.blocks.len(), 2, "unmodelled kinds must still get their own row" );
  assert!( report.blocks[ 0 ].label.contains( "totally_new_envelope_kind" ) );
}

/// R8 — identical input produces identical output, with no ordering left to chance.
///
/// ## Purpose
/// A hash-container's iteration order is not a wire contract; if any accumulated set
/// leaked through to row order, two folds of the same file could legitimately differ.
///
/// ## Coverage
/// A fixture with several names accumulated into sets (`deferred_tools_delta`,
/// `skill_listing`) — exactly the shape that would expose non-determinism if an
/// unordered container were used internally.
///
/// ## Validation Strategy
/// Folds the same fixture twice and asserts full structural equality.
///
/// ## Related Requirements
/// `docs/feature/001_context_report.md` R8
#[ test ]
fn r8_identical_input_produces_identical_output()
{
  let fixture = Fixture::new( &[
    line( r#""type":"user""# ),
    attach( r#""type":"deferred_tools_delta","addedNames":["WebFetch","Monitor","CronList"]"# ),
    attach( r#""type":"skill_listing","names":["alpha","beta","gamma"],"skillCount":3"# ),
    line( r#""type":"assistant""# ),
  ]);

  let a = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold a" );
  let b = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold b" );

  assert_eq!( a, b );
}

/// A path named by a `compact_file_reference` that does not exist on disk resolves
/// to `PathState::Absent` — a real, order-independent observation, not a stub.
///
/// ## Purpose
/// Pins down `PathState` assignment as data-derived (existence-checked) rather than
/// a constant, complementing R3's attribution-only claim.
///
/// ## Coverage
/// A `compact_file_reference` naming a path inside a temp directory that was never
/// created.
///
/// ## Validation Strategy
/// Asserts the resulting state is exactly `Absent`.
///
/// ## Related Requirements
/// `docs/format/001_context_report_tables.md` `State` vocabulary
#[ test ]
fn path_state_absent_is_derived_from_real_disk_existence()
{
  let dir = TempDir::new().expect( "temp dir" );
  let missing = dir.path().join( "never-created.txt" );
  let fixture = Fixture::new( &[ attach( &format!( r#""type":"compact_file_reference","filename":"{}""#, missing.display() ) ) ] );

  let report = fold_transcript( &fixture.path, &FoldOptions::default() ).expect( "fold" );

  assert_eq!( report.paths[ 0 ].state, PathState::Absent );
}
