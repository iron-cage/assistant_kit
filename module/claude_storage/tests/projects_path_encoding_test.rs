//! Tests for `.project.list` path encoding/decoding — `decode_project_display` behavior.
//!
//! ## Coverage
//!
//! Bug reproducers for path display correctness when project paths contain
//! underscores or hyphen-prefixed directory components:
//!
//! | ID    | Issue | What it covers                                                |
//! |-------|-------|---------------------------------------------------------------|
//! | IT-24 | 030   | Hyphen-prefixed topic dirs preserved in display path          |
//! | IT-23 | 029   | Underscore-named dirs decoded correctly (not split on `/`)    |
//! | IT-25 | 031   | `scope::under` excludes underscore-suffix sibling modules     |
//! | IT-26 | 032   | `scope::relevant` excludes underscore-prefix sibling modules  |
//! | IT-60 | 035   | Topic path shown even when topic dir absent from disk (T01)   |
//! | IT-61 | 035   | Topic path shown when topic dir present on disk (T02)         |
//! | IT-62 | 035   | Default-topic path shown when absent from disk (T03)          |
//! | IT-63 | 035   | Base path shown correctly with no topic suffix (T04)          |
//! | IT-64 | 035   | Double-topic storage key shows both topic components (T05)    |
//! | IT-65 | BUG-003 | Display resolves a dot-prefixed mid-path component           |
//! | IT-67 | BUG-003 | `scope::under` excludes a dot-prefixed similar-named sibling  |
//! | IT-68 | BUG-003 | `scope::relevant` excludes a dot-prefixed similar-named sibling |
//! | IT-69 | BUG-509 | `scope::local` excludes a real nested dot-prefixed project    |
//! | IT-70 | BUG-510 | `scope::local` excludes a real nested project named a single special character |
//! | IT-71 | BUG-510 | `scope::local` excludes a real nested project when the anchor's own name ends in a special character |
//! | IT-72 | BUG-511 | `scope::local` excludes a nested project whose name starts with an arbitrary special character |
//! | IT-73 | BUG-511 | `scope::under` excludes a sibling whose name embeds a double-hyphen topic-boundary shape |
//! | IT-74 | BUG-511 | `scope::local` excludes a nested project whose name starts with two consecutive special characters |
//! | IT-75 | BUG-512 | `scope::under` excludes a sibling carrying a synthetic (non-real-dir) topic suffix |
//! | IT-76 | BUG-512 | `scope::relevant` excludes a sibling carrying a synthetic (non-real-dir) topic suffix |
//! | IT-77 | BUG-512 | `.storage.count target::projects scope::under` excludes the same topic-suffixed sibling |
//! | IT-78 | BUG-513 | `scope::local` excludes a real nested project past `encode_path`'s 200-char truncation boundary |
//! | IT-79 | BUG-514 | `scope::under` conservatively includes an ambiguous session when a multi-byte-Unicode sibling wins `best_partial`'s byte-length tie-break over the real anchor |
//! | IT-80 | BUG-516 | `scope::under` excludes a real sibling whose name textually extends the anchor's name, past `encode_path`'s 200-char truncation boundary |
//! | IT-81 | BUG-516 | `scope::under` excludes the same extension-named sibling when it also carries a synthetic topic suffix |
//! | IT-82 | BUG-516 | `scope::local` excludes the same extension-named sibling when it also carries a synthetic topic suffix |
//! | IT-83 | BUG-516 | `scope::around` excludes the same extension-named sibling when it also carries a synthetic topic suffix |
//! | IT-84 | BUG-517 | `scope::relevant` includes a real ancestor whose own encoding independently exceeds the 200-char truncation boundary |
//! | IT-85 | BUG-517 | `scope::under` includes a real descendant whose own encoding independently exceeds the 200-char truncation boundary |
//! | IT-86 | BUG-518 | `scope::under` includes a genuinely ambiguous full-match tie, excludes a tie where no candidate relates to the anchor |
//! | IT-87 | BUG-519 | `scope::under` excludes an unrelated sibling sharing only a shallow real ancestor, both independently >200-char-truncated |
//! | IT-88 | BUG-519 | `scope::under` single-sided-truncation control (isolates which guard excludes the unrelated sibling) |
//! | IT-89 | BUG-519 | `scope::relevant` excludes the same unrelated-sibling shape, ancestor-claim direction |
//! | IT-90 | BUG-522 | `scope::local` excludes a topic-suffixed session of a deeply-nested, separate real project past the 200-char boundary |
//! | IT-91 | BUG-520 | `scope::under` — accepted limitation: a deep shared real ancestor whose own encoding already exceeds 200 chars defeats the IT-87 guard (won't-fix) |
//! | IT-92 | BUG-520 | `scope::relevant` — same accepted limitation, ancestor-claim direction (won't-fix) |
//! | IT-93 | BUG-521 | `scope::under` no longer panics on a real non-ASCII project directory name straddling the 200-byte comparison boundary |
//! | IT-94 | BUG-521 | `scope::relevant` no longer panics on the same non-ASCII boundary-straddling directory name |
//! | IT-95 | BUG-521 | `scope::local` control — unaffected by BUG-521 (no `double_truncated_and_related` call site) |
//! | IT-96 | BUG-523 | `scope::local` — `search_encoded_subtree` preserves a genuine same-encoding sibling collision as ambiguous, not an arbitrary first-match |
//! | IT-97 | BUG-523 | `scope::local` — `search_encoded_subtree` prefers a specific (exact/longer) match over a coincidental short-sibling textual-prefix collision |
//! | IT-98 | BUG-524 | `scope::local` control — anchor's own topic session included with no decoy sibling present |
//! | IT-99 | BUG-524 | `scope::local` includes anchor's own topic session despite an extension-named decoy sibling |
//! | IT-100 | BUG-524 | `scope::under` — same extension-named decoy sibling fix, shared `walk_fs` machinery |
//! | IT-101 | BUG-524 | `scope::relevant` — same extension-named decoy sibling fix, ancestor-claim direction |
//! | IT-102 | BUG-524 | `scope::local` includes anchor's own topic session despite two tied extension-named decoy siblings |
//! | IT-103 | BUG-524 | `scope::local` isolation control — a long, non-extending sibling does not trigger the defect |
//! | IT-104 | BUG-525 | `scope::under` excludes a ghost descendant despite a defer-tripping long extension sibling on a short encoding |
//! | IT-105 | BUG-525 | `scope::local` excludes a nested project's topic session despite the same spurious short-encoding defer |
//! | IT-106 | BUG-526 | `scope::under` excludes a topic-suffixed session ambiguous between two tied Partial candidates unrelated to the anchor |
//! | IT-107 | BUG-524 | `scope::relevant` control — equal-length truncated twin siblings resolve independently in both directions |
//! | IT-108 | BUG-527 | `scope::under` includes a session whose deleted project nests under a deleted intermediate anchor with a special-leading component |
//! | IT-109 | BUG-527 | `scope::around` — same deleted-intermediate-anchor inclusion, under∪relevant entry point |
//! | IT-110 | BUG-524 | `scope::under` control — equal-length truncated extension siblings resolve independently; the shorter bait anchor excludes both |
//! | IT-111 | BUG-528 | `scope::under` includes a session whose true project resolves via a genuine Partial tie one level below an unrelated, coincidentally-colliding sibling |
//! | IT-112 | BUG-529 | `scope::under` excludes a long-topic ghost despite a verified conflicting sibling — a synthetic topic tag alone must not re-arm the truncation-ambiguity defer |
//! | IT-113 | BUG-529 | `scope::under` includes a session under a deleted anchor despite a long decoy sibling — same defective defer, observed via anchor-retreat false-exclusion |
//! | IT-114 | BUG-529 | `scope::under` no-decoy control for IT-113 — isolates the decoy (via the defer) as the sole trigger |
//! | IT-115 | BUG-530 | `scope::under` includes a session under a deleted anchor nested below one of two tied, byte-identically-encoded siblings |
//! | IT-116 | —     | `scope::relevant`/`scope::around` never panic on a non-UTF-8 storage project directory name (verified clean, no fix needed) |
//!
//! Note: IT-60..IT-64 follow IT-59 (`scope::around` tests in `projects_scope_around_test.rs`).
//! IT-27..IT-30 were already allocated in `tests/docs/cli/command/07_project_list.md`
//! for unrelated tests, so the next available block was used here. IT-65 follows
//! IT-64 (next free ID in the shared `.project.list` IT-N sequence). IT-66 is
//! allocated to `scope_under_finds_project_with_dot_prefixed_path` in
//! `projects_scope_test.rs`; IT-67/IT-68 continue the shared sequence from
//! there — combinatorial gap between IT-25/IT-26 (sibling exclusion, no
//! dot-prefix) and IT-65/IT-66 (dot-prefix, no sibling collision). IT-69
//! renames what was originally added as `it_27_...` (a numbering collision
//! with the IT-27..IT-30 reservation above — see git history); IT-70/IT-71
//! continue the sequence for two further `scope::local` bypass shapes found
//! independently during BUG-509's own MAAV re-verification. IT-72/IT-73/IT-74
//! continue the sequence for three further bypass shapes (arbitrary special
//! character, mid-component sibling collision, consecutive leading specials)
//! found during a Tier 5 MAAV Cycle's Round 6 re-verification of BUG-509/510's
//! own fix, all sharing one root cause and fixed together as BUG-511. IT-75
//! /IT-76/IT-77 continue the sequence for BUG-512 (a real sibling wrongly
//! admitted whenever its storage key carries an unresolvable, purely-metadata
//! `--topic` suffix, across `matches_under`/`matches_relevant`/the shared
//! resolver's `.storage.count` call site) and IT-78 for BUG-513 (a real nested
//! project past `encode_path`'s own 200-character truncation boundary,
//! wrongly admitted under `scope::local`) — both found during the same MAAV
//! Cycle's Round 7 re-verification of BUG-511's own just-landed fix. IT-79
//! continues the sequence for BUG-514 (`walk_fs`'s ambiguity tie-break
//! compared candidate `PathBuf`s by raw UTF-8 byte length — a multi-byte
//! Unicode sibling colliding on `encode_component_piece` with a real anchor
//! could out-weigh it purely by byte footprint, not genuine specificity) and
//! IT-80..IT-83 for BUG-516 (a real sibling whose name is a literal prefix-
//! extension of a shorter real match's name — e.g. `ancX8` vs
//! `ancX8-extra-<tail>` — never became a forward-matching candidate at all
//! once its own full piece could not fit within `remaining` past
//! `encode_path`'s 200-char truncation boundary, so BUG-515's single-anchor
//! `search_encoded_subtree` fallback stayed anchored at the shorter match's
//! own dead-end subtree instead), both found empirically, via direct test
//! execution rather than hand-tracing alone, while implementing the fix for
//! BUG-514/515 during the same MAAV Cycle's Round 8 re-verification. IT-84
//! /IT-85 continue the sequence for BUG-517 (single-sided 200-char
//! truncation is provably safe — appending path components only ever
//! lengthens an encoding — but once BOTH an ancestor and descendant
//! independently cross the boundary, each gets a hash suffix derived from
//! its OWN distinct full path string, breaking the ancestor/descendant
//! fast-rejects' literal-prefix assumption even for a genuine relationship)
//! and IT-86 for BUG-518 (`walk_fs`'s Full-match arm had no tie detection at
//! all, unlike the Partial-vs-Partial case; the first fix attempt collapsed
//! a detected tie to the tied candidates' shared parent, which is itself too
//! coarse — a caller's ancestor check against that shared parent can be
//! satisfied even when NEITHER individual tied candidate relates to the
//! query), both found during the same MAAV Cycle's Round 9 re-verification
//! of BUG-514/515/516's own fixes. IT-87/IT-88/IT-89 continue the sequence
//! for BUG-519 (`double_truncated`'s unconditional bypass, introduced by
//! BUG-517's own fix, admitted any two independently-truncated paths sharing
//! only a shallow real ancestor, not just genuine ancestor/descendant pairs),
//! found during the same MAAV Cycle's Round 10 re-verification of
//! BUG-517/518's own fixes. IT-90 continues the sequence for BUG-522 (a
//! topic-suffixed session on a deeply-nested, separate real project's own
//! already-truncated key defeated both `search_encoded_subtree`'s
//! exact-match-only lookup and `matches_local`'s `Partial`-arm ancestor-of
//! fallback, collapsing to the shallower query anchor itself), found by
//! Round 11's Fresh Challenger. IT-91/IT-92 document BUG-520 (Round 11
//! Primary's finding: once the shared real ancestor's OWN pre-truncation
//! encoding already exceeds 200 chars, two genuinely unrelated siblings
//! beneath it inherit an identical first-200-char body, defeating BUG-519's
//! own body-match guard) as an accepted architectural limitation rather than
//! a fix — proven unclosable by any finite-prefix-length string comparison,
//! since the entire 200-byte comparison window is consumed by the shared
//! ancestor's own prefix before either candidate's distinguishing suffix
//! begins; closing it would require storing full untruncated paths, a
//! storage-format change out of scope for this decode-side algorithm.
//! IT-93/IT-94/IT-95 continue the sequence for BUG-521 (Round 11 Dimension
//! Adversary's finding: `double_truncated_and_related`'s raw `a[..200]`/
//! `b[..200]` byte-index slices assumed ASCII-only input, but `dir_name` is
//! read directly off the real filesystem and can contain multi-byte UTF-8
//! characters straddling the byte-200 boundary, panicking the whole scope
//! resolution), fixed by reusing the existing char-boundary-safe
//! `common_prefix_len` helper. BUG-520/521/522 were all found during Round
//! 11's re-verification of BUG-519's own just-landed fix.
//! IT-96/IT-97 continue the sequence for BUG-523 (`search_encoded_subtree`
//! returned `Option<PathBuf>` and short-circuited on the first same-level
//! sibling match, silently dropping any other real candidate — found by
//! Round 12's Primary). A first version of this fix collected every match
//! and treated 2+ as automatically ambiguous, which over-collected: a real
//! short sibling whose name is a coincidental textual prefix of a real long
//! (truncated) sibling's name spuriously tied against the long sibling's
//! own genuine session (found by Round 12's Dimension Adversary, re-run
//! against the first fix version). The revised fix ranks candidates by
//! specificity (exact match, then longest encoding) before declaring
//! ambiguity, closing the gap without reopening BUG-518's own
//! ambiguity-preservation guarantee. IT-98..IT-103 continue the sequence
//! for BUG-524 (`walk_fs`'s BUG-516 extension-sibling promotion block
//! substituted a string-length heuristic — `piece.len() > remaining.len()`
//! — for real verification, so a purely decorative decoy sibling whose name
//! textually extended a correct short anchor's own name could hijack the
//! `Partial` result away from it; found by Round 12's Fresh Challenger). The
//! fix replaces the heuristic promotion with an exact truncation-boundary
//! check that defers to the parent level rather than guessing, letting
//! BUG-523's own corrected `search_encoded_subtree` resolve the real answer
//! via full filesystem verification. BUG-523/524 were both found during the
//! same MAAV Cycle's Round 12 re-verification of BUG-520/521/522's own
//! fixes.
//!
//! IT-104/IT-105 continue the sequence for BUG-525 (Round 13 Primary's
//! finding: BUG-524's defer-to-parent compared `consumed_so_far +
//! piece.len()` against the fixed 200-char truncation boundary but never
//! checked whether the encoding being decoded could have been truncated at
//! all — a ~195-byte extension sibling at a shallow level tripped the
//! defer on a ~34-char encoding, and with `encoded.len() <= 200` the
//! `search_encoded_subtree` rescue the defer's own rationale assumed never
//! ran, so the spuriously-retreated anchor flowed straight to callers'
//! conservative `Partial` disjuncts). IT-106 continues the sequence for
//! BUG-526 (Round 13 Dimension Adversary's finding: the Partial-vs-Partial
//! tie arm still collapsed a genuine tie to the tied candidates' shared
//! parent — the exact false-inclusion shape BUG-518 had already eliminated
//! for the Full arm — because a synthetic `--topic` suffix forces
//! resolution through the Partial arm by preventing
//! `remaining.is_empty()` from ever being reached). The fix preserves the
//! tied set as the new `FsDecodeOutcome::AmbiguousPartial` variant and
//! pushes each caller's relationship check down to the individual
//! candidates, exactly as BUG-518 did for `AmbiguousFull`. IT-108/IT-109
//! continue the sequence for BUG-527 (Round 13 Fresh Challenger's finding:
//! BUG-522's loose `target.starts_with("{encoded}--")` self-match fired at
//! the subtree-search ROOT too, where a deleted deeper path's own
//! special-leading component is stringwise indistinguishable from a
//! synthetic topic suffix — the overconfident `Full` it produced silently
//! stripped the conservative-include disjunct only `Partial` carries,
//! falsely EXCLUDING a session whose true project genuinely nested under
//! the deleted query anchor). The fix suppresses the loose self-match at
//! the search root only, where `walk_fs` has already verified no real
//! descendant consumes any more of the target. IT-107 and IT-110 are
//! PASS-side guards for the equal-length truncated twin/extension shapes
//! (each sibling's own session resolves independently, no cross-leak in
//! either direction, and the shorter bait anchor excludes both), pinning
//! the BUG-524 defer + BUG-523 ranked-search machinery the BUG-526
//! competition rework inherits. BUG-525/526/527 were all found during the
//! same MAAV Cycle's Round 13 re-verification of BUG-523/524's own fixes.
//!
//! IT-111 continues the sequence for BUG-528 (Round 14 Dimension Adversary's
//! finding: BUG-526's `AmbiguousPartial` tie arm reported consumed length 0
//! to the parent level regardless of how many bytes the tied candidates had
//! actually, verifiably consumed — conflating "which candidate wins the tie"
//! (genuinely ambiguous) with "how many bytes every tied candidate consumed"
//! (not ambiguous at all, since a tie requires them to be equal). A tied
//! subtree's own real depth was thus invisible to the parent-level
//! `consider_partial` competition, letting an unrelated shallower sibling
//! whose piece merely lossy-collided with the target win by any nonzero
//! margin). The fix credits the tie's own verified `best_consumed` value
//! instead of a hardcoded 0. Found during the same MAAV Cycle's Round 14
//! re-verification of BUG-525/526/527's own fixes.
#![ cfg( unix ) ]

mod common;

use tempfile::TempDir;




// ─────────────────────────────────────────────────────────────────────────────
// Decode Display — Hyphen-Prefixed Topic Directory (issue-030)
//
// Root Cause: decode_project_display stripped the `--topic` suffix before
// decoding, so `-...-src--default-topic` displayed as `src` even when
// `-default_topic` is a real filesystem directory (the actual working directory).
//
// Why Not Caught: All prior tests used simple session paths with no
// hyphen-prefixed directory components. No test path ended in `/-default_topic`
// or any other `-name` component that the topic strip discarded.
//
// Fix Applied: decode_project_display now tries to extend the decoded base path
// by each `--topic` component as a real filesystem directory. The display uses
// the longest existing path prefix. So `-...-src--default-topic` displays as
// `src/-default_topic` when that directory exists on disk.
//
// Prevention: Test that sessions created from a hyphen-prefixed working
// directory (e.g. `src/-default_topic`) display the full path in the header.
//
// Pitfall: After Fix(issue-035) the existence check in the topic-extension loop
// was removed — topics are now unconditionally joined. The IT-60..IT-62 tests
// verify the absent-dir case. The only remaining existence check is on the base
// path decode (used for underscore/slash ambiguity resolution), which is correct.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(issue-030)
fn it_24_decode_display_includes_hyphen_prefixed_topic_dir()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  // Project path ending in a hyphen-prefixed directory (the real CWD pattern)
  let project = root.path().join( "src" ).join( "-default_topic" );
  // Create the actual directories so the existence check passes
  std::fs::create_dir_all( &project ).expect( "create src/-default_topic dir" );
  common::write_path_project_session( &storage_root, &project, "session-topic-dir-test", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )

    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "-default_topic" ),
    "display path must include hyphen-prefixed topic dir '-default_topic'; got:\n{s}"
  );
  assert!(
    !s.lines().any( | l | l.trim_end().ends_with( "src:" ) ),
    "display path must NOT be truncated to 'src' when '-default_topic' exists; got:\n{s}"
  );
  assert!( s.contains( "session-topic-dir-test" ), "session ID must appear; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// Decode Display — Underscore Directory Names (issue-029)
//
// Root Cause: encode_path converts `_` → `-` (lossy). The heuristic decoder
// defaults to path separator (`/`) for all unrecognized `-` boundaries, so
// underscore-named directories like `my_project` decode to `wip/core` in the
// display path.
//
// Why Not Caught: All prior tests used simple single-word project dir names
// (e.g., "proj", "agent_filter_proj"). No test path had underscore-named
// intermediate components like `my_project/project`.
//
// Fix Applied: decode_project_display now checks whether the heuristic-decoded
// path exists on the filesystem. If not, it falls back to decode_path_via_fs
// which walks the real directory tree, choosing `/` vs `_` at each `-` boundary
// by calling is_dir() on the candidate path prefix.
//
// Prevention: Test project paths that contain underscore-named intermediate
// directories. The test must also create those directories on disk so the
// filesystem walk can verify existence.
//
// Pitfall: decode_path_via_fs requires the project directory to exist at display
// time. Deleted or remote projects fall back to the raw encoded storage dir name.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(issue-029)
fn it_23_decode_display_preserves_underscore_named_dirs()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  // Project path with underscore-named directory component
  let project = root.path().join( "my_project" ).join( "myproject" );
  // Create the actual directories so filesystem-guided decode can verify existence
  std::fs::create_dir_all( &project ).expect( "create project dir with underscore component" );
  common::write_path_project_session( &storage_root, &project, "session-underscore-test", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )

    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "my_project" ),
    "display path must preserve underscore: 'my_project' not 'wip/core'; got:\n{s}"
  );
  assert!(
    !s.lines().any( | l | l.contains( "wip/core" ) ),
    "display path must NOT split my_project into wip/core; got:\n{s}"
  );
  assert!( s.contains( "session-underscore-test" ), "session ID must appear; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Sibling Module Exclusion (issue-031)
//
// Root Cause: encode_path maps both `_` and `/` to `-`. The `under` predicate
// used string starts_with on encoded forms, so a sibling `base_extra/` passed
// the same prefix check as a child `base/sub/`: both encoded forms start with
// the `base-` prefix. String comparison cannot distinguish path-separator `/`
// from underscore `_` in encoded form.
//
// Why Not Caught: All prior scope::under tests used simple single-word base dirs
// (e.g., "workspace"). No test had a sibling whose name was the base name plus
// an underscore suffix, simulating real module naming like `claude_storage_core`
// next to `claude_storage`.
//
// Fix Applied: Two-stage predicate. String prefix is fast-reject only. Candidates
// passing string check (not exact) are verified via decode_path_via_fs +
// Path::starts_with. Path::starts_with is component-wise: Path("/x/base_extra")
// does NOT start_with Path("/x/base") even though string "/x/base_extra"
// starts_with "/x/base".
//
// Prevention: Always test scope::under with a sibling whose encoded form shares the
// base encoded prefix (underscore-suffix sibling). Create all directories on disk
// so decode_path_via_fs can resolve them correctly.
//
// Pitfall: decode_path_via_fs returns None for deleted/remote paths. The fixed
// predicate uses unwrap_or(true) (conservative include) to avoid silently dropping
// sessions from projects that existed when the session was created.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(issue-031)
fn it_25_scope_under_excludes_underscore_named_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // Simulate: base = module/claude_storage
  //           child = module/claude_storage/sub  (under base → must appear)
  //           sibling = module/base_extra         (NOT under base → must not appear)
  let base    = root.path().join( "base" );
  let child   = base.join( "sub" );
  let sibling = root.path().join( "base_extra" );

  // Directories must exist on disk: decode_path_via_fs uses is_dir() to walk.
  // Without real dirs the walker returns None → unwrap_or(true) includes all.
  std::fs::create_dir_all( &child ).expect( "create child dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );

  common::write_path_project_session( &storage_root, &child,   "session-it25-child",   2 );
  common::write_path_project_session( &storage_root, &sibling, "session-it25-sibling", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", base.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it25-child" ),
    "must contain session-it25-child (child base/sub is under base); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it25-sibling" ),
    "must NOT contain session-it25-sibling (sibling base_extra is NOT under base); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Sibling Module Exclusion (issue-032)
//
// Root Cause: encode_path maps both `_` and `/` to `-`. The `relevant` scope
// predicate (is_relevant_encoded) uses string starts_with: encoded_base
// starts_with(dir_name + "-"). A sibling `base/` passed the same prefix check
// as a real ancestor: if base_path is `/tmp/base_extra`, the project at `/tmp/base`
// (encoded `-tmp-base`) matched because `-tmp-base-extra` starts with `-tmp-base-`.
// String comparison cannot distinguish `/` from `_` in encoded form.
//
// Why Not Caught: All prior scope::relevant tests used simple ancestor chains
// (e.g., /a, /a/b, /a/b/c). No test had a sibling whose encoded name was a
// prefix of the current path's encoded form — the `base` vs `base_extra` pattern.
//
// Fix Applied: Two-stage predicate in the `"relevant"` arm of project_matches.
// is_relevant_encoded is fast-reject only. Exact encoded match returns true.
// Prefix-match candidates are verified via decode_path_via_fs +
// base_path.starts_with(decoded_path). Path::starts_with is component-wise:
// Path("/x/base_extra").starts_with(Path("/x/base")) → false.
//
// Prevention: Always test scope::relevant with a project whose name is a
// string prefix of the current path's name (underscore-suffix sibling).
// Create all directories on disk so decode_path_via_fs can resolve them.
//
// Pitfall: Same as issue-031 fix for scope::under — decode_path_via_fs returns
// None for deleted/remote paths; is_none_or provides conservative include.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(issue-032)
fn it_26_scope_relevant_excludes_underscore_named_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // Simulate: sibling = base      (NOT an ancestor of base_extra despite prefix match)
  //           target  = base_extra (current path; encoded -...-base-extra)
  // /base encoded to `-...-base`; `/base_extra` encoded to `-...-base-extra`.
  // Without fix: is_relevant_encoded returns true because encoded_base starts
  // with (dir_name + "-"), making scope::relevant include /base as a false ancestor.
  let sibling = root.path().join( "base" );
  let target  = root.path().join( "base_extra" );

  // Directories must exist on disk: decode_path_via_fs uses is_dir() to walk.
  // Without real dirs the walker returns None → is_none_or(true) includes all.
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );
  std::fs::create_dir_all( &target ).expect( "create target dir" );

  common::write_path_project_session( &storage_root, &sibling, "session-it26-sibling", 2 );
  common::write_path_project_session( &storage_root, &target,  "session-it26-target",  2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", target.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it26-target" ),
    "must contain session-it26-target (current project at base_extra); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it26-sibling" ),
    "must NOT contain session-it26-sibling (/base is NOT an ancestor of /base_extra); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Nested Dot-Prefixed Project False-Match (BUG-509)
//
// Root Cause: project_matches's "local" arm used a naive string check —
// dir_name == encoded_base || dir_name.starts_with(format!("{encoded_base}--"))
// — with no filesystem verification, unlike scope::under/relevant
// (matches_under/matches_relevant, both fixed by BUG-003). A REAL nested
// project whose path component starts with a non-alphanumeric character (e.g.
// `.venv`) encodes to exactly `{encoded_base}--venv` (encode_path's `--`
// topic-boundary marker for a component whose first char is normalized away),
// so it satisfies the naive starts_with("{encoded_base}--") check even though
// it is a genuine, separate, nested project — not a topic-suffix alias of the
// anchor itself.
//
// Why Not Caught: BUG-003's fix (issue-031/032) added filesystem verification
// to scope::under and scope::relevant, but scope::local's own inline check in
// project_matches was never updated to match — no test exercised scope::local
// with a real, dot-prefixed nested project directory.
//
// Fix Applied: New matches_local() function mirrors matches_under's shape:
// exact match returns true; a "--"-shaped candidate is verified via
// decode_path_via_fs; if it resolves to a REAL path, only match when that path
// EXACTLY equals base_path (scope::local means the anchor itself, never a
// descendant); an unresolvable candidate (genuine synthetic topic tag, no real
// directory) is conservatively included, same fallback philosophy as
// matches_under/matches_relevant.
//
// Prevention: Always test scope::local with a real nested project directory
// whose name is non-alphanumeric-prefixed (dot-prefixed child). Create all
// directories on disk so decode_path_via_fs can resolve them.
//
// Pitfall: decode_path_via_fs returns None for deleted/remote paths. The fixed
// predicate uses map_or(true, ...) (conservative include) for unresolvable
// candidates, exactly like matches_under/matches_relevant — do not special-case
// "local" to be stricter than that fallback philosophy.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-509)
fn it_69_scope_local_excludes_nested_dot_prefixed_project()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // Simulate: anchor = module/claude_storage        (scope::local target)
  //           victim = module/claude_storage/.venv  (REAL nested project;
  //                     encodes to {encoded_anchor}--venv — collides with the
  //                     naive starts_with("{encoded_base}--") check)
  let anchor = root.path().join( "anchor" );
  let victim = anchor.join( ".venv" );

  // Directories must exist on disk: decode_path_via_fs uses is_dir() to walk.
  // Without real dirs the walker returns None → map_or(true, ...) includes all.
  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &victim ).expect( "create victim dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it69-anchor", 2 );
  common::write_path_project_session( &storage_root, &victim, "session-it69-victim", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it69-anchor" ),
    "must contain session-it69-anchor (anchor is the scope::local target); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it69-victim" ),
    "must NOT contain session-it69-victim (anchor/.venv is a distinct nested project, not a topic alias of anchor); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// Decode Display — Absent Topic Directory (issue-035)
//
// Root Cause: `decode_project_display` checks `candidate.exists()` before
// extending the decoded base path with a topic component. When the topic
// directory (`-commit`) is absent from disk, the extension is skipped and
// the function returns only the base path. Violates the display-path
// invariant: the storage key records the CWD at session start; current
// filesystem state is irrelevant to session attribution.
//
// Why Not Caught: The issue-030 fix was tested only with extant topic
// directories (`create_dir_all` before running). No test exercised the case
// where the topic directory had been deleted, so the guard was never
// challenged.
//
// Fix Applied: Remove the `candidate.exists()` guard in the topic-extension
// loop — always join unconditionally. The storage key is the authoritative
// CWD record; disk state at query time must not affect session attribution.
//
// Prevention: Every bug_reproducer for `decode_project_display` must include
// both an extant-dir variant and an absent-dir variant to exercise both
// branches.
//
// Pitfall: Do NOT remove the `h.exists()` check on the base path decode —
// that guard enables the filesystem-guided fallback for underscore/slash
// ambiguity and is correct. Only the topic-loop guard (`if candidate.exists()`
// inside `for &topic in &parts[1..]`) is the bug.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(issue-035)
fn projects_shows_topic_path_when_topic_dir_absent()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  // Base project dir must exist so decode_project_display base-path decode succeeds.
  let project = root.path().join( "myproject" );
  std::fs::create_dir_all( &project ).expect( "create project base dir" );
  // Build storage key for the topic project (base + --commit suffix).
  let encoded_base = claude_storage_core::encode_path( &project ).expect( "encode project path" );
  let topic_project_id = format!( "{encoded_base}--commit" );
  // Write session into the topic project dir. Do NOT create -commit dir on disk.
  common::write_test_session( &storage_root, &topic_project_id, "session-t01-absent-commit", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )

    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "/-commit" ),
    "display path must include topic '/-commit' even when dir is absent from disk; got:\n{s}"
  );
  assert!(
    !s.lines().any( | l | l.trim_end().ends_with( "myproject:" ) ),
    "display path must NOT be truncated to 'myproject:' when topic dir is absent; got:\n{s}"
  );
  assert!( s.contains( "session-t01-absent-commit" ), "session must appear in output; got:\n{s}" );
}

#[ test ]
fn projects_shows_topic_path_when_topic_dir_present()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  // Create base AND topic dir on disk — non-regression: behavior must match T01.
  let project   = root.path().join( "myproject" );
  let topic_dir = project.join( "-commit" );
  std::fs::create_dir_all( &topic_dir ).expect( "create myproject/-commit dir" );
  // Build storage key.
  let encoded_base = claude_storage_core::encode_path( &project ).expect( "encode project path" );
  let topic_project_id = format!( "{encoded_base}--commit" );
  common::write_test_session( &storage_root, &topic_project_id, "session-t02-present-commit", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )

    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "/-commit" ),
    "display path must include topic '/-commit' when dir is present on disk; got:\n{s}"
  );
  assert!( s.contains( "session-t02-present-commit" ), "session must appear; got:\n{s}" );
}

#[ test ]
// bug_reproducer(issue-035)
fn projects_shows_default_topic_path_when_topic_dir_absent()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  let project = root.path().join( "myproject" );
  std::fs::create_dir_all( &project ).expect( "create project base dir" );
  let encoded_base = claude_storage_core::encode_path( &project ).expect( "encode project path" );
  // "--default-topic" suffix: topic component "default-topic" → dir "-default_topic".
  let topic_project_id = format!( "{encoded_base}--default-topic" );
  // Write session. Do NOT create -default_topic dir on disk.
  common::write_test_session( &storage_root, &topic_project_id, "session-t03-absent-default-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )

    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "/-default_topic" ),
    "display path must include '/-default_topic' even when dir is absent; got:\n{s}"
  );
  assert!(
    s.contains( "session-t03-absent-default-topic" ),
    "session must appear in output; got:\n{s}"
  );
}

#[ test ]
fn projects_shows_base_path_with_no_topic()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  let project = root.path().join( "myproject" );
  std::fs::create_dir_all( &project ).expect( "create project dir" );
  common::write_path_project_session( &storage_root, &project, "session-t04-no-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )

    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-t04-no-topic" ), "session must appear; got:\n{s}" );
  // No topic suffix in storage key — path must not include any topic component.
  assert!(
    !s.contains( "/-commit" ),
    "no topic in storage key — must not show /-commit; got:\n{s}"
  );
  assert!(
    !s.contains( "/-default_topic" ),
    "no topic in storage key — must not show /-default_topic; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// Decode Display — Double-Topic Storage Key (issue-035, T05)
//
// Root Cause: decode_project_display decodes the full storage key in one
// call to decode_storage_base (Fix issue-035 / BUG-003). For a storage key
// `{base}--default-topic--commit`, the naive `claude_storage_core::decode_path`
// heuristic chains BOTH `--` markers into successive hyphen-prefixed display
// components on its own: base → base/-default_topic → base/-default_topic/-commit.
//
// Why Not Caught: All issue-035 tests used single-topic suffixes only
// (`--commit` or `--default-topic`). Multiple `--` separators in one key
// were not exercised.
//
// Fix Applied: No code change needed — Fix(issue-035) already handles this
// correctly. This test guards against regression.
//
// Prevention: Whenever adding topic-extension tests, include a multi-topic
// variant to verify the naive heuristic's `--`-chaining handles multiple
// topic markers in one key.
//
// Pitfall: Claude Code could in principle create `{base}--default-topic--commit`
// for a session from `base/-default_topic/-commit`. Both topic components must
// appear in the display path.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn projects_shows_both_topic_components_for_double_topic_key()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  let project = root.path().join( "myproject" );
  std::fs::create_dir_all( &project ).expect( "create project base dir" );
  let encoded_base = claude_storage_core::encode_path( &project ).expect( "encode project path" );
  // Storage key with two topic components: "--default-topic--commit".
  let topic_project_id = format!( "{encoded_base}--default-topic--commit" );
  // Write session. Do NOT create topic dirs on disk — absence must not drop either topic.
  common::write_test_session( &storage_root, &topic_project_id, "session-t05-double-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )

    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "/-default_topic" ),
    "display path must include first topic '/-default_topic'; got:\n{s}"
  );
  assert!(
    s.contains( "/-commit" ),
    "display path must include second topic '/-commit'; got:\n{s}"
  );
  assert!( s.contains( "session-t05-double-topic" ), "session must appear in output; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// Decode Display — Dot-Prefixed Path Component (BUG-003)
//
// Root Cause: Fix(BUG-366) generalized encode_path's substitution from
// `_`-only to the full non-alphanumeric character class, so a dot-prefixed
// path component (e.g. `.hidden_base`) now produces the identical `--`
// marker as a genuine `--topic` suffix. `walk_fs` had no DFS option for the
// empty split piece this produces at a `--` boundary, so it silently dropped
// the leading special character and could never resolve the real directory.
//
// Why Not Caught: IT-23/IT-24 cover underscore-named and hyphen-prefixed
// components, but neither used a project path with a `.`-prefixed MID-PATH
// component that is not itself a topic suffix.
//
// Fix Applied: `walk_fs` gained option C — on an empty piece, commit the
// current segment first, then try `.`, `_`, `-` as the candidate first
// character of the next component, accepting whichever exists on disk.
//
// Prevention: Any project path built under a dot/underscore/hyphen-prefixed
// directory now exercises this path.
//
// Pitfall: Use an EXPLICIT dot-prefixed directory name, not
// `tempfile::TempDir`'s own incidental `.tmpXXXXXX` naming — the test's
// intent must be self-evident and independent of the temp-file crate's
// internal naming scheme.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-003)
fn it_65_decode_display_resolves_dot_prefixed_path_component()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );
  // Explicit dot-prefixed mid-path component — not a topic suffix.
  let hidden_base = root.path().join( ".hidden_base" );
  let project = hidden_base.join( "child" );
  std::fs::create_dir_all( &project ).expect( "create .hidden_base/child dir" );
  common::write_path_project_session( &storage_root, &project, "session-it65-dot-prefixed", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::global" )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "/.hidden_base/child" ),
    "display path must resolve the dot-prefixed component; got:\n{s}"
  );
  assert!( s.contains( "session-it65-dot-prefixed" ), "session must appear; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under / scope::relevant — dot-prefixed sibling with a similar name
// (BUG-003 combinatorial gap: it_25/it_26 cover sibling-exclusion without a
// dot-prefix; it_65 covers dot-prefix without a sibling-name collision. This
// pair combines both — `.my_config` vs `.my_config_extra` — since neither
// prior test exercises the interaction between walk_fs option C (dot-prefix
// resolution) and the sibling-exclusion fs verification in matches_under /
// matches_relevant. Directories must exist on disk, same as it_25/it_26:
// decode_path_via_fs uses is_dir()/exists() to walk; without real dirs the
// walker returns None and the conservative-include fallback would wrongly
// include the sibling.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-003)
fn it_67_scope_under_excludes_dot_prefixed_similar_named_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // base is `.my_config`; sibling `.my_config_extra` must NOT be treated as
  // nested under base even though it shares the encoded `-my-config` prefix.
  let base    = root.path().join( ".my_config" );
  let sibling = root.path().join( ".my_config_extra" );
  let child   = base.join( "child" );

  std::fs::create_dir_all( &child ).expect( "create .my_config/child dir" );
  std::fs::create_dir_all( &sibling ).expect( "create .my_config_extra dir" );

  common::write_path_project_session( &storage_root, &base,    "session-it67-base",    2 );
  common::write_path_project_session( &storage_root, &sibling, "session-it67-sibling", 2 );
  common::write_path_project_session( &storage_root, &child,   "session-it67-child",   2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", base.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it67-base" ),  "must include base itself; got:\n{s}" );
  assert!( s.contains( "session-it67-child" ), "must include child of base; got:\n{s}" );
  assert!(
    !s.contains( "session-it67-sibling" ),
    "scope::under must EXCLUDE dot-prefixed sibling `.my_config_extra`; got:\n{s}"
  );
}

#[ test ]
// bug_reproducer(BUG-003)
fn it_68_scope_relevant_excludes_dot_prefixed_similar_named_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // cwd is deep inside `.my_config_extra`; sibling `.my_config` must NOT be
  // treated as an ancestor even though its encoded prefix matches.
  let sibling   = root.path().join( ".my_config" );
  let base_path = root.path().join( ".my_config_extra" ).join( "sub" );
  let unrelated = root.path().join( "other" );

  std::fs::create_dir_all( &sibling ).expect( "create .my_config dir" );
  std::fs::create_dir_all( &base_path ).expect( "create .my_config_extra/sub dir" );
  std::fs::create_dir_all( &unrelated ).expect( "create other dir" );

  common::write_path_project_session( &storage_root, &sibling,   "session-it68-sibling",   2 );
  common::write_path_project_session( &storage_root, &base_path, "session-it68-base",      2 );
  common::write_path_project_session( &storage_root, &unrelated, "session-it68-unrelated", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", base_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it68-base" ), "must include base project; got:\n{s}" );
  assert!(
    !s.contains( "session-it68-sibling" ),
    "scope::relevant must EXCLUDE dot-prefixed sibling `.my_config` despite shared encoded prefix; got:\n{s}"
  );
  assert!( !s.contains( "session-it68-unrelated" ), "must exclude unrelated project; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Single-Special-Character Nested Directory Bypass (BUG-510)
//
// Root Cause: when a real nested project's ENTIRE path component is a single
// non-alphanumeric character (e.g. `_` or `-`), encode_path collapses it to a
// bare `--` marker with NOTHING after it. decode_path_via_fs's walk_fs then
// splits the encoded name into two consecutive empty pieces at that boundary.
// walk_fs's candidate-resolution loop tried `.` as the first candidate
// character regardless of whether anything followed it; when the remaining
// piece is itself empty, this produces a bare `.` segment, and
// `base.join(".")` trivially `.exists()` (Path's Components iterator drops
// non-leading `.` components, so `base.join(".") == base` under PartialEq) —
// so the walk always "resolved" back to the anchor itself, never reaching the
// real single-char-named directory.
//
// Why Not Caught: BUG-509's own regression test (IT-69) only exercised a
// multi-character topic-suffix component (`.venv`); no existing test used a
// nested directory whose name was ONLY a single special character.
//
// Fix Applied: walk_fs now skips the bare `.` candidate specifically when the
// remaining piece is empty (that shape can never correspond to a real,
// encodable directory name), letting the `_`/`-` candidates run and correctly
// resolve to the real single-char-named directory instead.
//
// Prevention: When testing filesystem-walk decoders, always include a
// same-shape variant where the ENTIRE component collapses to nothing after
// its leading-character marker is stripped, not just multi-character ones.
//
// Pitfall: do not special-case this in matches_local — the fix belongs in
// walk_fs, since matches_under/matches_relevant share the exact same hole.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-510)
fn it_70_scope_local_excludes_single_char_nested_project()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // victim's entire path component is a single underscore — encode_path
  // collapses it to a bare `--` marker with nothing after it.
  let anchor = root.path().join( "anchor" );
  let victim = anchor.join( "_" );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &victim ).expect( "create victim dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it70-anchor", 2 );
  common::write_path_project_session( &storage_root, &victim, "session-it70-victim", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it70-anchor" ),
    "must contain session-it70-anchor (anchor is the scope::local target); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it70-victim" ),
    "must NOT contain session-it70-victim (anchor/_ is a distinct nested project, not the anchor itself); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Trailing-Special-Character Anchor Name Bypass (BUG-510)
//
// Root Cause: encode_path produces the identical `--` marker whether a
// component's FIRST character is special (the case walk_fs's Option C
// already handled) or the PRECEDING component's LAST character is special —
// the component's own trailing normalized `-` and the ordinary `-` separator
// before the next component concatenate into the same two bytes. When the
// scope::local ANCHOR's own final path component ends in a special character
// (e.g. a directory literally named `myproject-`), its encoded form itself
// ends in a stray `-`; the fast-reject `starts_with("{eb}--")` then
// false-positives on an unrelated but genuinely nested real project, and
// walk_fs's decode (which only ever tried attaching the special character to
// the START of the NEXT piece, never the END of the current one) could never
// reconstruct the anchor's own trailing character to disprove the match —
// falling through to the conservative-include fallback.
//
// Why Not Caught: every existing scope::local regression test used an anchor
// name containing only alphanumeric characters; none varied the ANCHOR's own
// trailing character, only the nested victim's.
//
// Fix Applied: walk_fs now also tries appending a trailing special character
// to the accumulated segment (committing it as a directory) before
// continuing the walk fresh from the next piece — trying both "the marker
// belongs to what comes after" and "the marker belongs to what came before"
// interpretations, exactly as the module's own doc comment already commits
// to doing via filesystem verification for other ambiguous cases.
//
// Prevention: scope::local regression tests must vary the ANCHOR's own
// trailing character (`.`, `_`, literal `-`), not only the nested victim's
// leading character — both sides of a `--` boundary are ambiguous.
//
// Pitfall: matches_under/matches_relevant share the same walk_fs machinery
// and the same hole; the fix lives in walk_fs so all three benefit.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-510)
fn it_71_scope_local_excludes_trailing_special_char_anchor_nested_project()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // anchor's OWN name ends in a trailing literal hyphen; victim is a REAL,
  // separate nested project (dot-prefixed) one level under it.
  let anchor = root.path().join( "myproject-" );
  let victim = anchor.join( ".venv" );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &victim ).expect( "create victim dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it71-anchor", 2 );
  common::write_path_project_session( &storage_root, &victim, "session-it71-victim", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it71-anchor" ),
    "must contain session-it71-anchor (anchor is the scope::local target); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it71-victim" ),
    "must NOT contain session-it71-victim (myproject-/.venv is a distinct nested project, not the anchor itself); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Arbitrary Non-Alphanumeric Character Bypass (BUG-511)
//
// Root Cause: walk_fs's old candidate-character set for resolving a `--`
// boundary was hardcoded to `.`, `_`, and literal `-` — but encode_path (and
// docs/invariant/001_path_encoding.md's documented contract) normalizes
// EVERY non-alphanumeric byte identically, not just those three. A nested
// project whose leading path component starts with any OTHER special
// character (e.g. `!`) produces the same `--` marker but could never be
// resolved by the fixed candidate set, falling through to the
// conservative-include fallback that matches_local relies on to distinguish
// a real nested project from a topic-suffix alias.
//
// Why Not Caught: every existing scope::local bypass regression (IT-69/70/71)
// used `.` or `_` or a literal `-` as the special character; none tried an
// arbitrary other non-alphanumeric byte.
//
// Fix Applied: walk_fs (and decode_path_via_fs) no longer guess a candidate
// character at all — they enumerate REAL directory entries and forward-encode
// each one's name via encode_component_piece (the same function encode_path
// itself calls), matching by construction regardless of which
// non-alphanumeric byte produced a hyphen run.
//
// Prevention: scope::local bypass regressions must include at least one case
// using a special character outside the old `.`/`_`/`-` candidate set, to
// guard against ever reintroducing a finite candidate list.
//
// Pitfall: matches_under/matches_relevant share the same walk_fs machinery
// and the same hole; the fix lives in walk_fs so all three benefit.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-511)
fn it_72_scope_local_excludes_nested_project_with_arbitrary_special_leading_char()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // victim's leading path component starts with `!` — a non-alphanumeric
  // byte outside walk_fs's old hardcoded `.`/`_`/`-` candidate set.
  let anchor = root.path().join( "anchor72" );
  let victim = anchor.join( "!important" );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &victim ).expect( "create victim dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it72-anchor", 2 );
  common::write_path_project_session( &storage_root, &victim, "session-it72-victim", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it72-anchor" ),
    "must contain session-it72-anchor (anchor is the scope::local target); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it72-victim" ),
    "must NOT contain session-it72-victim (anchor72/!important is a distinct nested project, not the anchor itself); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Mid-Component Sibling Collision Bypass (BUG-511)
//
// Root Cause: walk_fs's old options only ever tried to resolve a `--`
// boundary as EITHER a component boundary (splitting into two components)
// OR a single trailing/leading special character — never "this whole run of
// hyphens is literal characters embedded inside one real component that is
// never split at all". A sibling directory whose own literal name extends
// the anchor's encoded prefix with an embedded `--` (e.g. anchor `sibfoo73`
// next to sibling `sibfoo73--extra`) passed the fast `starts_with("{eb}-")`
// pre-filter but could never be correctly decoded back to its own real
// (non-nested) path, falling through to the conservative-include fallback
// and letting an unrelated sibling's sessions leak into scope::under.
//
// Why Not Caught: every existing scope::under sibling-exclusion regression
// (IT-25) used a plain underscore/hyphen suffix on the sibling's name, never
// a sibling name containing an embedded double-hyphen identical to the
// anchor's own topic-boundary marker shape.
//
// Fix Applied: walk_fs now enumerates real directory entries and
// forward-encodes each one's own name via encode_component_piece, so the
// sibling's OWN full name (including its embedded `--`) is matched as a
// single real component rather than guessed at — resolving to the sibling's
// own real, non-nested path.
//
// Prevention: scope::under/relevant sibling-exclusion regressions must
// include a sibling name containing an embedded run of hyphens shaped like a
// real topic-boundary marker, not only a single extra suffix character.
//
// Pitfall: this is the same walk_fs machinery matches_local/matches_relevant
// use; the fix lives in walk_fs so all three benefit.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-511)
fn it_73_scope_under_excludes_sibling_with_embedded_double_hyphen()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // sibling's own literal name embeds a double hyphen identical in shape to
  // a real topic-boundary marker — a SIBLING of anchor, never nested under it.
  let parent = root.path().join( "parent73" );
  let anchor = parent.join( "sibfoo73" );
  let sibling = parent.join( "sibfoo73--extra" );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it73-anchor", 2 );
  common::write_path_project_session( &storage_root, &sibling, "session-it73-sibling", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it73-anchor" ),
    "must contain session-it73-anchor (anchor is the scope::under target); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it73-sibling" ),
    "must NOT contain session-it73-sibling (parent73/sibfoo73--extra is a sibling, not a descendant of parent73/sibfoo73); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Consecutive Leading Special Characters Bypass (BUG-511)
//
// Root Cause: walk_fs's options C/D each substituted only ONE candidate
// character per empty split-piece / `--` boundary. A nested project whose
// leading path component starts with TWO OR MORE consecutive special
// characters (e.g. a real directory literally named `--nested`) needs two
// substitutions resolved together at the same boundary — something no
// combination of single-substitution options could ever produce — so the
// walk always fell through to the conservative-include fallback.
//
// Why Not Caught: every existing scope::local bypass regression (IT-69/70/71)
// used exactly ONE special character at the ambiguous boundary; none tried
// two or more consecutive special characters in the same component.
//
// Fix Applied: walk_fs now forward-encodes each real directory entry's own
// name via encode_component_piece and matches the resulting byte sequence
// (of any length) against what remains to decode, rather than substituting
// one guessed character at a time — resolving any run length by construction.
//
// Prevention: scope::local bypass regressions must include a case with two
// or more consecutive special characters at the same component boundary, to
// guard against ever reintroducing a single-substitution-per-boundary design.
//
// Pitfall: matches_under/matches_relevant share the same walk_fs machinery
// and the same hole; the fix lives in walk_fs so all three benefit.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-511)
fn it_74_scope_local_excludes_nested_project_with_consecutive_leading_specials()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // victim's entire leading path component is two literal hyphens followed
  // by ordinary characters — two consecutive special characters at once.
  let anchor = root.path().join( "anchor74" );
  let victim = anchor.join( "--nested" );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &victim ).expect( "create victim dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it74-anchor", 2 );
  common::write_path_project_session( &storage_root, &victim, "session-it74-victim", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it74-anchor" ),
    "must contain session-it74-anchor (anchor is the scope::local target); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it74-victim" ),
    "must NOT contain session-it74-victim (anchor74/--nested is a distinct nested project, not the anchor itself); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Synthetic Topic-Suffix Sibling Leak (BUG-512)
//
// Root Cause: matches_under's decode_path_via_fs(dir_name).map_or(true, ...)
// fallback fired on EVERY unresolvable decode, including one where walk_fs had
// already fully verified a REAL sibling base directory along the way and only
// failed to consume a trailing, non-real `--topic` suffix (pure metadata, a
// normal documented case per docs/invariant/001_path_encoding.md). The old
// Option<PathBuf> return type could not tell "found a real but different
// path" apart from "nothing real at all" — both collapsed to None, both
// triggered blind inclusion.
//
// Why Not Caught: every existing scope::under sibling-exclusion regression
// (IT-25, IT-67, IT-73) used a PLAIN sibling storage key with no topic
// suffix — none combined a real sibling with an unresolvable `--topic` tag,
// exactly the untested combination scope.rs's own pre-fix Fix(BUG-003)
// comment on matches_under named explicitly.
//
// Fix Applied: decode_path_via_fs now returns FsDecodeOutcome (Full/Partial/
// NotFound) instead of Option<PathBuf>. matches_under uses a Partial result's
// verified real path for the same starts_with(base_path) check a Full match
// uses, plus an ancestor-of(base_path) disjunct that also protects a
// deleted-project-with-real-shallow-ancestor case (see
// cli_cmd_session_show_test.rs's T02 and scope.rs's own Fix(BUG-512) doc comment for
// why the disjunct is needed); only NotFound still conservatively includes.
//
// Prevention: any scope::under/scope::relevant sibling-exclusion regression
// going forward should include a topic-suffixed variant, not only a plain one.
//
// Pitfall: matches_relevant shares the identical root cause and fix shape,
// mirrored in the ancestor direction — see IT-76.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-512)
fn it_75_scope_under_excludes_sibling_with_synthetic_topic_suffix()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anchor  = root.path().join( "anchor75" );
  let child   = anchor.join( "sub" );
  let sibling = root.path().join( "anchor75_extra" ); // real dir; NOT under anchor

  std::fs::create_dir_all( &child ).expect( "create anchor/sub dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );
  // Deliberately do NOT create any "synthtopic75" directory anywhere on disk —
  // the topic tag below is pure metadata (documented normal case).

  common::write_path_project_session( &storage_root, &anchor,  "session-it75-anchor",  2 );
  common::write_path_project_session( &storage_root, &child,   "session-it75-child",   2 );
  // Control: plain sibling, no topic suffix — already covered by IT-25/IT-73,
  // repeated here so a future regression in EITHER shape fails THIS test too.
  common::write_path_project_session( &storage_root, &sibling, "session-it75-sibling-plain", 2 );
  // Attack: same sibling, WITH a synthetic (non-real-dir) topic suffix.
  let sibling_encoded = claude_storage_core::encode_path( &sibling ).expect( "encode sibling path" );
  let sibling_topic_id = format!( "{sibling_encoded}--synthtopic75" );
  common::write_test_session( &storage_root, &sibling_topic_id, "session-it75-sibling-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it75-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!( s.contains( "session-it75-child" ),  "must include child under anchor; got:\n{s}" );
  assert!(
    !s.contains( "session-it75-sibling-plain" ),
    "CONTROL: plain sibling (no topic) must be excluded; got:\n{s}"
  );
  assert!(
    !s.contains( "session-it75-sibling-topic" ),
    "must NOT contain session-it75-sibling-topic (anchor75_extra is a sibling of anchor75, \
     never nested under it, regardless of any topic suffix on its storage key); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Synthetic Topic-Suffix Sibling Leak (BUG-512, mirror)
//
// Root Cause/Why Not Caught/Fix Applied: identical to IT-75, mirrored in the
// ancestor direction (matches_relevant's base_path.starts_with(p) check
// instead of matches_under's p.starts_with(base_path)).
//
// Prevention: see IT-75.
//
// Also guards BUG-516: this exact name shape (sibling "it76siba" is a
// literal PREFIX of target "it76siba_extra", and target — the LONGER name —
// is itself the `path::` anchor) caught a regression in Fix(BUG-516)'s own
// first draft: an extension-sibling heuristic added for a different defect
// (see IT-80) let target win a tie-break against sibling purely because
// target's piece textually extends sibling's, even though target was never
// a valid decode of sibling_topic_id's own encoded storage key at all. See
// scope.rs's own Fix(BUG-516) doc comment, Pitfall 2.
//
// Pitfall: sibling/target names chosen so the encoded-prefix collision from
// the `_` vs `/` lossy-encoding ambiguity is present (sibling "it76siba" is a
// literal string-prefix of target "it76siba_extra") — this is what makes the
// naive is_relevant_encoded string check alone insufficient and requires the
// filesystem-verified decode this test exercises.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-512)
fn it_76_scope_relevant_excludes_sibling_with_synthetic_topic_suffix()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // sibling ("it76siba") is NOT an ancestor of target ("it76siba_extra") despite
  // the encoded-prefix collision from the `_` vs `/` lossy-encoding ambiguity.
  let sibling = root.path().join( "it76siba" );
  let target  = root.path().join( "it76siba_extra" );

  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );
  std::fs::create_dir_all( &target ).expect( "create target dir" );

  common::write_path_project_session( &storage_root, &target, "session-it76-target", 2 );
  // Control: plain sibling, no topic suffix.
  common::write_path_project_session( &storage_root, &sibling, "session-it76-sibling-plain", 2 );
  // Attack: same sibling, WITH a synthetic (non-real-dir) topic suffix.
  let sibling_encoded = claude_storage_core::encode_path( &sibling ).expect( "encode sibling path" );
  let sibling_topic_id = format!( "{sibling_encoded}--synthtopic76" );
  common::write_test_session( &storage_root, &sibling_topic_id, "session-it76-sibling-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", target.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it76-target" ), "must include target project itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it76-sibling-plain" ),
    "CONTROL: plain sibling (no topic) must be excluded; got:\n{s}"
  );
  assert!(
    !s.contains( "session-it76-sibling-topic" ),
    "must NOT contain session-it76-sibling-topic (it76siba is NOT an ancestor of \
     it76siba_extra, regardless of any topic suffix on its storage key); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// .storage.count target::projects scope::under — Synthetic Topic-Suffix Sibling Leak
// (BUG-512, cross-command spot-check)
//
// Root Cause/Why Not Caught/Fix Applied: identical to IT-75 — `.storage.count`'s
// `target::projects scope::under` shares the exact same
// `resolve_scoped_projects`/`project_matches`/`matches_under` resolver
// `.project.list` uses, so this confirms the fix is not `.project.list`-specific.
//
// Prevention: see IT-75.
//
// Pitfall: `.storage.count`'s own `path::` is a storage-root override, not a scope
// anchor (docs/cli/param/09_path.md) — anchor scope via cwd instead, and pass
// the storage root straight to CLAUDE_STORAGE_ROOT (no nested `.claude/`).
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-512)
fn it_77_count_target_projects_scope_under_excludes_sibling_with_synthetic_topic_suffix()
{
  let root = TempDir::new().unwrap();

  let anchor  = root.path().join( "anchor77" );
  let sibling = root.path().join( "anchor77_extra" );
  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );

  common::write_path_project_session( root.path(), &anchor,  "session-it77-anchor",  2 );
  common::write_path_project_session( root.path(), &sibling, "session-it77-sibling-plain", 2 );
  let sibling_encoded = claude_storage_core::encode_path( &sibling ).expect( "encode sibling path" );
  let sibling_topic_id = format!( "{sibling_encoded}--synthtopic77" );
  common::write_test_session( root.path(), &sibling_topic_id, "session-it77-sibling-topic", 2 );

  let under_out = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( &anchor )
    .arg( ".storage.count" )
    .arg( "target::projects" )
    .arg( "scope::under" )
    .output()
    .unwrap();

  common::assert_exit( &under_out, 0 );
  let out_str = common::stdout( &under_out );
  let n : usize = out_str.trim().parse().unwrap_or_else( |_| panic!(
    "count output must be a bare integer; got: '{out_str}'"
  ));
  // Expect exactly 1 (the anchor project itself). A count > 1 means at least
  // one sibling project (plain or topic-tagged) leaked into scope::under.
  assert_eq!(
    n, 1,
    ".storage.count target::projects scope::under must count only the anchor project \
     itself (1); a count > 1 means a sibling project leaked in (got {n})"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — 200-Character Truncation Boundary Leak (BUG-513)
//
// Root Cause: walk_fs's per-component matching only ever knew
// encode_component_piece — the PER-COMPONENT half of encode_path's rule. It
// had no knowledge of encode_path's separate, outer 200-character truncation
// + djb2-hash-suffix step (claude_storage_core/src/path.rs:234-246), applied
// ONCE to the fully concatenated string. Any real project whose encoded path
// crossed that boundary could never be matched by incremental per-component
// consumption, so decode_path_via_fs unconditionally returned unresolvable
// for it, and the old map_or(true, ...) fallback admitted it into
// scope::local's results even though it was a distinct, deeply nested
// project, not the anchor itself.
//
// Why Not Caught: every existing scope::local bypass regression (IT-69/70/
// 71/72/74) used a SHORT nested path, well under 200 characters once
// encoded — none exercised encode_path's separate truncation step at all,
// which lives entirely outside walk_fs's per-component knowledge.
//
// Fix Applied: walk_fs now also tries the REAL encode_path (truncation
// included) directly against real candidate paths once incremental
// per-component matching gets stuck (new search_encoded_subtree helper) —
// this recognizes a truncated-hash match by asking the actual production
// encoder, never by reimplementing its truncation rule locally.
//
// Prevention: any future scope::local/scope::under/scope::relevant
// regression suite touching walk_fs should include at least one fixture
// whose encoded path deliberately exceeds 200 characters.
//
// Pitfall: the victim's leading component starts with `!` specifically to
// retain the `{eb}--` prefix shape matches_local's own fast-reject requires
// before it will even attempt decode_path_via_fs — a plain long alphanumeric
// name would fail that fast-reject for an unrelated reason and not exercise
// this defect at all.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-513)
fn it_78_scope_local_excludes_project_past_200_char_truncation_boundary()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anchor = root.path().join( "anchor78" );

  // Victim: a REAL nested directory. Leading '!' forces the "--"
  // topic-boundary marker (matches_local's own precondition to even attempt
  // decode_path_via_fs); the long alphanumeric tail pushes the FULL
  // concatenated encoded string well past encode_path's 200-char threshold.
  let long_name = format!( "!{}", "x".repeat( 220 ) );
  let victim = anchor.join( &long_name );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &victim ).expect( "create victim dir" );

  // Sanity: confirm this construction genuinely triggers encode_path's
  // truncation/hash fallback (test-setup self-check, not the defect itself).
  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let encoded_victim = claude_storage_core::encode_path( &victim ).expect( "encode victim path" );
  assert!(
    encoded_victim.len() > 200,
    "test setup sanity: encoded_victim must exceed 200 chars (pre-truncation-boundary construction failed): len={}, value={encoded_victim}",
    encoded_victim.len()
  );
  assert!(
    encoded_victim.starts_with( &format!( "{encoded_anchor}--" ) ),
    "test setup sanity: encoded_victim must retain the '{{eb}}--' prefix shape after truncation \
     (required for matches_local to even attempt decode_path_via_fs): encoded_anchor={encoded_anchor}, encoded_victim={encoded_victim}"
  );

  common::write_path_project_session( &storage_root, &anchor, "session-it78-anchor", 2 );
  common::write_path_project_session( &storage_root, &victim, "session-it78-victim", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it78-anchor" ),
    "must contain session-it78-anchor (anchor is the scope::local target); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it78-victim" ),
    "must NOT contain session-it78-victim (victim's real path is a distinct, deeply-nested project \
     past encode_path's 200-char truncation boundary, not the anchor itself; scope::local is \
     documented as 'Exact match of CWD only' — docs/cli/type/07_scope_value.md:48); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Multi-Byte-Unicode Sibling Wins best_partial's Tie-Break
// Over the Real Anchor (BUG-514)
//
// Root Cause: walk_fs's ambiguity-resolution heuristic chose between multiple
// Partial filesystem-decode candidates of otherwise EQUAL specificity (same
// number of remaining characters consumed) by comparing the resulting
// PathBuf's raw UTF-8 BYTE length. encode_component_piece normalizes every
// non-ASCII-alphanumeric Rust char to a SINGLE `-` byte regardless of how
// many UTF-8 bytes that char occupies on disk, so a directory name built
// from multi-byte Unicode characters (e.g. emoji, 4 bytes each) contributes
// far more bytes to a resulting PathBuf's length than an ASCII-special-
// character name of the same *character* count, even though both encode to
// an IDENTICAL piece.
//
// Why Not Caught: no existing regression exercised two real siblings that
// collide under encode_component_piece (identical resulting piece) using
// components of different UTF-8 byte width — every prior sibling-collision
// test used same-byte-width names on both sides.
//
// Fix Applied: walk_fs's tie-break now compares the consumed LENGTH OF THE
// ENCODED STRING (piece.len() + inner_consumed) rather than the decoded
// PathBuf's own byte length — see scope.rs's Fix(BUG-514) doc comment.
//
// Prevention: any future best_partial/walk_fs tie-break regression suite
// should include a multi-byte-vs-single-byte sibling collision, not only
// same-width siblings.
//
// Pitfall: do not "fix" this by comparing PathBuf::components().count()
// instead of consumed encoded length — see scope.rs's own Fix(BUG-514) doc
// comment for why that metric is equally wrong.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-514)
fn it_79_scope_under_multibyte_sibling_wins_best_partial_over_real_anchor()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anchor_r8 = root.path().join( "anchor79" );
  let underscore_dir = anchor_r8.join( "_".repeat( 10 ) );
  let emoji_dir = anchor_r8.join( "🎉".repeat( 10 ) );

  std::fs::create_dir_all( &underscore_dir ).expect( "create underscore_dir" );
  std::fs::create_dir_all( &emoji_dir ).expect( "create emoji_dir" );

  let base_path = underscore_dir.clone();
  let eb = claude_storage_core::encode_path( &base_path ).expect( "encode base_path" );

  // Sanity: confirm the encoding collision this test depends on actually
  // holds (test-setup self-check, not the defect itself).
  let eb_emoji = claude_storage_core::encode_path( &emoji_dir ).expect( "encode emoji_dir" );
  assert_eq!(
    eb, eb_emoji,
    "test setup sanity: underscore_dir and emoji_dir must encode identically \
     (both are 10 non-alphanumeric chars) — got eb={eb}, eb_emoji={eb_emoji}"
  );

  let dir_name = format!( "{eb}-decoyzzz" );

  common::write_path_project_session( &storage_root, &base_path, "session-it79-anchor", 2 );
  common::write_test_session( &storage_root, &dir_name, "session-it79-ambiguous", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", base_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it79-anchor" ),
    "must contain session-it79-anchor (anchor itself is always scope::under-relevant); got:\n{s}"
  );
  assert!(
    s.contains( "session-it79-ambiguous" ),
    "must conservatively INCLUDE session-it79-ambiguous: dir_name's shared prefix is \
     equally consistent with a deleted child of underscore_dir (the real path::\
     anchor) as with a deleted child of the unrelated emoji_dir sibling — \
     best_partial's byte-length tie-break must not silently resolve this \
     irreducible ambiguity in favor of exclusion; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Extension-Named Sibling Past 200-Char Truncation Boundary,
// No Topic Suffix (BUG-516, control)
//
// Root Cause: a real sibling whose OWN name textually EXTENDS the winning
// match's name (e.g. `anc80ctl` matches, `anc80ctl-extra-<220 z's>` is a
// real, separate, non-nested sibling) never becomes a forward-matching
// candidate in walk_fs's own per-component loop at all once its own piece is
// LONGER than what fits in `remaining` past encode_path's 200-char
// truncation — so there is no tie for Fix(BUG-514)'s consumed-length
// tie-break to break; only the shorter match ever appears as a candidate.
// And the resulting Partial(shorter_match) is USELESS as a
// search_encoded_subtree anchor in decode_path_via_fs, because the sibling
// is not inside the shorter match's own subtree.
//
// Why Not Caught: IT-78 (BUG-513) exercises the 200-char truncation boundary
// only in the DESCENDANT direction (victim nested under anchor); this
// construction is a SIBLING (not nested under anchor at all) whose name
// happens to extend the anchor's own name — the OLD per-level-redundant-
// search code (pre-BUG-515) had been incidentally finding this case from a
// shallower level, silently masking it until BUG-515's relocation to a
// single deepest-anchor call.
//
// Fix Applied: walk_fs now also detects real siblings whose piece textually
// extends the winning match's piece AND is itself longer than `remaining` —
// see scope.rs's own Fix(BUG-516) doc comment.
//
// Prevention: any future 200-char-truncation regression suite should include
// a SIBLING-direction case (this test, IT-80..83), not only IT-78's
// descendant-direction case.
//
// Pitfall: see IT-81/82/83 for the same construction WITH a synthetic topic
// suffix layered on top (BUG-512-style attack combined with BUG-516's own
// defect class).
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-516)
fn it_80_scope_under_excludes_extension_named_sibling_past_200_char_truncation_boundary()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "parent80" );
  let anchor = parent.join( "anc80ctl" );
  let long_tail = "z".repeat( 220 );
  let sibling_name = format!( "anc80ctl-extra-{long_tail}" );
  let sibling = parent.join( &sibling_name );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it80-anchor", 2 );
  common::write_path_project_session( &storage_root, &sibling, "session-it80-sibling-plain", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it80-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it80-sibling-plain" ),
    "must NOT contain session-it80-sibling-plain (anc80ctl-extra-<tail> is a real, \
     distinct, non-nested sibling of anc80ctl, not the anchor itself, regardless of \
     its name textually extending the anchor's); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Extension-Named Sibling Past Truncation Boundary, WITH
// Synthetic Topic Suffix (BUG-516)
//
// Root Cause/Why Not Caught/Fix Applied: see IT-80. This variant layers a
// synthetic (non-real-dir) topic suffix on top of the sibling's own
// truncated+hashed encoding — a BUG-512-style attack combined with BUG-516's
// own defect class, confirming the fix holds under the more adversarial
// combined construction (this is the exact shape the MAAV Round 8 Dimension
// Adversary originally used to find BUG-515/516).
//
// Prevention: see IT-80.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-516)
fn it_81_scope_under_excludes_extension_named_sibling_with_synthetic_topic_suffix()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "parent81" );
  let anchor = parent.join( "anc81" );
  let long_tail = "z".repeat( 220 );
  let sibling_name = format!( "anc81-extra-{long_tail}" );
  let sibling = parent.join( &sibling_name );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );

  let encoded_sibling = claude_storage_core::encode_path( &sibling ).expect( "encode sibling path" );
  assert!(
    encoded_sibling.len() > 200,
    "test setup sanity: sibling's own encoding must cross the 200-char truncation \
     boundary for this construction to exercise the defect; len={}, value={encoded_sibling}",
    encoded_sibling.len()
  );
  let dir_name = format!( "{encoded_sibling}--topic81" );

  common::write_path_project_session( &storage_root, &anchor, "session-it81-anchor", 2 );
  common::write_test_session( &storage_root, &dir_name, "session-it81-sibling-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it81-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it81-sibling-topic" ),
    "must NOT contain session-it81-sibling-topic (extension-named sibling must be \
     excluded regardless of its topic suffix + 200-char truncation); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Extension-Named Sibling Past Truncation Boundary, WITH
// Synthetic Topic Suffix (BUG-516)
//
// Root Cause/Why Not Caught/Fix Applied: see IT-80. Same construction as
// IT-81, mirrored onto scope::local (matches_local's own decode call site).
//
// Prevention: see IT-80.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-516)
fn it_82_scope_local_excludes_extension_named_sibling_with_synthetic_topic_suffix()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "parent82" );
  let anchor = parent.join( "anc82" );
  let long_tail = "z".repeat( 220 );
  let sibling_name = format!( "anc82-extra-{long_tail}" );
  let sibling = parent.join( &sibling_name );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );

  let encoded_sibling = claude_storage_core::encode_path( &sibling ).expect( "encode sibling path" );
  assert!(
    encoded_sibling.len() > 200,
    "test setup sanity: sibling's own encoding must cross the 200-char truncation \
     boundary for this construction to exercise the defect; len={}, value={encoded_sibling}",
    encoded_sibling.len()
  );
  let dir_name = format!( "{encoded_sibling}--topic82" );

  common::write_path_project_session( &storage_root, &anchor, "session-it82-anchor", 2 );
  common::write_test_session( &storage_root, &dir_name, "session-it82-sibling-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it82-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it82-sibling-topic" ),
    "must NOT contain session-it82-sibling-topic (extension-named sibling must be \
     excluded regardless of its topic suffix + 200-char truncation); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::around — Extension-Named Sibling Past Truncation Boundary, WITH
// Synthetic Topic Suffix (BUG-516)
//
// Root Cause/Why Not Caught/Fix Applied: see IT-80. Same construction as
// IT-81, mirrored onto scope::around (the matches_under OR matches_relevant
// union path).
//
// Prevention: see IT-80.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-516)
fn it_83_scope_around_excludes_extension_named_sibling_with_synthetic_topic_suffix()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "parent83" );
  let anchor = parent.join( "anc83" );
  let long_tail = "z".repeat( 220 );
  let sibling_name = format!( "anc83-extra-{long_tail}" );
  let sibling = parent.join( &sibling_name );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );

  let encoded_sibling = claude_storage_core::encode_path( &sibling ).expect( "encode sibling path" );
  assert!(
    encoded_sibling.len() > 200,
    "test setup sanity: sibling's own encoding must cross the 200-char truncation \
     boundary for this construction to exercise the defect; len={}, value={encoded_sibling}",
    encoded_sibling.len()
  );
  let dir_name = format!( "{encoded_sibling}--topic83" );

  common::write_path_project_session( &storage_root, &anchor, "session-it83-anchor", 2 );
  common::write_test_session( &storage_root, &dir_name, "session-it83-sibling-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::around" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it83-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it83-sibling-topic" ),
    "must NOT contain session-it83-sibling-topic (extension-named sibling must be \
     excluded regardless of its topic suffix + 200-char truncation); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Independently-Truncated Ancestor False Exclusion (BUG-517)
//
// Root Cause: encode_path's 200-char truncation (path.rs Fix(BUG-366)) hashes
// the ORIGINAL, untruncated path string — by design, so two different paths
// sharing the same first-200-char body still disambiguate via different hash
// suffixes. is_relevant_encoded's fast-reject (a pure string check) assumes a
// literal string-prefix relationship between a shorter ancestor's encoded key
// and a longer descendant's — sound for single-sided truncation (appending
// path components only ever lengthens an encoding, so a real ancestor whose
// own encoding already exceeds 200 chars forces every real descendant's
// encoding to exceed 200 chars too), but broken once BOTH sides independently
// exceed 200 chars: each gets a DIFFERENT hash suffix derived from its OWN
// distinct full path string, breaking the prefix relationship even though the
// real filesystem ancestor/descendant relationship is genuine. The
// fast-reject returns false before decode_path_via_fs's real filesystem
// verification is ever attempted — a false exclusion.
//
// Why Not Caught: every existing 200-char-truncation fixture (IT-78,
// IT-79..83) keeps the anchor/shorter side comfortably UNDER 200 chars and
// only ever lets ONE side (the victim/sibling) cross the truncation boundary.
// No existing test makes BOTH sides independently cross it.
//
// Fix Applied: once both dir_name and encoded_base independently exceed 200
// chars, the string check can no longer prove a negative — conservatively
// return true and let decode_path_via_fs's real filesystem verification
// decide (scope.rs Fix(BUG-517)).
//
// Prevention: any future 200-char-truncation regression suite should include
// a case where BOTH the ancestor and descendant independently cross the
// boundary, not only one side.
//
// Pitfall: do not narrow the fix to "only when the shared 200-char body
// matches" — that is a necessary CONSEQUENCE of a genuine relationship under
// this construction, not an independent condition to re-check.
//
// Update (BUG-519): the Pitfall claim directly above was wrong on the
// sufficiency half — necessary for a genuine relationship, but not
// sufficient to rule out an unrelated pair coincidentally sharing a shallow
// real ancestor. See IT-89 for the counter-example and scope.rs's
// `double_truncated_and_related` for the corrected, narrower condition this
// test's own assertions (the shared-200-char-body checks below) already
// happen to satisfy.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-517)
fn it_84_scope_relevant_includes_independently_truncated_ancestor()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let ancestor = root.path()
    .join( "a".repeat( 60 ) )
    .join( "b".repeat( 60 ) )
    .join( "c".repeat( 60 ) )
    .join( "d".repeat( 60 ) );
  let descendant = ancestor.join( "e".repeat( 60 ) );
  std::fs::create_dir_all( &descendant ).expect( "create ancestor/descendant dirs" );

  let encoded_ancestor = claude_storage_core::encode_path( &ancestor ).expect( "encode ancestor" );
  let encoded_descendant = claude_storage_core::encode_path( &descendant ).expect( "encode descendant" );

  // Sanity: confirm both sides independently cross the 200-char truncation
  // boundary with a shared first-200-char body but different hash suffixes
  // (test-setup self-check, not the defect itself).
  assert!(
    encoded_ancestor.len() > 200 && encoded_descendant.len() > 200,
    "test setup sanity: both sides must independently exceed 200 chars; \
     ancestor len={}, descendant len={}", encoded_ancestor.len(), encoded_descendant.len()
  );
  assert_eq!(
    &encoded_ancestor[ ..200 ], &encoded_descendant[ ..200 ],
    "test setup sanity: shared first-200-char body required; \
     ancestor={encoded_ancestor}, descendant={encoded_descendant}"
  );
  assert_ne!(
    &encoded_ancestor[ 200.. ], &encoded_descendant[ 200.. ],
    "test setup sanity: hash suffixes must differ; \
     ancestor={encoded_ancestor}, descendant={encoded_descendant}"
  );

  common::write_path_project_session( &storage_root, &ancestor, "session-it84-ancestor", 2 );
  common::write_path_project_session( &storage_root, &descendant, "session-it84-descendant", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", descendant.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it84-descendant" ), "must include descendant itself; got:\n{s}" );
  assert!(
    s.contains( "session-it84-ancestor" ),
    "must include ancestor (a genuine real ancestor of descendant on disk) even though \
     both sides' INDEPENDENT 200-char truncations produce different hash suffixes after \
     an identical shared 200-char body; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Independently-Truncated Descendant False Exclusion (BUG-517)
//
// Root Cause/Why Not Caught/Fix Applied: see IT-84. Mirror in the descendant
// direction: matches_under's own `dir_name.starts_with(eb + "-")` fast-reject
// shares the identical failure mode.
//
// Prevention: see IT-84.
//
// Update (BUG-519): see IT-84's own Update note — the same correction
// applies here. See IT-87/IT-88 for the descendant-direction counter-example
// and control.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-517)
fn it_85_scope_under_includes_independently_truncated_descendant()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let ancestor = root.path()
    .join( "f".repeat( 60 ) )
    .join( "g".repeat( 60 ) )
    .join( "h".repeat( 60 ) )
    .join( "i".repeat( 60 ) );
  let descendant = ancestor.join( "j".repeat( 60 ) );
  std::fs::create_dir_all( &descendant ).expect( "create ancestor/descendant dirs" );

  let encoded_ancestor = claude_storage_core::encode_path( &ancestor ).expect( "encode ancestor" );
  let encoded_descendant = claude_storage_core::encode_path( &descendant ).expect( "encode descendant" );
  assert!(
    encoded_ancestor.len() > 200 && encoded_descendant.len() > 200,
    "test setup sanity: both sides must independently exceed 200 chars; \
     ancestor len={}, descendant len={}", encoded_ancestor.len(), encoded_descendant.len()
  );
  assert_eq!(
    &encoded_ancestor[ ..200 ], &encoded_descendant[ ..200 ],
    "test setup sanity: shared first-200-char body required; \
     ancestor={encoded_ancestor}, descendant={encoded_descendant}"
  );
  assert_ne!(
    &encoded_ancestor[ 200.. ], &encoded_descendant[ 200.. ],
    "test setup sanity: hash suffixes must differ; \
     ancestor={encoded_ancestor}, descendant={encoded_descendant}"
  );

  common::write_path_project_session( &storage_root, &ancestor, "session-it85-ancestor", 2 );
  common::write_path_project_session( &storage_root, &descendant, "session-it85-descendant", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", ancestor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it85-ancestor" ), "must include ancestor itself; got:\n{s}" );
  assert!(
    s.contains( "session-it85-descendant" ),
    "must include descendant (genuinely nested under ancestor on disk) even though both \
     sides' INDEPENDENT 200-char truncations produce different hash suffixes; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Ambiguous Full-Match Resolution: Include When Genuinely
// Ambiguous, Exclude When Definitively Not Related (BUG-518)
//
// Root Cause: walk_fs's Full-match arm returned on the FIRST candidate whose
// recursive call yielded Full, with no tie/ambiguity detection analogous to
// Fix(BUG-514)'s Partial-vs-Partial tie-break — so when 2+ real sibling
// candidates at the same recursion level could each independently resolve
// `remaining` to Full via a genuine encode_component_piece collision spanning
// a component boundary, the verdict silently depended on std::fs::read_dir's
// platform-unspecified enumeration order.
//
// The first fix attempt collapsed a detected tie to Partial(base) — the tied
// candidates' shared parent — mirroring the Partial-vs-Partial tie-break.
// This was itself incomplete: a Full-tie is not the same shape of
// uncertainty as a Partial-vs-Partial tie (each tied candidate is already a
// COMPLETE resolution, not an incomplete prefix), and collapsing to their
// shared parent discards exactly which real paths are in play — a caller's
// own ancestor check against that overly-broad shared parent can be
// satisfied even when NEITHER individual tied candidate actually relates to
// the query, since nearly everything shares SOME ancestor.
//
// Why Not Caught: no existing fixture constructs 2+ real, DIFFERENT
// directories whose encodings collide via encode_component_piece's
// non-alphanumeric-to-hyphen normalization spanning a component boundary
// (e.g. `anchor/foo_bar`, `anchor-foo/bar`, and `anchor.foo/bar` all encode
// identically) — every existing collision fixture (IT-79) used a single
// ambiguous SESSION key, never 2+ REAL directories that individually,
// completely resolve the identical encoded string.
//
// Fix Applied: FsDecodeOutcome::AmbiguousFull(Vec<PathBuf>) preserves the
// full tied-candidate set instead of collapsing to a shared-ancestor
// Partial; matches_under/matches_relevant/matches_local each check their own
// relationship predicate against EVERY tied candidate and include only when
// at least one satisfies it (scope.rs Fix(BUG-518), continued).
//
// Prevention: any future Full-match-ambiguity regression must cover BOTH
// shapes — a genuine ambiguity where at least one tied candidate relates to
// the query (must include) and a tie where NONE of the tied candidates
// relates (must exclude) — collapsing to a coarse shared-ancestor anchor
// satisfies the first shape but silently breaks the second.
//
// Pitfall: this fixture doubles as both shapes in one construction: `anchor`
// (the query base) and its real child `foo_bar` genuinely collide with two
// real SIBLINGS of anchor (`anchor-foo/bar`, `anchor.foo/bar`) at the
// `bar`-child level (the genuine-ambiguity shape), while `anchor-foo` and
// `anchor.foo` ALSO collide with EACH OTHER one level shallower, at their own
// standalone encoding (neither is anchor nor related to it at all — the
// definitively-not-related shape). Do not simplify this fixture to only one
// collision level; the combination is what caught the first fix attempt's
// gap (MAAV Round 9 Fresh Challenger).
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-518)
fn it_86_scope_under_ambiguous_full_match_includes_genuine_excludes_unrelated_tie()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "parent86" );
  std::fs::create_dir_all( &parent ).expect( "create parent dir" );

  // Two real siblings of `anchor`, colliding with EACH OTHER at their own
  // standalone encoding (hyphen vs dot both normalize to the same `-`) —
  // NEITHER is anchor nor related to it: the definitively-not-related shape.
  let decoy1 = parent.join( "anchor-foo" );
  let decoy1_child = decoy1.join( "bar" );
  std::fs::create_dir_all( &decoy1_child ).expect( "create anchor-foo/bar" );
  let decoy2 = parent.join( "anchor.foo" );
  let decoy2_child = decoy2.join( "bar" );
  std::fs::create_dir_all( &decoy2_child ).expect( "create anchor.foo/bar" );

  // The real anchor, with a real child `foo_bar` — colliding with BOTH
  // decoys' own `bar` children at the SAME encoded string: the
  // genuine-ambiguity shape (one of the 3 candidates IS under anchor).
  let anchor = parent.join( "anchor" );
  let true_child = anchor.join( "foo_bar" );
  std::fs::create_dir_all( &true_child ).expect( "create anchor/foo_bar" );

  // Sanity: confirm both collisions this test depends on (test-setup
  // self-check, not the defect itself).
  let enc_decoy1 = claude_storage_core::encode_path( &decoy1 ).expect( "encode decoy1" );
  let enc_decoy2 = claude_storage_core::encode_path( &decoy2 ).expect( "encode decoy2" );
  assert_eq!(
    enc_decoy1, enc_decoy2,
    "test setup sanity: anchor-foo and anchor.foo must encode identically; \
     got enc_decoy1={enc_decoy1}, enc_decoy2={enc_decoy2}"
  );
  let enc_true = claude_storage_core::encode_path( &true_child ).expect( "encode true_child" );
  let enc_decoy1_child = claude_storage_core::encode_path( &decoy1_child ).expect( "encode decoy1_child" );
  let enc_decoy2_child = claude_storage_core::encode_path( &decoy2_child ).expect( "encode decoy2_child" );
  assert_eq!(
    enc_true, enc_decoy1_child,
    "test setup sanity: anchor/foo_bar and anchor-foo/bar must encode identically; \
     got enc_true={enc_true}, enc_decoy1_child={enc_decoy1_child}"
  );
  assert_eq!(
    enc_true, enc_decoy2_child,
    "test setup sanity: anchor/foo_bar and anchor.foo/bar must encode identically; \
     got enc_true={enc_true}, enc_decoy2_child={enc_decoy2_child}"
  );

  common::write_test_session( &storage_root, &enc_decoy1, "session-it86-decoy-standalone", 2 );
  common::write_test_session( &storage_root, &enc_true, "session-it86-ambiguous-child", 2 );
  common::write_path_project_session( &storage_root, &anchor, "session-it86-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it86-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    s.contains( "session-it86-ambiguous-child" ),
    "must conservatively INCLUDE session-it86-ambiguous-child: its key genuinely, \
     completely resolves to 3 real candidates (anchor/foo_bar, anchor-foo/bar, \
     anchor.foo/bar) and one of them IS under anchor; got:\n{s}"
  );
  assert!(
    !s.contains( "session-it86-decoy-standalone" ),
    "must EXCLUDE session-it86-decoy-standalone: its key resolves ambiguously to \
     anchor-foo OR anchor.foo, both real siblings of anchor, NEITHER related to it — \
     collapsing this tie to their shared parent (parent86, itself an ancestor of anchor) \
     would wrongly include it; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Double-Truncated Unrelated Sibling False Inclusion (BUG-519)
//
// Root Cause: BUG-517's own fix (IT-84/IT-85) made `double_truncated` an
// UNCONDITIONAL bypass whenever both `dir_name` and `eb` independently
// exceed 200 chars, with no check that the two paths are actually related.
// Two paths that merely share a shallow REAL filesystem ancestor (e.g. both
// several long-named levels under the same tmp root) can each independently
// cross the 200-char boundary without being nested in each other at all.
// Once the bypass fires, `matches_under`'s `Partial`-arm conservative-include
// disjunct (`base_path.starts_with(&p)`, BUG-512) falsely fires too: when the
// "unrelated" candidate's own deeper subtree was never materialized on disk,
// `walk_fs` can only get as far as the shared shallow ancestor, and the
// query's own base_path is trivially nested under that shared ancestor
// regardless of any real relationship to the candidate.
//
// Why Not Caught: IT-84/IT-85 (BUG-517's own regression tests) only ever
// construct a GENUINE ancestor/descendant pair, both independently
// truncated. No existing fixture constructs two independently-truncated
// paths that are NOT related — only SIBLINGS sharing a shallow real
// ancestor — which is exactly the shape the unconditional bypass cannot
// distinguish from a genuine relationship. This gap was found by adversarial
// MAAV re-verification (Round 10) of BUG-517's own fix, not by ordinary
// development testing.
//
// Fix Applied: `double_truncated_and_related` (scope.rs) adds the missing
// precondition — the two encodings' literal first-200-char bodies must
// match, not just both exceed 200 chars. A genuine ancestor/descendant pair
// is GUARANTEED to share this literal body (encode_path concatenates
// components strictly additively before truncating), while unrelated
// siblings diverge well before char 200 and correctly fall through to the
// ordinary fast-reject (scope.rs Fix(BUG-519)).
//
// Prevention: any future double-truncation fixture set must cover BOTH
// shapes — a genuine ancestor/descendant pair (IT-84/IT-85) AND unrelated
// siblings sharing only a shallow real ancestor (this test) — a fix that
// only satisfies one shape can silently break the other.
//
// Pitfall: this fix does not prove soundness against every truncation
// shape — see `double_truncated_and_related`'s own doc comment (scope.rs)
// for the deeper residual case (a shared real ancestor whose OWN
// pre-truncation encoding already exceeds 200 chars) this test does not
// cover.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-519)
fn it_87_scope_under_excludes_unrelated_double_truncated_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // Real, shallow shared ancestor -- exists on disk, own encoding well under
  // 200 chars (untruncated).
  let shared_ancestor = root.path()
    .join( "m".repeat( 60 ) )
    .join( "n".repeat( 60 ) );
  std::fs::create_dir_all( &shared_ancestor ).expect( "create shared ancestor" );

  // "alice" -- a candidate project whose OWN encoding independently exceeds
  // 200 chars, but whose deeper subtree (past shared_ancestor) is NEVER
  // created on disk -- simulating a deleted/never-materialized project.
  let alice_path = shared_ancestor
    .join( "p".repeat( 60 ) )
    .join( "q".repeat( 60 ) )
    .join( "r".repeat( 60 ) );
  // Deliberately NOT created -- only shared_ancestor exists for real.

  // "bob" -- the query anchor, a totally unrelated sibling of alice under
  // the SAME shared_ancestor, whose OWN encoding also independently exceeds
  // 200 chars. Created for real (genuine project).
  let bob_path = shared_ancestor
    .join( "s".repeat( 60 ) )
    .join( "t".repeat( 60 ) )
    .join( "u".repeat( 60 ) );
  std::fs::create_dir_all( &bob_path ).expect( "create bob path" );

  let encoded_alice = claude_storage_core::encode_path( &alice_path ).expect( "encode alice" );
  let encoded_bob = claude_storage_core::encode_path( &bob_path ).expect( "encode bob" );

  // Sanity: confirm both sides independently cross the 200-char truncation
  // boundary (test-setup self-check, not the defect itself).
  assert!(
    encoded_alice.len() > 200 && encoded_bob.len() > 200,
    "test setup sanity: both sides must independently exceed 200 chars; \
     alice len={}, bob len={}", encoded_alice.len(), encoded_bob.len()
  );
  // Sanity: confirm alice is genuinely NOT an ancestor or descendant of bob
  // -- they are only siblings sharing shared_ancestor.
  assert!(
    !bob_path.starts_with( &alice_path ) && !alice_path.starts_with( &bob_path ),
    "test setup sanity: alice and bob must be genuine siblings, neither an \
     ancestor nor descendant of the other"
  );
  // Sanity: confirm the two encodings' first-200-char bodies genuinely do
  // NOT match -- this is exactly what double_truncated_and_related checks,
  // and what distinguishes this unrelated-sibling case from IT-84/IT-85's
  // genuine ancestor/descendant pair.
  assert_ne!(
    &encoded_alice[ ..200 ], &encoded_bob[ ..200 ],
    "test setup sanity: alice and bob must NOT share a first-200-char body \
     -- confirms they diverge well before the truncation boundary, unlike a \
     genuine ancestor/descendant pair; alice={encoded_alice}, bob={encoded_bob}"
  );

  common::write_path_project_session( &storage_root, &alice_path, "session-it87-alice-UNRELATED", 2 );
  common::write_path_project_session( &storage_root, &bob_path, "session-it87-bob-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", bob_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it87-bob-anchor" ), "must include bob (the anchor) itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it87-alice-UNRELATED" ),
    "session-it87-alice-UNRELATED must be EXCLUDED -- alice is a genuine SIBLING of bob \
     (both independently >200-char-truncated, sharing only the shallow real ancestor \
     {shared_ancestor:?}), never nested under bob at all; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Single-Sided Truncation Control (BUG-519)
//
// Root Cause/Why Not Caught/Fix Applied/Prevention: see IT-87.
//
// Pitfall: this control isolates WHICH guard is responsible for the false
// inclusion IT-87 demonstrates. It is the IDENTICAL sibling construction,
// single-sided (only one side exceeds 200 chars) -- confirming the ordinary
// string fast-reject alone (`double_truncated_and_related` never fires when
// one side is short) still correctly excludes the unrelated sibling. If this
// control ever starts failing, the defect is NOT in
// `double_truncated_and_related` -- it is in the ordinary fast-reject or the
// `Partial`-arm disjunct itself.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_88_scope_under_single_sided_truncation_control()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let shared_ancestor = root.path()
    .join( "m".repeat( 60 ) )
    .join( "n".repeat( 60 ) );
  std::fs::create_dir_all( &shared_ancestor ).expect( "create shared ancestor" );

  // "alice" -- same shape as IT-87: own encoding independently exceeds 200
  // chars, deeper subtree never created.
  let alice_path = shared_ancestor
    .join( "p".repeat( 60 ) )
    .join( "q".repeat( 60 ) )
    .join( "r".repeat( 60 ) );

  // "bob" -- SHORT this time: query anchor stays comfortably under 200 chars.
  let bob_path = shared_ancestor.join( "bob-short" );
  std::fs::create_dir_all( &bob_path ).expect( "create bob path" );

  let encoded_alice = claude_storage_core::encode_path( &alice_path ).expect( "encode alice" );
  let encoded_bob = claude_storage_core::encode_path( &bob_path ).expect( "encode bob" );

  assert!(
    encoded_alice.len() > 200 && encoded_bob.len() <= 200,
    "test setup sanity: this control must be single-sided (alice long, bob \
     short); alice len={}, bob len={}", encoded_alice.len(), encoded_bob.len()
  );

  common::write_path_project_session( &storage_root, &alice_path, "session-it88-alice-UNRELATED", 2 );
  common::write_path_project_session( &storage_root, &bob_path, "session-it88-bob-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", bob_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it88-bob-anchor" ), "must include bob (the anchor) itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it88-alice-UNRELATED" ),
    "single-sided truncation must still correctly exclude the unrelated sibling via the \
     ordinary string fast-reject (double_truncated_and_related never fires here since \
     bob's own encoding is short); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Double-Truncated Unrelated Sibling False Inclusion,
// Ancestor Direction (BUG-519)
//
// Root Cause/Why Not Caught/Fix Applied/Prevention: see IT-87 — mirrored in
// the ancestor-claim direction: `matches_relevant`'s own `is_relevant_encoded`
// gate shares the identical `double_truncated_and_related` guard, and its
// `Partial`-arm `base_path.starts_with(&p)` check (BUG-512, ancestor
// direction) is exposed the same way once that guard is bypassed for an
// unrelated pair.
//
// Pitfall: see IT-87.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-519)
fn it_89_scope_relevant_excludes_unrelated_double_truncated_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let shared_ancestor = root.path()
    .join( "v".repeat( 60 ) )
    .join( "w".repeat( 60 ) );
  std::fs::create_dir_all( &shared_ancestor ).expect( "create shared ancestor" );

  // "alice" -- candidate falsely claimed as an ANCESTOR of bob. Own encoding
  // independently exceeds 200 chars; deeper subtree never created on disk.
  let alice_path = shared_ancestor
    .join( "x".repeat( 60 ) )
    .join( "y".repeat( 60 ) )
    .join( "z".repeat( 60 ) );
  // Deliberately NOT created -- only shared_ancestor exists for real.

  // "bob" -- query anchor, a genuine sibling of alice under shared_ancestor,
  // own encoding also independently exceeds 200 chars. Created for real.
  let bob_path = shared_ancestor
    .join( "a2".repeat( 60 ) )
    .join( "b2".repeat( 60 ) )
    .join( "c2".repeat( 60 ) );
  std::fs::create_dir_all( &bob_path ).expect( "create bob path" );

  let encoded_alice = claude_storage_core::encode_path( &alice_path ).expect( "encode alice" );
  let encoded_bob = claude_storage_core::encode_path( &bob_path ).expect( "encode bob" );

  assert!(
    encoded_alice.len() > 200 && encoded_bob.len() > 200,
    "test setup sanity: both sides must independently exceed 200 chars; \
     alice len={}, bob len={}", encoded_alice.len(), encoded_bob.len()
  );
  assert!(
    !bob_path.starts_with( &alice_path ) && !alice_path.starts_with( &bob_path ),
    "test setup sanity: alice and bob must be genuine siblings, neither an \
     ancestor nor descendant of the other"
  );
  assert_ne!(
    &encoded_alice[ ..200 ], &encoded_bob[ ..200 ],
    "test setup sanity: alice and bob must NOT share a first-200-char body; \
     alice={encoded_alice}, bob={encoded_bob}"
  );

  common::write_path_project_session( &storage_root, &alice_path, "session-it89-alice-UNRELATED", 2 );
  common::write_path_project_session( &storage_root, &bob_path, "session-it89-bob-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", bob_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it89-bob-anchor" ), "must include bob (the anchor) itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it89-alice-UNRELATED" ),
    "session-it89-alice-UNRELATED must be EXCLUDED -- alice is a genuine SIBLING of bob, \
     never an ancestor of it, despite both independently exceeding the 200-char \
     truncation boundary and sharing the real ancestor {shared_ancestor:?}; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Topic-Suffixed Session of a Deeply-Nested, Separate Real
// Project Leaks Into a Shallower Real Ancestor's scope::local, Past the
// 200-Char Truncation Boundary (BUG-522, found by MAAV Round 11's Fresh
// Challenger)
//
// Root Cause: matches_local's own precondition gate
// (`dir_name.starts_with("{eb}--")`) is satisfied here because `nested`'s OWN
// encode_path output, truncated to its first 200 chars, is IDENTICAL to
// `anchor`'s full (short, untruncated) encoding followed by the "--"
// topic-boundary marker (the SAME additive-encoding property BUG-517/519
// already rely on) -- so decode_path_via_fs IS reached, unlike the
// already-covered IT-78/80/81/82/83 constructions. But once a topic suffix
// ("--faketopic") is appended to `nested`'s OWN already-truncated key,
// `search_encoded_subtree` can no longer find `nested`'s real directory (its
// own encode_path output no longer equals the full target string -- only a
// PREFIX of it does, and search_encoded_subtree only ever checks EXACT
// equality). `walk_fs`'s own incremental matching also can't reach `nested`
// as a forward-matching candidate (its piece is too long to fit in
// `remaining` past the truncation cut), and BUG-516's sibling-extension
// relocation never engages either -- `nested` is anchor's ONLY real child,
// so there is no "winning" match for another candidate's piece to extend.
// walk_fs therefore falls straight back to `Partial(anchor)` (anchor being
// the CURRENT recursion level's own directory, not a shallower parent) --
// decode_path_via_fs returns this unchanged, and matches_local's Partial arm
// (`p == base_path || base_path.starts_with(&p)`) trivially satisfies
// `p == base_path` since `p` IS `anchor`. The genuinely separate nested
// project's topic-tagged session is wrongly included.
//
// Why Not Caught: IT-78 (BUG-513) and IT-80..83 (BUG-516) each test a
// 200-char-truncated VICTIM excluded from a SHORT anchor's scope::local, but
// IT-78's victim carries no topic suffix (search_encoded_subtree finds it
// exactly, via `Full`), and IT-80..83's victim is a SIBLING with a
// name that textually extends the anchor's own name (BUG-516's fix
// specifically relocates the Partial anchor to that more-specific sibling,
// which is never an ancestor of the query anchor, so the Partial arm's
// `base_path.starts_with(&p)` disjunct correctly fails too). No existing
// fixture combines: (a) victim is a real DESCENDANT (not sibling) of the
// query anchor, (b) victim's own encoding crosses the 200-char boundary,
// AND (c) victim carries an additional topic suffix on top of its own
// already-truncated key. Only this exact combination defeats BOTH
// search_encoded_subtree (exact-match only) AND leaves matches_local's
// Partial-arm ancestor-of fallback with nothing but the query anchor itself
// to land on.
//
// Fix Applied: `search_encoded_subtree` (scope.rs) now recurses into
// children BEFORE checking `base` itself (load-bearing: prevents a shallow
// ancestor's own encoding from spuriously satisfying the new looser
// condition before a deeper, more-specific real candidate is found), and
// additionally recognizes `target.starts_with(&format!("{encoded}--"))` as a
// match, not just exact equality -- mirroring `matches_local`'s own
// pre-existing topic-boundary convention.
//
// Prevention: any future subtree-search fixture set must cover a real,
// topic-suffixed DESCENDANT past the 200-char boundary, not just a
// topic-suffixed sibling (IT-75/76/77/81/82/83) or an untagged truncated
// descendant (IT-78) -- the combination of all three properties together is
// what defeats both the exact-match subtree search and the Partial-arm
// ancestor-of fallback.
//
// Pitfall: do not "fix" this by only special-casing matches_local -- verify
// whether matches_under/matches_relevant's own Partial-arm disjuncts share
// the identical exposure for their own scope semantics (started_with /
// ancestor-of) before scoping a fix narrowly.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-522)
fn it_90_scope_local_excludes_nested_project_topic_session_past_200_char_boundary()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // Shallow, SHORT real anchor -- own encoding stays comfortably under 200
  // chars (3 components of 60 alphanumeric chars each).
  let anchor = root.path()
    .join( "a".repeat( 60 ) )
    .join( "b".repeat( 60 ) )
    .join( "c".repeat( 60 ) );
  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );

  // Real, genuinely SEPARATE nested project directly under anchor (anchor's
  // ONLY real child). Leading '!' forces the "--" topic-boundary marker
  // right where anchor's own encoding ends; the long tail pushes nested's
  // OWN full encoding well past the 200-char truncation boundary.
  let nested_name = format!( "!{}", "x".repeat( 220 ) );
  let nested = anchor.join( &nested_name );
  std::fs::create_dir_all( &nested ).expect( "create nested project dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let encoded_nested = claude_storage_core::encode_path( &nested ).expect( "encode nested path" );

  // Sanity: confirm this construction's shape (test-setup self-check, not
  // the defect itself).
  assert!(
    encoded_anchor.len() <= 200,
    "test setup sanity: anchor's own encoding must stay under 200 chars; len={}, value={encoded_anchor}",
    encoded_anchor.len()
  );
  assert!(
    encoded_nested.len() > 200,
    "test setup sanity: nested's own encoding must exceed 200 chars; len={}, value={encoded_nested}",
    encoded_nested.len()
  );
  assert!(
    encoded_nested.starts_with( &format!( "{encoded_anchor}--" ) ),
    "test setup sanity: encoded_nested must retain the '{{eb}}--' topic-boundary shape \
     (required for matches_local to even attempt decode_path_via_fs): \
     encoded_anchor={encoded_anchor}, encoded_nested={encoded_nested}"
  );

  // Topic-suffix a session onto nested's OWN (already-truncated) key --
  // same synthetic-topic-tag construction as IT-75/76/77/81/82/83
  // (`format!("{eb}--tag")`), but the base being tagged here is
  // `encoded_nested` (a real, separate, deeply-nested project's OWN key),
  // not `encoded_anchor`.
  let dir_name = format!( "{encoded_nested}--faketopic" );

  common::write_path_project_session( &storage_root, &anchor, "session-it90-anchor", 2 );
  common::write_test_session( &storage_root, &dir_name, "session-it90-nested-topic-LEAK", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it90-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it90-nested-topic-LEAK" ),
    "must NOT contain session-it90-nested-topic-LEAK: nested is a real, distinct, \
     deeply-nested SEPARATE project (past encode_path's 200-char truncation boundary), \
     not the anchor itself -- appending a synthetic topic suffix to nested's own \
     (already-truncated) key must not resurrect inclusion via decode_path_via_fs's \
     Partial-arm ancestor-of fallback collapsing to the query anchor itself; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Deep Shared-Ancestor False Inclusion, Accepted Limitation
// (BUG-520 — WON'T FIX; found by MAAV Round 11's Primary)
//
// Root Cause: `double_truncated_and_related` (scope.rs) requires the two
// encodings' literal first-200-char bodies to match before deferring to
// filesystem verification (BUG-519's own fix, IT-87/88/89). This correctly
// distinguishes a genuine ancestor/descendant pair from unrelated siblings
// UNLESS the siblings' shared real ancestor is ITSELF deep enough that its
// own pre-truncation encoding already exceeds 200 chars -- in that case both
// siblings inherit an IDENTICAL first-200-char body purely from the shared
// ancestor's own prefix, before either sibling's own distinguishing suffix
// ever begins. The body-match guard cannot tell this apart from a genuine
// relationship using the stored (truncated) strings alone.
//
// Why This Is Unclosable (not merely unfixed): once the query anchor's own
// pre-truncation encoding alone exceeds 200 chars, the ENTIRE 200-byte
// comparison window any finite-prefix-length check could inspect is already
// consumed by the anchor's own shared-ancestor prefix -- zero budget remains
// to observe anything past that boundary. A genuine descendant and an
// unrelated sibling are informationally indistinguishable from the stored,
// truncated strings alone; no finite-prefix string comparison can close this
// without storing full untruncated paths, a storage-format change out of
// scope for this decode-side algorithm. See `double_truncated_and_related`'s
// own doc comment (scope.rs) for the formal proof.
//
// Disposition: accepted, documented architectural limitation of the lossy
// truncation+hash encoding scheme -- NOT patched. This test pins the
// CURRENT (tolerated) behavior so a future change to the encoding scheme
// (e.g. one that closes this gap) is a deliberate, visible decision rather
// than a silent regression in either direction.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_91_scope_under_deep_shared_ancestor_false_inclusion_accepted_limitation()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // shared_ancestor shaped like IT-84/85's own "ancestor" (4 components of
  // 60 chars) -- deep enough to independently exceed 200 raw chars on ITS
  // OWN, standalone, unlike IT-87/88/89's shared_ancestor (2 components,
  // deliberately kept under 200 raw chars).
  let shared_ancestor = root.path()
    .join( "a".repeat( 60 ) )
    .join( "b".repeat( 60 ) )
    .join( "c".repeat( 60 ) )
    .join( "d".repeat( 60 ) );
  std::fs::create_dir_all( &shared_ancestor ).expect( "create deep shared ancestor" );

  let encoded_shared_ancestor = claude_storage_core::encode_path( &shared_ancestor )
    .expect( "encode shared ancestor" );
  assert!(
    encoded_shared_ancestor.len() > 200,
    "test setup sanity: shared_ancestor's OWN encoding must already be \
     truncated (len > 200) to target this accepted-limitation case; got len={}",
    encoded_shared_ancestor.len()
  );

  // "alice" -- unrelated sibling under shared_ancestor; own subtree never
  // materialized on disk past shared_ancestor (simulating a
  // deleted/never-fully-created project).
  let alice_path = shared_ancestor
    .join( "p".repeat( 60 ) )
    .join( "q".repeat( 60 ) );
  // Deliberately NOT created -- only shared_ancestor exists for real.

  // "bob" -- query anchor, a genuine sibling of alice under the SAME deep
  // shared_ancestor. Created for real (genuine project).
  let bob_path = shared_ancestor
    .join( "s".repeat( 60 ) )
    .join( "t".repeat( 60 ) );
  std::fs::create_dir_all( &bob_path ).expect( "create bob path" );

  let encoded_alice = claude_storage_core::encode_path( &alice_path ).expect( "encode alice" );
  let encoded_bob = claude_storage_core::encode_path( &bob_path ).expect( "encode bob" );

  assert!(
    encoded_alice.len() > 200 && encoded_bob.len() > 200,
    "test setup sanity: both sides must independently exceed 200 chars; \
     alice len={}, bob len={}", encoded_alice.len(), encoded_bob.len()
  );
  assert!(
    !bob_path.starts_with( &alice_path ) && !alice_path.starts_with( &bob_path ),
    "test setup sanity: alice and bob must be genuine siblings, neither an \
     ancestor nor descendant of the other"
  );
  assert_eq!(
    &encoded_alice[ ..200 ], &encoded_bob[ ..200 ],
    "test setup sanity: alice and bob SHOULD share a first-200-char body here \
     (unlike IT-87/89) -- shared_ancestor's own raw encoding already exceeds \
     200 chars, so both siblings inherit it verbatim as their first 200 \
     chars; alice={encoded_alice}, bob={encoded_bob}"
  );

  common::write_path_project_session( &storage_root, &alice_path, "session-it91-alice-UNRELATED", 2 );
  common::write_path_project_session( &storage_root, &bob_path, "session-it91-bob-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", bob_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it91-bob-anchor" ), "must include bob (the anchor) itself; got:\n{s}" );
  assert!(
    s.contains( "session-it91-alice-UNRELATED" ),
    "ACCEPTED LIMITATION (BUG-520, won't-fix): alice -- a genuine SIBLING of bob, never \
     nested under it -- is currently, tolerably, still included whenever both \
     independently >200-char-truncated paths share a DEEP real ancestor {shared_ancestor:?} \
     whose OWN encoding already exceeds 200 chars; this assertion pins that known behavior \
     so any future change is deliberate, not silent. If this assertion starts failing \
     (alice no longer appears), the limitation may have been closed -- update this test's \
     framing rather than treating the failure as a regression; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Deep Shared-Ancestor False Inclusion, Accepted
// Limitation, Ancestor-Claim Direction (BUG-520 — WON'T FIX)
//
// Root Cause/Why This Is Unclosable/Disposition: see IT-91 -- mirrored for
// `matches_relevant`'s own `is_relevant_encoded` gate, which shares the
// identical `double_truncated_and_related` guard.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_92_scope_relevant_deep_shared_ancestor_false_inclusion_accepted_limitation()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let shared_ancestor = root.path()
    .join( "e".repeat( 60 ) )
    .join( "f".repeat( 60 ) )
    .join( "g".repeat( 60 ) )
    .join( "h".repeat( 60 ) );
  std::fs::create_dir_all( &shared_ancestor ).expect( "create deep shared ancestor" );
  let encoded_shared_ancestor = claude_storage_core::encode_path( &shared_ancestor )
    .expect( "encode shared ancestor" );
  assert!( encoded_shared_ancestor.len() > 200, "sanity: shared_ancestor must exceed 200 raw" );

  let alice_path = shared_ancestor.join( "u".repeat( 60 ) ).join( "v".repeat( 60 ) );
  let bob_path = shared_ancestor.join( "w".repeat( 60 ) ).join( "x".repeat( 60 ) );
  std::fs::create_dir_all( &bob_path ).expect( "create bob path" );

  let encoded_alice = claude_storage_core::encode_path( &alice_path ).expect( "encode alice" );
  let encoded_bob = claude_storage_core::encode_path( &bob_path ).expect( "encode bob" );
  assert!( encoded_alice.len() > 200 && encoded_bob.len() > 200, "sanity: both exceed 200" );
  assert_eq!( &encoded_alice[ ..200 ], &encoded_bob[ ..200 ], "sanity: shared 200-char body" );

  common::write_path_project_session( &storage_root, &alice_path, "session-it92-alice-UNRELATED", 2 );
  common::write_path_project_session( &storage_root, &bob_path, "session-it92-bob-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", bob_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it92-bob-anchor" ), "must include bob itself; got:\n{s}" );
  assert!(
    s.contains( "session-it92-alice-UNRELATED" ),
    "ACCEPTED LIMITATION (BUG-520, won't-fix, ancestor direction): alice -- a sibling of \
     bob, never an ancestor of it -- is currently, tolerably, still included from \
     scope::relevant anchored at bob; see IT-91 for the full root-cause and disposition; \
     got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Byte-Index Panic on Non-ASCII Real Project Directory Name
// Straddling the 200-Byte Comparison Boundary (BUG-521; found by MAAV Round
// 11's Dimension Adversary)
//
// Root Cause: `double_truncated_and_related`'s raw byte-index slices
// `a[..200]`/`b[..200]` assumed BOTH arguments are pure-ASCII `encode_path`
// output -- true for `encoded_base`/`eb` (always freshly produced by
// `encode_path` in `resolve_scoped_projects`), but never verified for
// `dir_name` (the OTHER argument at both call sites), which is read directly
// off the real filesystem via `Storage::list_projects()` -> `fs::read_dir`
// and can be ANY real directory name that exists in the storage root --
// `Project::load` only requires valid UTF-8, never an ASCII-only /
// `encode_path`-produced shape. If such a real directory name contains a
// multi-byte UTF-8 character whose byte range straddles the byte-200 offset,
// `a[..200]` panics ("byte index 200 is not a char boundary"), crashing the
// whole `scope::under`/`scope::relevant`/`scope::around` resolution for
// EVERY project, not just the malformed one -- a DoS-shaped regression
// distinct from BUG-519/520's false-inclusion logic defects.
//
// Why Not Caught: every prior double-truncation fixture (IT-84/85/87/88/89)
// builds both sides via `encode_path` itself, which is guaranteed pure-ASCII
// (`encode_component_piece` maps every non-alphanumeric character to `-`).
// None ever exercises a REAL, filesystem-sourced directory name containing
// genuine non-ASCII bytes at the comparison boundary.
//
// Fix Applied: `double_truncated_and_related` (scope.rs) now compares via
// `common_prefix_len( a, b ) >= 200` -- the same char-boundary-safe helper
// already used elsewhere in this file -- instead of raw `a[..200] == b[..200]`
// byte slicing.
//
// Prevention: any raw byte-offset string slice in this module must first
// confirm both operands are guaranteed-ASCII (e.g. fresh `encode_path`
// output), or use a char-boundary-safe accumulation like `common_prefix_len`
// instead -- never assume a filesystem-sourced string shares `encode_path`'s
// output shape.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-521)
fn it_93_scope_under_no_panic_on_non_ascii_dir_name_straddling_200_byte_boundary()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let base_path = root.path()
    .join( "m".repeat( 60 ) )
    .join( "n".repeat( 60 ) )
    .join( "o".repeat( 60 ) )
    .join( "p".repeat( 60 ) );
  std::fs::create_dir_all( &base_path ).expect( "create base_path dir" );

  let encoded_base = claude_storage_core::encode_path( &base_path ).expect( "encode base_path" );
  assert!( encoded_base.len() > 200, "sanity: encoded_base must exceed 200 chars; got {}", encoded_base.len() );
  assert!( encoded_base.is_ascii(), "sanity: encode_path output must be pure ASCII" );

  // Malicious real directory name -- deliberately built WITHOUT encode_path,
  // simulating any real directory that happens to exist in the storage root
  // (list_projects() has no character-class filter beyond valid UTF-8).
  // Layout: '-' (1B) + 198 'x' (198B) + 'é' (2B, straddles byte 200) + 20 'y'.
  let mut malicious_dir_name = String::from( "-" );
  malicious_dir_name.push_str( &"x".repeat( 198 ) );
  malicious_dir_name.push( 'é' ); // U+00E9, UTF-8 bytes occupy offsets [199,201)
  malicious_dir_name.push_str( &"y".repeat( 20 ) );

  assert!( malicious_dir_name.len() > 200, "sanity: malicious dir_name must exceed 200 bytes" );
  assert!(
    !malicious_dir_name.is_char_boundary( 200 ),
    "sanity: byte offset 200 must NOT be a char boundary in malicious_dir_name -- \
     this is the exact shape the old a[..200] slice could not handle"
  );

  common::write_test_session( &storage_root, &malicious_dir_name, "session-it93-malicious", 2 );
  common::write_path_project_session( &storage_root, &base_path, "session-it93-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", base_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it93-anchor" ), "must include the anchor itself; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Byte-Index Panic on Non-ASCII Real Project Directory
// Name Straddling the 200-Byte Comparison Boundary (BUG-521)
//
// Root Cause/Why Not Caught/Fix Applied/Prevention: see IT-93 -- mirrored for
// `matches_relevant`'s own `is_relevant_encoded` gate, queried from a deep
// descendant so the ancestor-direction check is exercised against the
// malicious directory name.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-521)
fn it_94_scope_relevant_no_panic_on_non_ascii_dir_name_straddling_200_byte_boundary()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let base_path = root.path()
    .join( "m".repeat( 60 ) )
    .join( "n".repeat( 60 ) )
    .join( "o".repeat( 60 ) )
    .join( "p".repeat( 60 ) );
  std::fs::create_dir_all( &base_path ).expect( "create base_path dir" );

  let encoded_base = claude_storage_core::encode_path( &base_path ).expect( "encode base_path" );
  assert!( encoded_base.len() > 200, "sanity: encoded_base must exceed 200 chars" );
  assert!( encoded_base.is_ascii(), "sanity: encode_path output must be pure ASCII" );

  let mut malicious_dir_name = String::from( "-" );
  malicious_dir_name.push_str( &"x".repeat( 198 ) );
  malicious_dir_name.push( 'é' );
  malicious_dir_name.push_str( &"y".repeat( 20 ) );
  assert!( !malicious_dir_name.is_char_boundary( 200 ), "sanity: byte 200 must straddle a char" );

  common::write_test_session( &storage_root, &malicious_dir_name, "session-it94-malicious", 2 );
  common::write_path_project_session( &storage_root, &base_path, "session-it94-anchor", 2 );

  // Query FROM a deep descendant of base_path so matches_relevant's own
  // ancestor-direction check is exercised against the malicious dir_name.
  let descendant = base_path.join( "deep-query-anchor" );
  std::fs::create_dir_all( &descendant ).expect( "create descendant" );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", descendant.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it94-anchor" ), "must include the anchor itself; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Control: Unaffected by BUG-521 (BUG-521)
//
// Pitfall: `matches_local` has no `double_truncated_and_related` call site
// at all (confirmed by direct reading of scope.rs) -- this control isolates
// the panic to `matches_under`/`is_relevant_encoded` specifically. If this
// control ever starts failing, a NEW code path calling
// `double_truncated_and_related` (or an equivalent raw byte slice) was
// introduced in `matches_local` without the char-boundary-safe fix from
// IT-93/94.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_95_scope_local_no_panic_control_unaffected_by_bug_521()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let base_path = root.path()
    .join( "m".repeat( 60 ) )
    .join( "n".repeat( 60 ) )
    .join( "o".repeat( 60 ) )
    .join( "p".repeat( 60 ) );
  std::fs::create_dir_all( &base_path ).expect( "create base_path dir" );

  let mut malicious_dir_name = String::from( "-" );
  malicious_dir_name.push_str( &"x".repeat( 198 ) );
  malicious_dir_name.push( 'é' );
  malicious_dir_name.push_str( &"y".repeat( 20 ) );
  assert!( !malicious_dir_name.is_char_boundary( 200 ), "sanity: byte 200 must straddle a char" );

  common::write_test_session( &storage_root, &malicious_dir_name, "session-it95-malicious", 2 );
  common::write_path_project_session( &storage_root, &base_path, "session-it95-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", base_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it95-anchor" ), "must include the anchor itself; got:\n{s}" );
}

// ─────────────────────────────────────────────────────────────────────────────
// search_encoded_subtree — Genuine Same-Encoding Sibling Collision Preserved
// as AmbiguousFull, Not an Arbitrary First-Match (BUG-523)
//
// Root Cause: `search_encoded_subtree` returned `Option<PathBuf>` and
// short-circuited on the FIRST match found anywhere in ANY sibling's own
// subtree (`return Some(found)` inside the `for entry in entries.flatten()`
// loop, never examining the remaining siblings). Two real, DIFFERENT
// sibling directories whose own `encode_path()` output collides identically
// -- e.g. one named with a leading `!` and one with a leading `_`, both
// mapped to the same `--` escape by `encode_component_piece` -- each
// independently satisfy `encoded == target`, but only whichever
// `std::fs::read_dir` happened to enumerate first (a platform-unspecified,
// unstable order) was ever reported; the other was silently never checked.
//
// Why Not Caught: this is the exact same collision class `walk_fs`'s own
// `full_matches`/`AmbiguousFull` machinery already exists to catch
// (BUG-518), but `search_encoded_subtree` predates BUG-518 and was never
// revisited when `FsDecodeOutcome` gained its ambiguity-preserving variant
// -- no prior fixture ever drove a decode into the >200-char truncation
// fallback with two genuinely tied candidates at once.
//
// Fix Applied: `search_encoded_subtree` (scope.rs) now returns
// `FsDecodeOutcome` (reusing the existing type) instead of `Option<PathBuf>`,
// completing the FULL loop over every sibling at each level -- never
// returning early -- and collecting every match into `child_matches`; 2+
// distinct matches produce `AmbiguousFull` rather than an arbitrary winner.
//
// Prevention: any future subtree-search fixture set must include a genuine,
// symmetric same-encoding sibling collision (this test) as well as an
// asymmetric one where one sibling's match is objectively more specific
// than the other's (IT-97) -- the two look superficially similar but
// require different resolutions (real tie vs. rankable specificity).
//
// Pitfall: do not reintroduce an early `return` inside the sibling loop --
// that is precisely the short-circuit this fix removes. Do not collapse
// `AmbiguousFull` back to a single arbitrary candidate.
//
// Also guards (BUG-530): this fixture's collision arises via a
// special-LEADING-character escape ('!' vs '_', both stripped to the same
// piece) -- the escape's own "--" separator is, by construction, exactly
// the shared anchor's own encoding's trailing boundary. BUG-530's first
// version suppressed the loose "--"-boundary self-match only at the tied
// candidates themselves, leaving it live at their common ancestor -- which
// this fixture's shape spuriously satisfies, manufacturing a false
// `Full(anchor)` that silently discarded the genuine tie. See
// `search_encoded_subtree_tied`'s own doc comment (scope.rs) for the
// corrected fix.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-523)
fn it_96_scope_local_search_encoded_subtree_preserves_genuine_sibling_collision_as_ambiguous()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anchor = root.path().join( "anc96it" );
  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );

  // Two REAL sibling directories under anchor, differing only in their
  // leading special character ('!' vs '_') -- both normalize identically
  // under encode_component_piece (every non-alphanumeric leading byte maps
  // to the same "--" marker), so their full encode_path() output MUST be
  // byte-for-byte identical while remaining two genuinely different real
  // directories on disk.
  let tail = "a".repeat( 140 );
  let sib1 = anchor.join( format!( "!{tail}" ) );
  let sib2 = anchor.join( format!( "_{tail}" ) );
  std::fs::create_dir_all( &sib1 ).expect( "create sib1 dir" );
  std::fs::create_dir_all( &sib2 ).expect( "create sib2 dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor" );
  let encoded_sib1 = claude_storage_core::encode_path( &sib1 ).expect( "encode sib1" );
  let encoded_sib2 = claude_storage_core::encode_path( &sib2 ).expect( "encode sib2" );

  assert!(
    encoded_anchor.len() < 150,
    "sanity: anchor's own encoding must stay well under 200 chars; len={}", encoded_anchor.len()
  );
  assert!(
    encoded_sib1.len() < 200,
    "sanity: sib1's own encoding must stay UNDER 200 chars (untruncated); len={}", encoded_sib1.len()
  );
  assert_eq!(
    encoded_sib1, encoded_sib2,
    "sanity: sib1 ('!'+140a) and sib2 ('_'+140a) MUST encode identically -- \
     this is the load-bearing collision the whole test depends on"
  );

  // Session key: sib1's (== sib2's) own encoding + a long synthetic topic
  // suffix, long enough to push the WHOLE key past 200 chars -- this is
  // what forces decode_path_via_fs to fall back to search_encoded_subtree.
  let topic_tag = "z".repeat( 60 );
  let dir_name = format!( "{encoded_sib1}--{topic_tag}" );
  assert!( dir_name.len() > 200, "sanity: session key must exceed 200 chars; len={}", dir_name.len() );

  common::write_test_session( &storage_root, &dir_name, "session-it96-ambiguous-topic", 2 );
  common::write_path_project_session( &storage_root, &anchor, "session-it96-anchor-control", 2 );

  let query = | base : &std::path::Path | -> String
  {
    let out = common::clg_cmd()
      .env( "HOME", root.path().to_str().unwrap() )
      .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
      .arg( ".project.list" )
      .arg( "detail::sessions" )
      .arg( "scope::local" )
      .arg( format!( "path::{}", base.display() ) )
      .output()
      .unwrap();
    common::assert_exit( &out, 0 );
    common::stdout( &out )
  };

  let s_sib1 = query( &sib1 );
  let s_sib2 = query( &sib2 );

  assert!(
    !s_sib1.contains( "session-it96-anchor-control" ),
    "query anchored at sib1 must NOT include anchor's own unrelated control session; got:\n{s_sib1}"
  );
  assert!(
    !s_sib2.contains( "session-it96-anchor-control" ),
    "query anchored at sib2 must NOT include anchor's own unrelated control session; got:\n{s_sib2}"
  );

  // THE PROBE: the ambiguous-topic session's key is, by construction,
  // EQUALLY derivable from either sib1's or sib2's own encoding (they are
  // byte-for-byte identical). A genuine irreducible ambiguity like this must
  // be preserved (AmbiguousFull) and each caller checks its own relationship
  // against every tied candidate -- since base_path (sib1 for query A, sib2
  // for query B) trivially "is" one of the two ambiguous candidates in BOTH
  // queries, both queries must include the session.
  assert!(
    s_sib1.contains( "session-it96-ambiguous-topic" ) && s_sib2.contains( "session-it96-ambiguous-topic" ),
    "search_encoded_subtree must preserve the genuine tie between two \
     encode-identical real siblings (AmbiguousFull), not pick an arbitrary \
     single winner; got sib1 output:\n{s_sib1}\n---\ngot sib2 output:\n{s_sib2}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// search_encoded_subtree — Real Short Sibling's Coincidental Textual Prefix
// Does Not Spuriously Tie Against a Real Long Sibling's Own Session (BUG-523)
//
// Root Cause: a first version of the BUG-523 fix (IT-96) collected every
// match into `child_matches` and treated `len() > 1` alone as
// `AmbiguousFull` -- this over-collects. Two real SIBLINGS whose names are
// unrelated except that one is a literal text prefix of the other (e.g.
// `anchor` and `anchor__<...>`) produce a SHORT candidate that spuriously
// satisfies the very same `target.starts_with("{encoded}--")` boundary
// check as the true, longer, correct candidate -- not because the short one
// has any real topic-tagged session, but because the LONG sibling's own
// real name, once encoded, happens to textually extend the short one's
// encoding across what looks like a topic boundary but is actually just the
// "__" mid-name separator of a wholly unrelated real directory. Unlike
// IT-96's own fixture (two siblings with BYTE-IDENTICAL encodings -- a
// genuine, symmetric, irreducible ambiguity), this shape has a real,
// more-specific answer available: the long candidate's own match consumes
// strictly more of `target`, and when it is an EXACT match it is
// definitionally correct in a way a same-level sibling's merely-loose
// prefix match cannot outrank.
//
// Why Not Caught: no prior fixture drove `search_encoded_subtree` with a
// REAL, short, PLAIN sibling competing against a REAL, long, truncated
// sibling at the SAME parent, both surviving into the candidate set at
// once -- IT-96's collision is symmetric (identical encodings); this one is
// asymmetric (one candidate strictly more specific than the other).
//
// Fix Applied: `rank_subtree_candidates` (scope.rs) ranks collected
// candidates by specificity before treating a multi-candidate result as
// genuinely ambiguous -- an EXACT match (`encode_path(candidate) ==
// target`) always outranks a loose (`target.starts_with("{encoded}--")`)
// match, and among same-tier candidates the LONGEST `encode_path` output
// wins. Only candidates tied on BOTH axes -- same exactness tier AND same
// encoded length -- remain `AmbiguousFull` (IT-96's own fixture).
//
// Prevention: any future subtree-search fixture set must cover both the
// symmetric collision (IT-96) and this asymmetric prefix-relationship
// shape -- they require different resolutions and are easy to conflate
// under a single "any match = ambiguous" test.
//
// Pitfall: do not rank by raw string content or `read_dir` order -- only by
// (is_exact, encoded_len), computed fresh via `encode_path` on each
// collected candidate; a length-only rank without the exactness tier would
// wrongly let a long LOOSE match outrank a short EXACT one on some other
// input shape even though exact equality is strictly more certain than any
// prefix heuristic.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-523)
fn it_97_scope_local_search_encoded_subtree_prefers_specific_match_over_sibling_prefix_collision()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // p: shared real ancestor, comfortably under 200 chars.
  let p = root.path()
    .join( "m".repeat( 60 ) )
    .join( "n".repeat( 60 ) );
  std::fs::create_dir_all( &p ).expect( "create p dir" );

  // y2: short, plain real sibling directly under p. No children.
  let y2 = p.join( "anchor" );
  std::fs::create_dir_all( &y2 ).expect( "create y2 dir" );

  // y3: real sibling of y2, also directly under p. Its name textually
  // EXTENDS y2's own name across a "__" -> "--" boundary, padded long
  // enough that p+y3's combined pre-truncation encoding exceeds 200 chars.
  // No children.
  let y3_name = format!( "anchor__{}", "e".repeat( 60 ) );
  let y3 = p.join( &y3_name );
  std::fs::create_dir_all( &y3 ).expect( "create y3 dir" );

  let encoded_y2 = claude_storage_core::encode_path( &y2 ).expect( "encode y2 path" );
  let encoded_y3 = claude_storage_core::encode_path( &y3 ).expect( "encode y3 path" );

  assert!(
    encoded_y2.len() <= 200,
    "sanity: y2's own encoding must stay under 200 chars (short, untruncated); len={}", encoded_y2.len()
  );
  assert!(
    encoded_y3.len() > 200,
    "sanity: y3's own encoding must exceed 200 chars (truncated+hashed); len={}", encoded_y3.len()
  );
  assert!(
    encoded_y3.starts_with( &format!( "{encoded_y2}--" ) ),
    "sanity: encoded_y3 (truncated) must retain the '{{encoded_y2}}--' prefix shape -- \
     required for both y2 and y3 to independently satisfy the topic-boundary match \
     condition against the same target string"
  );

  // Topic-suffix a session onto y3's OWN (already-truncated) key -- y3 has
  // a real, short, competing SIBLING (y2) at the same level.
  let dir_name = format!( "{encoded_y3}--injectedtopic97z" );

  common::write_path_project_session( &storage_root, &y2, "session-it97-y2-own", 2 );
  common::write_path_project_session( &storage_root, &y3, "session-it97-y3-own", 2 );
  common::write_test_session( &storage_root, &dir_name, "session-it97-y3-topic-SHOULDBEONY3ONLY", 2 );

  // Query 1: scope::local at y2 -- must include y2's own session, must NOT
  // include y3's own session or its topic-tagged session (y2 != y3,
  // unrelated siblings).
  let out_y2 = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", y2.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out_y2, 0 );
  let s_y2 = common::stdout( &out_y2 );

  // Query 2: scope::local at y3 -- must include y3's own session AND its
  // topic-tagged session (a real project's own topic-suffixed session
  // belongs to it, per the IT-90-established convention).
  let out_y3 = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", y3.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out_y3, 0 );
  let s_y3 = common::stdout( &out_y3 );

  assert!( s_y2.contains( "session-it97-y2-own" ), "scope::local@y2 must include y2's own session; got:\n{s_y2}" );
  assert!(
    !s_y2.contains( "session-it97-y3-own" ) && !s_y2.contains( "session-it97-y3-topic-SHOULDBEONY3ONLY" ),
    "scope::local@y2 must NOT include any of y3's sessions -- y2 and y3 are unrelated \
     real siblings; the specificity ranking must prefer y3's own exact/longer match \
     over y2's coincidental textual prefix; got:\n{s_y2}"
  );
  assert!( s_y3.contains( "session-it97-y3-own" ), "scope::local@y3 must include y3's own session; got:\n{s_y3}" );
  assert!(
    s_y3.contains( "session-it97-y3-topic-SHOULDBEONY3ONLY" ),
    "scope::local@y3 must include its OWN topic-tagged session; got:\n{s_y3}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Control: Anchor's Own Topic Session Included With No Decoy
// Sibling Present (BUG-524)
//
// Sanity baseline for IT-99 -- isolates the decoy sibling as the causal
// factor for the false-exclusion defect, mirroring IT-88's own control
// pattern for a different defect class.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_98_scope_local_control_includes_anchor_topic_session_without_decoy()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it98parent" );
  let anchor = parent.join( "w" );
  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let dir_name = format!( "{encoded_anchor}--it98topic" );
  common::write_test_session( &storage_root, &dir_name, "session-it98-anchor-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it98-anchor-topic" ),
    "control: anchor's own topic-tagged session must be included when no decoy \
     sibling exists; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Extension-Named Decoy Sibling No Longer Hijacks a Correct
// Partial Anchor, Causing False Exclusion (BUG-524)
//
// Root Cause: `walk_fs`'s BUG-516 extension-sibling promotion block
// promoted ANY real sibling whose own encoded piece textually extended the
// current winning match's piece and exceeded the local `remaining` budget
// -- via a pure string-length comparison (`piece.len() > remaining.len()`),
// with NO recursive verification that the promoted sibling was actually the
// true target, and no tie-detection when 2+ such siblings qualified. A
// purely decorative decoy directory ("w" + 40 Q's) that shares no session
// and has no relationship to the query could unconditionally hijack
// `decode_path_via_fs`'s `Partial` result away from the correct, short
// anchor "w", causing `matches_local`'s `Partial` arm (`p == base_path ||
// base_path.starts_with(&p)`) to fail even though the session genuinely
// belongs to "w".
//
// Why Not Caught: every existing BUG-516 fixture (IT-80..83) constructs the
// extension-sibling as the CORRECT, intended target -- the thing the query
// is trying to find -- so the promotion "succeeding" always looked like the
// fix working as designed. No existing fixture makes the promoted sibling a
// pure DECOY unrelated to the query, so the false-exclusion direction
// (promoting the WRONG entry away from a genuinely correct short anchor)
// was never exercised.
//
// Fix Applied: `walk_fs`'s extension-sibling block (scope.rs) no longer
// promotes a guessed winner via a string-length heuristic. It instead
// detects whether truncation could plausibly make ANY sibling's own piece
// ambiguous relative to the current winner using an exact boundary check
// (`consumed_so_far + piece.len() > 199`, the literal `encode_path`
// truncation threshold) and, when so, defers entirely to the PARENT level
// (`Partial(base)`) rather than guessing which candidate is right -- the
// parent-level `search_encoded_subtree` fallback (BUG-523, IT-96/97) then
// makes the final, verified determination via real-filesystem checks
// instead of an in-memory string comparison.
//
// Prevention: any future extension-sibling-promotion fixture set must
// include a pure DECOY (unrelated to the query, no session of its own
// relevant to the anchor) as well as a genuine target (IT-80..83) --
// confirming the fix distinguishes "this sibling MIGHT be the truncated
// real target" (defer, verify) from "this sibling IS trivially the real
// target" (the already-covered case).
//
// Pitfall: do not reintroduce a string-length-only promotion heuristic; do
// not promote directly to a guessed candidate -- defer to the parent and
// let real-filesystem verification (search_encoded_subtree) resolve it.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-524)
fn it_99_scope_local_includes_anchor_topic_session_despite_extension_sibling_decoy()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it99parent" );
  let anchor = parent.join( "w" );
  // Decoy: shares no session, unrelated to the query, but its own encoded
  // piece ("-w" + 40 Q's) textually extends the anchor's own piece ("-w")
  // and is far longer than the short "remaining" budget left at this
  // recursion level once the synthetic topic tag is appended below.
  let decoy = parent.join( format!( "w{}", "Q".repeat( 40 ) ) );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &decoy ).expect( "create decoy dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let dir_name = format!( "{encoded_anchor}--it99topic" );
  common::write_test_session( &storage_root, &dir_name, "session-it99-anchor-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it99-anchor-topic" ),
    "anchor's own topic-tagged session must still be included when an unrelated \
     extension-named decoy sibling exists on disk -- decode must not let a \
     purely-coincidental sibling hijack the Partial anchor away from the genuine, \
     correct match; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Extension-Named Decoy Sibling, Shared walk_fs Machinery
// (BUG-524)
//
// Root Cause/Why Not Caught/Fix Applied/Prevention/Pitfall: see IT-99 --
// confirms the fix lives in the shared `walk_fs` machinery, not
// code-path-specific to `matches_local`.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-524)
fn it_100_scope_under_includes_anchor_topic_session_despite_extension_sibling_decoy()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it100parent" );
  let anchor = parent.join( "w" );
  let decoy = parent.join( format!( "w{}", "Q".repeat( 40 ) ) );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &decoy ).expect( "create decoy dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let dir_name = format!( "{encoded_anchor}--it100topic" );
  common::write_test_session( &storage_root, &dir_name, "session-it100-anchor-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it100-anchor-topic" ),
    "scope::under must still include anchor's own topic-tagged session (anchor is \
     itself always in scope::under's result set) despite the unrelated \
     extension-named decoy sibling; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Extension-Named Decoy Sibling, Ancestor-Claim Direction
// (BUG-524)
//
// Root Cause/Why Not Caught/Fix Applied/Prevention/Pitfall: see IT-99 -- the
// candidate ancestor's OWN topic-tagged key must still resolve to itself
// despite the decoy, so it's correctly recognized as relevant to a real
// descendant path.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-524)
fn it_101_scope_relevant_includes_ancestor_topic_session_despite_extension_sibling_decoy()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it101parent" );
  let anchor = parent.join( "w" );
  let child = anchor.join( "child" );
  let decoy = parent.join( format!( "w{}", "Q".repeat( 40 ) ) );

  std::fs::create_dir_all( &child ).expect( "create anchor/child dir" );
  std::fs::create_dir_all( &decoy ).expect( "create decoy dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let dir_name = format!( "{encoded_anchor}--it101topic" );
  common::write_test_session( &storage_root, &dir_name, "session-it101-anchor-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", child.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it101-anchor-topic" ),
    "scope::relevant queried from anchor/child must still include the ancestor's \
     own topic-tagged session (w is a real ancestor of w/child) despite the \
     unrelated extension-named decoy sibling; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Two Tied Extension-Named Decoys Still Correctly Excluded
// (BUG-524)
//
// Confirms the false-exclusion fix is not an artifact of picking exactly
// one decoy's specific name -- the defer-to-parent redesign has no
// dependency on `std::fs::read_dir`'s unspecified enumeration order at all
// (unlike the OLD promote-a-guessed-winner design, which had no
// tie-detection whatsoever for 2+ simultaneously-qualifying siblings), so
// the result stays correct regardless of how many decoys exist.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-524)
fn it_102_scope_local_includes_anchor_topic_session_despite_two_tied_extension_sibling_decoys()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it102parent" );
  let anchor = parent.join( "w" );
  let decoy1 = parent.join( format!( "w{}", "Q".repeat( 40 ) ) );
  let decoy2 = parent.join( format!( "w{}", "R".repeat( 40 ) ) );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &decoy1 ).expect( "create decoy1 dir" );
  std::fs::create_dir_all( &decoy2 ).expect( "create decoy2 dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let dir_name = format!( "{encoded_anchor}--it102topic" );
  common::write_test_session( &storage_root, &dir_name, "session-it102-anchor-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it102-anchor-topic" ),
    "anchor's own topic-tagged session must be included even with TWO \
     equally-plausible, equally-unrelated extension-named decoy siblings \
     present (tie case); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Isolation Control: Non-Extending Sibling Does Not Trigger
// the Defect (BUG-524)
//
// Pins down that `piece.starts_with(winning_piece)` specifically (not
// merely "a long sibling exists at this level") was ever the active
// condition -- mirrors IT-88's own single-sided-truncation isolation
// pattern for a different defect class.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_103_scope_local_control_includes_anchor_topic_session_with_non_extending_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it103parent" );
  let anchor = parent.join( "w" );
  // Same length as IT-99's decoy, but does NOT share "w"'s own piece prefix
  // at all -- isolates "textually extends the winning piece" as the active
  // causal factor, not mere long-sibling presence.
  let non_extending_sibling = parent.join( "Z".repeat( 41 ) );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &non_extending_sibling ).expect( "create non-extending sibling dir" );

  let encoded_anchor = claude_storage_core::encode_path( &anchor ).expect( "encode anchor path" );
  let dir_name = format!( "{encoded_anchor}--it103topic" );
  common::write_test_session( &storage_root, &dir_name, "session-it103-anchor-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it103-anchor-topic" ),
    "a long sibling whose piece does NOT extend the winning piece must not affect \
     the anchor's own topic-tagged session inclusion; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Spurious Truncation-Boundary Defer on a Short Encoding
// False-Includes a Ghost Descendant (BUG-525)
//
// Root Cause: `walk_fs`'s Fix(BUG-524) defer detected "a real sibling might
// plausibly have been cut off by encode_path's 200-char truncation" via
// `consumed_so_far + piece.len() > 199` — an exact check against the fixed
// boundary constant, but with NO check that the encoded string being
// decoded actually reached that boundary (`total_len` was never consulted).
// When the full encoding is short (~34 chars), truncation is impossible by
// construction, yet a long real sibling (~195-byte piece) at a shallow
// level (`consumed_so_far` ~19) still tripped `19 + 195 = 214 > 199`. The
// defer then returned `Partial(base)` one level SHALLOWER than the truly
// verified candidate (`main_sub`), and `decode_path_via_fs`'s
// `Partial(p) if encoded.len() > 200` gate — the only path to the
// `search_encoded_subtree` rescue the defer's own rationale relied on —
// did not fire, because the encoding was short. `matches_under`'s Partial
// arm then evaluated `base_path.starts_with(&p)` against the retreated
// anchor `/T/it104parent` (true) instead of the verified
// `/T/it104parent/main_sub` (false), including a session whose true
// project path `/T/it104parent/main_sub/ghost` is NOT under the query
// anchor `/T/it104parent/main`.
//
// Why Not Caught: IT-99..IT-102's decoy siblings are 42 bytes — they
// exercise the boundary check only in its negative regime
// (`25 + 42 < 199`, defer never fires). IT-80..IT-83's long extension
// siblings only ever appear alongside genuinely >200-char (truncated)
// targets, where the defer is legitimate and the subtree search rescues
// the outcome. No prior fixture combined a defer-tripping sibling length
// with a SHORT total encoding — the only regime where the defer was both
// spurious and unrescued.
//
// Fix Applied: the defer is gated on `total_len >= 200` — exactly
// `decode_path_via_fs`'s own `encoded.len() > 200` rescue-gate condition
// restated (`total_len` is measured on the leading-`-`-stripped `inner`),
// so the defer can now fire only in the regime where the rescue search is
// guaranteed to run.
//
// Prevention: this fixture combines a ~195-byte extension sibling with a
// ~34-char total encoding and asserts the ghost session stays excluded;
// the sibling's own session and the anchor's own session act as controls
// proving the decoy's presence is purely structural.
//
// Pitfall: do not "fix" this by shortening the sibling-length threshold or
// comparing against `remaining.len()` (BUG-524 defect #1's own corruptible
// proxy) — the discriminating fact is whether the encoded string being
// decoded could have been truncated at all, which only `total_len` knows.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-525)
fn it_104_scope_under_excludes_ghost_descendant_despite_long_extension_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent  = root.path().join( "it104parent" );
  let anchor  = parent.join( "main" );
  // Real, unrelated underscore-sibling of the anchor (encodes to the same
  // `-main-sub` prefix shape a nested `main/sub` would) — exists on disk,
  // but its `ghost` child deliberately does NOT (deleted-project shape).
  let sibling = parent.join( "main_sub" );
  let ghost   = sibling.join( "ghost" );
  // Decoy: real sibling whose own name textually extends `main_sub`'s piece
  // (`-main-sub`) and is long enough (~195-byte piece) to trip
  // `consumed_so_far + piece.len() > 199` at a shallow level even though the
  // whole encoding is ~34 chars and truncation is impossible.
  let decoy   = parent.join( format!( "main_sub{}", "x".repeat( 185 ) ) );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );
  std::fs::create_dir_all( &decoy ).expect( "create decoy dir" );
  // Deliberately do NOT create `ghost` — the session below simulates a
  // project whose directory was deleted after recording.

  common::write_path_project_session( &storage_root, &anchor, "session-it104-anchor", 2 );
  // Attack: session recorded for the sibling's since-deleted `ghost` child.
  // Its storage key shares the anchor's encoded prefix (`-main-` collides
  // with `-main-sub`'s start), so it passes `matches_under`'s fast-reject
  // and reaches the filesystem-verified decode this test exercises.
  common::write_path_project_session( &storage_root, &ghost, "session-it104-ghost", 2 );
  // Control: the decoy's OWN session must be excluded on its own merits,
  // proving any leak of `session-it104-ghost` is the defer's side-effect,
  // not a generally-broken decode of this directory level.
  common::write_path_project_session( &storage_root, &decoy, "session-it104-decoy", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it104-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it104-decoy" ),
    "CONTROL: the long decoy sibling's own session must be excluded \
     (main_sub<x185> is not under main); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it104-ghost" ),
    "must NOT contain session-it104-ghost: /it104parent/main_sub/ghost is NOT under \
     /it104parent/main. A spurious BUG-524 defer-to-parent \
     (consumed_so_far ~19 + decoy piece ~195 > 199 on a ~34-char encoding where \
     truncation is impossible) would retreat walk_fs's verified Partial anchor from \
     main_sub to its parent it104parent, where matches_under's \
     base_path.starts_with(&p) disjunct would falsely fire; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local — Spurious Truncation-Boundary Defer on a Short Encoding
// False-Includes a Real Nested Project's Topic-Tagged Session (BUG-525)
//
// Root Cause: same defer defect as IT-104 (the `total_len >= 200` gate was
// missing), one recursion level down and through `matches_local`'s Partial
// arm instead. The candidate storage key is
// `encode_path(anchor/.hid) + "--it105topic"` — a topic-tagged session of
// the REAL nested project `anchor/.hid`, the exact BUG-509/BUG-522
// exclusion class. With a ~196-byte extension sibling `.hid<x190>` present
// beside `.hid`, the defer tripped at the anchor's own level
// (`consumed_so_far` ~19 + 196 > 199, total encoding ~34 chars),
// retreating the verified `Partial(anchor/.hid)` to `Partial(anchor)`.
// `matches_local` then evaluated `p == base_path` — TRUE for the retreated
// anchor — and included a nested project's session into the anchor's
// strictest scope, the cross-project data leak BUG-509 exists to prevent.
// Sound code keeps `Partial(anchor/.hid)`, where both `p == base_path` and
// `base_path.starts_with(&p)` are false and the session is excluded.
//
// Why Not Caught: IT-99/IT-102 (`scope::local`, extension-sibling decoys)
// use 42-byte decoys against the anchor's OWN topic session — the defer
// never fires, and the correct Partial(anchor) is what inclusion depends
// on. No prior fixture placed the decoy beside a NESTED real project
// (where the correct Partial is deeper than the anchor, and retreating it
// flips exclusion to inclusion) with a decoy long enough to trip the
// boundary on a short encoding.
//
// Fix Applied: identical to IT-104 — the defer is gated on
// `total_len >= 200` (truncation actually possible), so a short encoding
// can never retreat a verified Partial anchor.
//
// Prevention: this fixture pins the `scope::local` entry point with the
// decoy beside a nested real project; IT-104 pins the same defect through
// `scope::under` one level up.
//
// Pitfall: the conservative `p == base_path || base_path.starts_with(&p)`
// disjunct is correct for GENUINELY unverifiable remainders (synthetic
// topic tags on the anchor itself) — the defect was purely that the defer
// handed it a shallower `p` than the filesystem actually verified, not the
// disjunct itself.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-525)
fn it_105_scope_local_excludes_nested_project_topic_despite_long_extension_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anchor = root.path().join( "it105main" );
  // Real nested project, dot-prefixed (its piece is `--hid`, the `--`
  // topic-boundary shape) — a genuine, separate project from the anchor.
  let nested = anchor.join( ".hid" );
  // Decoy: real sibling of `.hid` whose piece (`--hid-x...`, ~196 bytes)
  // textually extends `--hid` and would trip the 199 boundary at the
  // anchor's level on a short (~34-char) total encoding.
  let decoy  = anchor.join( format!( ".hid{}", "x".repeat( 190 ) ) );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &nested ).expect( "create nested project dir" );
  std::fs::create_dir_all( &decoy ).expect( "create decoy dir" );

  common::write_path_project_session( &storage_root, &anchor, "session-it105-anchor", 2 );
  // Attack: topic-tagged session of the REAL nested project — BUG-509/522's
  // exclusion class. The topic tag is synthetic (no `-it105topic` dir on disk).
  let nested_encoded = claude_storage_core::encode_path( &nested ).expect( "encode nested path" );
  let nested_topic_id = format!( "{nested_encoded}--it105topic" );
  common::write_test_session( &storage_root, &nested_topic_id, "session-it105-nested-topic", 2 );
  // Control: the decoy's own plain session must be excluded on its own merits.
  common::write_path_project_session( &storage_root, &decoy, "session-it105-decoy", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it105-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it105-decoy" ),
    "CONTROL: the long decoy sibling's own session must be excluded \
     (.hid<x190> is not the anchor); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it105-nested-topic" ),
    "must NOT contain session-it105-nested-topic: a REAL nested project's \
     topic-tagged session never belongs to the parent anchor's scope::local \
     (BUG-509 class). A spurious BUG-524 defer (consumed_so_far ~19 \
     + decoy piece ~196 > 199 on a ~34-char encoding) would retreat the verified \
     Partial(anchor/.hid) to Partial(anchor), where matches_local's \
     p == base_path disjunct would falsely fire; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Partial-vs-Partial Tie Collapse Reintroduced the
// Shared-Parent False-Inclusion BUG-518 Eliminated for the Full Arm
// (BUG-526)
//
// Root Cause: Fix(BUG-518) patched only `walk_fs`'s full-match tie arm
// (-> `AmbiguousFull`, preserving the full candidate set). The older
// Partial-vs-Partial tie arm collapsed a genuine tie straight to the tied
// candidates' shared PARENT with no equivalent protection — discarding
// exactly which real subtrees were in play. A synthetic (non-real-dir)
// `--topic` suffix (Fix(BUG-512)'s mechanism) forces resolution through
// the Partial arm by preventing `remaining.is_empty()` from ever being
// reached, so the SAME logical ambiguity IT-86 drives to a Full tie flowed
// through the unprotected arm instead: collapsing `it106anc-foo` /
// `it106anc.foo` (two real siblings of the anchor, NEITHER related to it)
// to their shared parent `it106parent` wrongly satisfied
// `anchor.starts_with(it106parent)`, including the ambiguous session.
//
// Why Not Caught: IT-86 (BUG-518's own regression test) only ever drives
// the collision to a FULL match — each decoy gets a real `bar` child, so
// `remaining.is_empty()` completes the resolution and the Partial-tie arm
// is never reached. No prior fixture layered a synthetic topic suffix onto
// a decoy-collision shape.
//
// Fix Applied: the tie arm preserves the full tied-candidate set as the
// new `FsDecodeOutcome::AmbiguousPartial` variant — Partial semantics per
// candidate (each is an incomplete prefix, not the complete resolutions
// `AmbiguousFull` carries) — and each caller applies its own relationship
// predicate to every candidate individually, exactly as Fix(BUG-518) did
// for `AmbiguousFull`.
//
// Prevention: this fixture ties two real siblings unrelated to the anchor
// under a synthetic topic suffix and asserts the ambiguous session stays
// excluded; IT-79 pins the complementary conservative-include case (the
// query anchor itself inside the tied set).
//
// Pitfall: do not collapse the set back to `Partial(base)` and do not
// reuse `AmbiguousFull` for it — callers apply STRICT per-candidate checks
// to `AmbiguousFull`, which would falsely exclude the conservative
// `base_path.starts_with(&p)` direction these incomplete prefixes
// legitimately require (see IT-79).
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-526)
fn it_106_scope_under_excludes_partial_tie_ambiguous_topic_session()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it106parent" );
  let anchor = parent.join( "it106anc" );
  // Two real siblings of `anchor`, colliding with EACH OTHER at their own
  // standalone encoding (hyphen vs dot both normalize to `-`) — same
  // "definitively-not-related" collision shape IT-86 uses for its decoy
  // pair — but here NEITHER gets a real child; a synthetic topic suffix
  // is layered on top of decoy1's own key instead.
  let decoy1 = parent.join( "it106anc-foo" );
  let decoy2 = parent.join( "it106anc.foo" );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &decoy1 ).expect( "create decoy1 dir" );
  std::fs::create_dir_all( &decoy2 ).expect( "create decoy2 dir" );

  // Sanity: confirm decoy1/decoy2 collide via encode_component_piece
  // (test-setup self-check, not the defect itself).
  let enc_decoy1 = claude_storage_core::encode_path( &decoy1 ).expect( "encode decoy1" );
  let enc_decoy2 = claude_storage_core::encode_path( &decoy2 ).expect( "encode decoy2" );
  assert_eq!(
    enc_decoy1, enc_decoy2,
    "test setup sanity: it106anc-foo and it106anc.foo must encode identically; \
     got enc_decoy1={enc_decoy1}, enc_decoy2={enc_decoy2}"
  );

  // Ambiguous session key: decoy1's own real encoding plus a SYNTHETIC,
  // non-existent topic suffix — no real directory named "it106topic"
  // exists under decoy1 or decoy2, so recursion can never reach
  // `remaining.is_empty()` (Full) for either candidate; only a tied
  // Partial is reachable.
  let dir_name = format!( "{enc_decoy1}--it106topic" );

  common::write_path_project_session( &storage_root, &anchor, "session-it106-anchor", 2 );
  common::write_test_session( &storage_root, &dir_name, "session-it106-ambiguous-topic", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it106-anchor" ), "must include anchor itself; got:\n{s}" );
  assert!(
    !s.contains( "session-it106-ambiguous-topic" ),
    "must NOT contain session-it106-ambiguous-topic: its key resolves ambiguously between \
     it106anc-foo and it106anc.foo, TWO REAL SIBLINGS of anchor, NEITHER related to it — \
     collapsing this Partial-vs-Partial tie to their shared parent (it106parent, itself an \
     ancestor of anchor too) would wrongly satisfy anchor.starts_with(it106parent), \
     reintroducing exactly the shared-parent false-inclusion class Fix(BUG-518) \
     eliminated for the FULL-match arm; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant — Equal-Length Truncated Twin Siblings Resolve
// Independently (PASS-side control for the BUG-524 defer + BUG-523
// ranked-search machinery)
//
// Round 13 Dimension Adversary probe, committed as a PASS-side guard: two
// real sibling directories whose names are EXACTLY equal length and both
// extend a shorter hub's name past the 200-char truncation boundary, each
// with its OWN recorded session, must never cross-contaminate via
// `scope::relevant` — checked symmetrically in both directions, so the
// assertion holds regardless of `std::fs::read_dir`'s platform-unspecified
// enumeration order (whichever twin "wins" any length-based tie-break, at
// least one direction would observe a leak if one existed). The original
// adversarial hypothesis targeted BUG-516's tie-blind promotion loop;
// BUG-524 replaced that loop with an unconditional defer-to-parent backed
// by BUG-523's ranked subtree search, against which the shape resolves
// correctly — a refuted hypothesis, pinned here so the replacement
// machinery (including BUG-526's reworked Partial competition) cannot
// silently reintroduce order-dependent cross-contamination.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_107_scope_relevant_resolves_equal_length_truncated_twins_symmetrically()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it107parent" );
  let hub = parent.join( "it107hub" );
  let tail = "z".repeat( 220 );
  let twin_x = parent.join( format!( "it107hub-armX-{tail}" ) );
  let twin_y = parent.join( format!( "it107hub-armY-{tail}" ) );
  let target_x = twin_x.join( "leaf" );
  let target_y = twin_y.join( "leaf" );

  std::fs::create_dir_all( &hub ).expect( "create hub dir" );
  std::fs::create_dir_all( &target_x ).expect( "create target_x dir (implies twin_x)" );
  std::fs::create_dir_all( &target_y ).expect( "create target_y dir (implies twin_y)" );

  // Sanity: both twins must be real, distinct, independently exceed the
  // 200-char truncation boundary, and their OWN directory names must be
  // equal length (the true tie prerequisite — encode_component_piece never
  // truncates, so equal-length names guarantee equal-length pieces
  // regardless of encode_path's own outer hash-suffix digit count).
  let enc_twin_x = claude_storage_core::encode_path( &twin_x ).expect( "encode twin_x" );
  let enc_twin_y = claude_storage_core::encode_path( &twin_y ).expect( "encode twin_y" );
  assert!(
    enc_twin_x.len() > 200 && enc_twin_y.len() > 200,
    "test setup sanity: both twins must independently exceed 200 chars; \
     twin_x len={}, twin_y len={}", enc_twin_x.len(), enc_twin_y.len()
  );
  assert_ne!( enc_twin_x, enc_twin_y, "test setup sanity: twins must be genuinely distinct real projects" );
  assert_eq!(
    twin_x.file_name().unwrap().len(), twin_y.file_name().unwrap().len(),
    "test setup sanity: twin directory NAMES must be equal length (the true tie \
     prerequisite for encode_component_piece's own, non-truncating output)"
  );

  common::write_path_project_session( &storage_root, &twin_x, "session-it107-twinx", 2 );
  common::write_path_project_session( &storage_root, &twin_y, "session-it107-twiny", 2 );

  // Query 1: twin_y's session must not be "relevant" (an ancestor) to
  // target_x (twin_x's own child).
  let out1 = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", target_x.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out1, 0 );
  let s1 = common::stdout( &out1 );
  assert!(
    !s1.contains( "session-it107-twiny" ),
    "must NOT contain session-it107-twiny under scope::relevant(target_x): twin_y is a plain, \
     unrelated SIBLING of twin_x, never an ancestor of target_x; got:\n{s1}"
  );

  // Query 2: twin_x's session must not be "relevant" (an ancestor) to
  // target_y (twin_y's own child). Symmetric mirror of Query 1.
  let out2 = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::relevant" )
    .arg( format!( "path::{}", target_y.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out2, 0 );
  let s2 = common::stdout( &out2 );
  assert!(
    !s2.contains( "session-it107-twinx" ),
    "must NOT contain session-it107-twinx under scope::relevant(target_y): twin_x is a plain, \
     unrelated SIBLING of twin_y, never an ancestor of target_y; got:\n{s2}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Loose Root Self-Match Promoted a Surviving Ancestor to
// Full, Falsely EXCLUDING a Session That Belongs (BUG-527)
//
// Root Cause: `search_encoded_subtree`'s Fix(BUG-522) loose match treated
// ANY `target.starts_with("{encoded}--")` as "this real candidate is the
// session's project, with a synthetic topic suffix" — at EVERY level of
// the search, including the search ROOT. But the `--` boundary inside a
// TRUNCATED storage key is equally produced by the true (deleted)
// project's own special-leading component one level below the surviving
// real ancestor. With the session's project
// `T = <C>/.yit108<90 y>/goneit108<90 g>` deleted below surviving real
// ancestor `C`, `T`'s truncated encoding necessarily starts with
// `encode(C) + "--"`; `walk_fs` stalled at `Partial(C)` (the deleted
// `.yit108` cannot forward-match), the >200-char fallback searched `C`'s
// subtree, found nothing below `C`, then loose-matched `C` ITSELF and
// returned `Full(C)` — a confident, complete resolution that
// `matches_under`'s strict Full arm evaluates as EXCLUDE when the query
// anchor is the deleted intermediate `<C>/.yit108<...>`. The pre-BUG-522
// exact-only search found nothing there, falling back to `Partial(C)`,
// whose conservative `base_path.starts_with(&p)` disjunct correctly
// INCLUDED the session — so BUG-522's own fix introduced this false
// exclusion.
//
// Why Not Caught: every prior BUG-522/523/524 fixture keeps the query
// anchor REAL and places the session's project as a REAL (existing) deep
// directory — the loose match then fires on the genuinely-correct
// candidate. No prior fixture deletes BOTH the session's project AND the
// intermediate query anchor below a surviving special-boundary ancestor.
//
// Fix Applied: the loose self-match is suppressed at the search root only
// (`is_root`), where `walk_fs` has already verified that no real
// descendant consumes any more of the target; exact equality stays enabled
// at every level, and every proper-descendant level keeps the loose
// `--`-boundary match unchanged (IT-90 pins that side).
//
// Prevention: this fixture asserts the session IS included under the
// deleted intermediate anchor (its true project IS nested there), with
// discoverability (included under the surviving ancestor) and
// non-absorption (excluded under an unrelated sibling) controls run first
// so a claim failure cannot be explained away as a fixture artifact.
//
// Pitfall: do not remove the loose match entirely (that reintroduces
// BUG-522's own `matches_local` nested-descendant leak — see IT-90), and
// do not narrow the suffix pattern — a synthetic topic tag and an escaped
// special-leading component are stringwise identical by construction; only
// the walk's own stall point distinguishes them.
// ─────────────────────────────────────────────────────────────────────────────

/// Build the BUG-527 fixture. Returns (tempdir guard, `storage_root`,
/// real ancestor C, deleted intermediate anchor). The session for
/// `T = <C>/.yit108<90y>/goneit108<90g>` is recorded in storage; neither
/// the intermediate anchor nor T itself is created on the filesystem.
fn it108_deleted_anchor_fixture() -> ( TempDir, std::path::PathBuf, std::path::PathBuf, std::path::PathBuf )
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // Real surviving ancestor C; everything below it is "deleted" (never created).
  let real_ancestor = root.path().join( "it108parent" );
  std::fs::create_dir_all( &real_ancestor ).expect( "create real ancestor dir" );

  let y_component = format!( ".yit108{}", "y".repeat( 90 ) );
  let gone_component = format!( "goneit108{}", "g".repeat( 90 ) );
  let deleted_anchor = real_ancestor.join( &y_component );
  let session_project = deleted_anchor.join( &gone_component );

  // Sanity: the fixture's encoding must actually cross the 200-char
  // truncation boundary, and must carry the `encode(C) + "--"` loose-match
  // shape the claim depends on — fail loudly if the constants ever drift.
  let encoded_session = claude_storage_core::encode_path( &session_project )
    .expect( "encode session project path" );
  let encoded_ancestor = claude_storage_core::encode_path( &real_ancestor )
    .expect( "encode real ancestor path" );
  assert!(
    encoded_session.len() > 200,
    "fixture requires a truncated storage key (>200 chars); got {} chars: {encoded_session}",
    encoded_session.len()
  );
  assert!(
    encoded_session.starts_with( &format!( "{encoded_ancestor}--" ) ),
    "fixture requires encode(T) to start with encode(C) + '--' (special-leading .yit108 piece);\n\
     encode(C) = {encoded_ancestor}\nencode(T) = {encoded_session}"
  );

  common::write_path_project_session(
    &storage_root,
    &session_project,
    "session-it108-probe1",
    2,
  );

  ( root, storage_root, real_ancestor, deleted_anchor )
}

/// Run `.project.list scope::<scope> path::<anchor>` against the fixture's
/// storage and return stdout. Fails loudly on non-zero exit.
fn it108_query(
  root : &TempDir,
  storage_root : &std::path::Path,
  scope : &str,
  anchor : &std::path::Path,
) -> String
{
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( format!( "scope::{scope}" ) )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  common::stdout( &out )
}

/// Discoverability + non-absorption controls for the BUG-527 fixture: the
/// recorded session MUST be included under the real surviving ancestor C
/// (proving the project loads and is findable at all) and MUST NOT be
/// absorbed by an unrelated real sibling anchor. Run FIRST in both tests
/// so a claim failure cannot be explained away as a fixture/setup artifact.
fn it108_controls(
  root : &TempDir,
  storage_root : &std::path::Path,
  real_ancestor : &std::path::Path,
)
{
  let s = it108_query( root, storage_root, "under", real_ancestor );
  assert!(
    s.contains( "session-it108-probe1" ),
    "control: session must be INCLUDED under scope::under path::<real ancestor C> \
     (proves the session is discoverable at all); got:\n{s}"
  );

  let unrelated = root.path().join( "it108unrelated" );
  std::fs::create_dir_all( &unrelated ).expect( "create unrelated dir" );
  let s = it108_query( root, storage_root, "under", &unrelated );
  assert!(
    !s.contains( "session-it108-probe1" ),
    "negative control: session must be EXCLUDED under an unrelated anchor; got:\n{s}"
  );
}

#[ test ]
// bug_reproducer(BUG-527)
fn it_108_scope_under_includes_session_under_deleted_intermediate_anchor()
{
  let ( root, storage_root, real_ancestor, deleted_anchor ) = it108_deleted_anchor_fixture();
  it108_controls( &root, &storage_root, &real_ancestor );

  // The session must be INCLUDED under the deleted intermediate anchor —
  // its true project is genuinely nested there. A root-level loose
  // self-match would resolve Full(C) and the strict Full arm would exclude.
  let s = it108_query( &root, &storage_root, "under", &deleted_anchor );
  assert!(
    s.contains( "session-it108-probe1" ),
    "session for deleted project <C>/.yit108/goneit108 must be INCLUDED under \
     scope::under path::<C>/.yit108 (its true project IS nested under the anchor); \
     exclusion here means search_encoded_subtree's BUG-522 loose match promoted the \
     shallow surviving ancestor C to a confident Full(C), stripping the Partial arm's \
     conservative-include disjunct; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::around — Same Deleted-Intermediate-Anchor Inclusion (BUG-527,
// under ∪ relevant direction)
//
// Root Cause: see IT-108 — the same loose root self-match false exclusion,
// queried through `scope::around` (under ∪ relevant); the under-arm
// exclusion propagated.
//
// Why Not Caught: see IT-108 — prior fixtures never delete both the
// session's project and the intermediate query anchor below a surviving
// special-boundary ancestor.
//
// Fix Applied: see IT-108 — root-level suppression of the loose
// `--`-boundary self-match.
//
// Prevention: this test pins the `around` entry point specifically, since
// `scope::around`'s union means a regression in EITHER arm's handling of
// the deleted-anchor shape is observable here.
//
// Pitfall: see IT-108 — only the walk's own stall point distinguishes a
// synthetic topic tag from an escaped special-leading component.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-527)
fn it_109_scope_around_includes_session_under_deleted_intermediate_anchor()
{
  let ( root, storage_root, real_ancestor, deleted_anchor ) = it108_deleted_anchor_fixture();
  it108_controls( &root, &storage_root, &real_ancestor );

  // Same claim via scope::around: around = under || relevant; the
  // under-arm exclusion would propagate.
  let s = it108_query( &root, &storage_root, "around", &deleted_anchor );
  assert!(
    s.contains( "session-it108-probe1" ),
    "session must be INCLUDED under scope::around anchored at the \
     deleted intermediate path (under-arm); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Tied Truncated Extension Siblings Resolve Independently
// (PASS-side control for the BUG-524 defer + BUG-523 ranked search)
//
// Round 13 Fresh Challenger guard, committed as a PASS-side pin: two REAL,
// equal-length sibling directories whose names both extend a shorter
// bait's name past the 200-char truncation boundary
// (`it110anc` vs `it110anc-A-<200 z>` vs `it110anc-B-<200 z>`), each with
// its OWN recorded session, must resolve independently — each sibling's
// session included under its own anchor, excluded under the other
// sibling's anchor, BOTH excluded under the bait anchor (the bait is not
// their ancestor), and both included under the shared parent. IT-102's
// tied decoys are 40 chars and non-truncated; IT-80/81 use a single
// extension sibling — no other committed test covers the equal-length
// TRUNCATED tie shape the BUG-524 defer + BUG-523 ranked subtree search
// (and BUG-526's reworked Partial competition, which inherits both)
// resolve together.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_110_scope_under_resolves_tied_truncated_extension_siblings_independently()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it110parent" );
  let bait = parent.join( "it110anc" );
  let sib_a = parent.join( format!( "it110anc-A-{}", "z".repeat( 200 ) ) );
  let sib_b = parent.join( format!( "it110anc-B-{}", "z".repeat( 200 ) ) );

  std::fs::create_dir_all( &bait ).expect( "create bait dir" );
  std::fs::create_dir_all( &sib_a ).expect( "create sibling A dir" );
  std::fs::create_dir_all( &sib_b ).expect( "create sibling B dir" );

  // Sanity: both siblings must be independently truncated (>200) and
  // diverge INSIDE the 200-char body (at the A/B position) so each
  // sibling's truncated key is distinct — a genuine tie shape. Total
  // encoded lengths are NOT compared: the `-<djb2-hash>` suffix is
  // variable-width hex (`-{hash:x}`, claude_storage_core/src/path.rs), so
  // a dropped leading zero nibble legitimately makes the totals differ by
  // one depending on the random tempdir name.
  let encoded_a = claude_storage_core::encode_path( &sib_a ).expect( "encode sibling A" );
  let encoded_b = claude_storage_core::encode_path( &sib_b ).expect( "encode sibling B" );
  assert!(
    encoded_a.len() > 200 && encoded_b.len() > 200,
    "fixture requires both siblings truncated; got {} and {}",
    encoded_a.len(),
    encoded_b.len()
  );
  let divergence = encoded_a.bytes().zip( encoded_b.bytes() ).position( | ( a, b ) | a != b );
  assert!(
    divergence.is_some_and( | i | i < 200 ),
    "fixture requires sibling encodings to diverge inside the 200-char body (tie shape)"
  );

  common::write_path_project_session( &storage_root, &sib_a, "session-it110-siba", 2 );
  common::write_path_project_session( &storage_root, &sib_b, "session-it110-sibb", 2 );

  // Assertion 1: sibling A's own anchor — self included, sibling B excluded.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", sib_a.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it110-siba" ),
    "sibling A's own session must be included under its own anchor; got:\n{s}"
  );
  assert!(
    !s.contains( "session-it110-sibb" ),
    "sibling B's session must NOT leak into sibling A's anchor; got:\n{s}"
  );

  // Assertion 2: sibling B's own anchor — self included, sibling A excluded.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", sib_b.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it110-sibb" ),
    "sibling B's own session must be included under its own anchor; got:\n{s}"
  );
  assert!(
    !s.contains( "session-it110-siba" ),
    "sibling A's session must NOT leak into sibling B's anchor; got:\n{s}"
  );

  // Assertion 3: the bait anchor (NOT an ancestor of either sibling) —
  // both sessions excluded. This is the BUG-516 leak shape guarded by the
  // BUG-524 defer + BUG-523 ranked search: walk_fs defers at the parent
  // level, search_encoded_subtree resolves each session's true sibling,
  // and the strict starts_with(bait) check must reject both.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", bait.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.contains( "session-it110-siba" ) && !s.contains( "session-it110-sibb" ),
    "neither sibling's session may leak under the bait anchor (not their ancestor); got:\n{s}"
  );

  // Assertion 4: the shared parent anchor — both included.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", parent.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it110-siba" ) && s.contains( "session-it110-sibb" ),
    "both siblings' sessions must be included under the shared parent anchor; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Genuine Partial-vs-Partial Tie Under-Reports Its Own
// Verified Consumed Length as 0, Letting an Unrelated Shallower Collision
// Sibling Outrank the Deeper, Correctly-Resolved Tied Set (BUG-528)
//
// Root Cause: `walk_fs`'s final tie arm returned
// `(FsDecodeOutcome::AmbiguousPartial(best_candidates), 0)` whenever 2+ real
// candidates tied at the same maximal consumed length — Fix(BUG-526)'s own
// design. The parent level's per-child loop (the `AmbiguousPartial(inner)`
// arm's `consider_partial` call) then credited every tied candidate with
// only `piece.len() + 0` when competing one level up, discarding however
// many bytes were verifiably consumed INSIDE the child's own recursion
// before the tie was detected. BUG-526 conflated two distinct kinds of
// ambiguity: WHICH tied candidate eventually wins is genuinely unresolved,
// but HOW MANY bytes every tied candidate consumed is NOT — by
// construction, every entry collected into `best_candidates` tied at
// exactly `best_consumed` bytes. Crediting 0 let an unrelated, shallower
// real sibling whose piece merely happens to prefix-match the target by
// coincidence (not because it is genuinely part of the resolution) win the
// parent-level `consider_partial` competition purely because ANY nonzero
// credit outranks a hardcoded 0, even when the tied subtree's own real,
// undisputed depth was far greater.
//
// Why Not Caught: IT-106 and IT-110 (BUG-526's own regression tests) both
// resolve their tie at the TOP level of the relevant recursion — nothing
// shallower ever competes against the tied set's credit, so a 0-vs-nonzero
// discrepancy never surfaces. This fixture nests the tie one level deeper
// (under a parent `p`) with a SEPARATE, unrelated real sibling (`px`) one
// level shallower whose name coincidentally lossy-collides with the tied
// candidates' own encoded prefix — the shape needed to expose that a tied
// subtree's credit is compared against a sibling's credit at all.
//
// Fix Applied: `walk_fs`'s tie arm now reports the tie's own verified
// `best_consumed` value instead of a hardcoded 0 — every tied candidate, by
// definition, consumed that many bytes; only the winning PATH's identity
// (carried in `AmbiguousPartial`'s own `Vec<PathBuf>`) remains ambiguous.
//
// Prevention: this fixture places the genuine tie ONE LEVEL BELOW an
// unrelated, coincidentally-colliding sibling specifically so the tied
// set's credit must compete upward through `consider_partial` — a tie
// fixture that resolves at the search's own top level (like IT-106/IT-110)
// can never catch a credit-accounting regression in that upward
// competition.
//
// Pitfall: do not revert to crediting 0 on this arm — the ambiguity it
// exists to preserve is the winning candidate's PATH identity, never its
// consumed byte count; those are independent quantities and only one of
// them is actually unresolved by a tie.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-528)
fn it_111_scope_under_includes_true_project_despite_zero_credited_partial_tie()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let p_dir = root.path().join( "it111p" );
  let px = root.path().join( "it111p_it111x" );
  let sib1 = p_dir.join( "it111x-foo" );
  let sib2 = p_dir.join( "it111x.foo" );
  let deleted_anchor = sib1.join( format!( "it111y{}", "y".repeat( 90 ) ) );
  let session_project = deleted_anchor.join( format!( "it111gone{}", "g".repeat( 90 ) ) );

  std::fs::create_dir_all( &sib1 ).expect( "create sibling 1 dir" );
  std::fs::create_dir_all( &sib2 ).expect( "create sibling 2 dir" );
  std::fs::create_dir_all( &px ).expect( "create collision sibling dir" );

  let enc1 = claude_storage_core::encode_path( &sib1 ).expect( "encode sibling 1" );
  let enc2 = claude_storage_core::encode_path( &sib2 ).expect( "encode sibling 2" );
  assert_eq!( enc1, enc2, "fixture sanity: the two siblings must encode identically (collision)" );

  let enc_t = claude_storage_core::encode_path( &session_project ).expect( "encode session project" );
  assert!( enc_t.len() > 200, "fixture sanity: session key must be truncated; got {}", enc_t.len() );
  let enc_px = claude_storage_core::encode_path( &px ).expect( "encode collision sibling" );
  assert!(
    enc_t.starts_with( &enc_px ),
    "fixture sanity: px's encoding must prefix-match the session key (lossy-collision forward match)"
  );
  // The deleted intermediate is NORMAL-leading — no "--" boundary after
  // enc(sib1), so the rescue's loose match (BUG-522/527) can never fire in
  // this fixture; isolates the credit accounting from that separate gap.
  assert!(
    !enc_t.starts_with( &format!( "{enc1}--" ) ),
    "fixture sanity: enc(T) must NOT have a '--' boundary after enc(sib1)"
  );

  common::write_path_project_session( &storage_root, &session_project, "session-it111-probe", 2 );

  // Discoverability control: included under the tempdir root.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", root.path().display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it111-probe" ),
    "control: session must be discoverable under the tempdir root; got:\n{s}"
  );

  // Claim 1: INCLUDED under p (the true project's real grandparent).
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", p_dir.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it111-probe" ),
    "session must be INCLUDED under scope::under path::<p> — its true project \
     p/it111x-foo/it111y<90>/it111gone<90> IS under p; exclusion means the genuine tie's \
     verified deeper consumption was under-credited, letting the shallower collision \
     sibling px outrank the deeper tied set; got:\n{s}"
  );

  // Claim 2: INCLUDED under the deleted intermediate anchor.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", deleted_anchor.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it111-probe" ),
    "session must be INCLUDED under the deleted anchor p/it111x-foo/it111y<90> — its true \
     project IS nested there; got:\n{s}"
  );

  // Claim 3: EXCLUDED under px (an unrelated collision sibling).
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", px.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.contains( "session-it111-probe" ),
    "session must be EXCLUDED under scope::under path::<px> — its true project is NOT under \
     px (px = it111p_it111x is an unrelated sibling of p whose name merely collides with the \
     p/it111x-foo chain's encoding). Inclusion means the under-credited tie accounting \
     anchored the decode at px instead of the deeper verified tied set; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — A Long Synthetic Topic Tag Re-Arms the Truncation-Ambiguity
// Defer on an Otherwise SHORT, UNTRUNCATED Winning Candidate, Falsely
// Including an Unrelated Sibling's Deleted Descendant (BUG-529)
//
// Root Cause: `walk_fs`'s truncation-ambiguity defer check (guarding against
// genuine truncation-induced ambiguity whenever `total_len >= 200`) keyed on
// the WINNING candidate's own verified depth
// (`consumed_so_far + winning_piece.len() >= 199`) rather than on whether a
// COMPETING candidate's own piece could plausibly have been truncated. That
// signal cannot distinguish "the stored key is long because encode_path's
// own 200-char truncation cut the real path short" from "the stored key is
// long purely because a synthetic topic tag (Fix(BUG-512)'s mechanism,
// appended AFTER encode_path already ran) rides on an otherwise short,
// genuinely complete encoding" — in both cases the winning candidate is
// equally shallow.
//
// Why Not Caught: prior probes (IT-75) used a topic tag short enough to
// keep the untruncated key's total length under 200, so the defer path was
// never exercised for a genuinely-complete-but-long-KEYED session at all;
// only a topic tag long enough on its own to cross 200 — independent of any
// real truncation — exposes that `total_len >= 200` alone is the wrong
// signal.
//
// Fix Applied: replaced the defer check with one keyed on whether a
// COMPETING (non-winning) candidate's own on-disk piece agrees with
// `remaining` itself out to the FIXED 199-char real-content boundary (via
// the pre-existing `common_prefix_len` helper) — not the winning candidate's
// depth, and not a `starts_with(winning_piece)` textual relationship.
//
// Prevention: any future defer-boundary fixture must isolate "long via
// topic tag" from "long via real truncation" as two independent axes —
// pairing a long-topic short-real-path case (this test) against the
// extension-sibling truncation case (IT-80/81/83/IT-110) is what exposed
// that a signal satisfying one shape but not the other was needed.
//
// Pitfall: do not key the defer on the winning candidate's own depth, nor on
// `competing_piece.starts_with(winning_piece)` — neither can distinguish
// this fixture's shape from the genuine-truncation shape, since the winning
// candidate is equally short/shallow in both; only a direct
// `remaining`-agreement check on the COMPETING candidate is precise enough.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-529)
fn it_112_scope_under_excludes_long_topic_ghost_despite_verified_conflicting_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent  = root.path().join( "it112parent" );
  let anchor  = parent.join( "it112main" );
  let sibling = parent.join( "it112main-extra" );
  let ghost   = sibling.join( "it112ghost" );
  let decoy   = parent.join( format!( "it112main-extra{}", "x".repeat( 190 ) ) );

  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  std::fs::create_dir_all( &sibling ).expect( "create sibling dir" );
  std::fs::create_dir_all( &decoy ).expect( "create decoy dir" );
  // ghost deliberately NOT created (deleted-project shape).

  let ghost_encoded = claude_storage_core::encode_path( &ghost ).expect( "encode ghost path" );
  let ghost_short_topic = format!( "{ghost_encoded}--st" );
  let ghost_long_topic  = format!( "{ghost_encoded}--{}", "t".repeat( 180 ) );

  assert!(
    ghost_short_topic.len() < 200,
    "fixture sanity: short-topic key must stay < 200 chars; got {}",
    ghost_short_topic.len()
  );
  assert!(
    ghost_long_topic.len() > 200,
    "fixture sanity: long-topic key must exceed 200 chars; got {}",
    ghost_long_topic.len()
  );
  let decoy_encoded = claude_storage_core::encode_path( &decoy ).expect( "encode decoy path" );
  assert!(
    decoy_encoded.len() > 200,
    "fixture sanity: decoy's own encoding must be truncated; got {}",
    decoy_encoded.len()
  );

  common::write_path_project_session( &storage_root, &anchor, "session-it112-anchor", 2 );
  common::write_test_session( &storage_root, &ghost_short_topic, "session-it112-ghost-short", 2 );
  common::write_test_session( &storage_root, &ghost_long_topic, "session-it112-ghost-long", 2 );
  common::write_path_project_session( &storage_root, &decoy, "session-it112-decoy", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", anchor.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );

  assert!( s.contains( "session-it112-anchor" ), "control: anchor's own session included; got:\n{s}" );
  assert!(
    !s.contains( "session-it112-ghost-short" ),
    "control: SHORT-topic ghost must be excluded (isolates the long topic as the sole \
     trigger); got:\n{s}"
  );
  assert!(
    !s.contains( "session-it112-decoy" ),
    "control: decoy's own session must be excluded on its own merits; got:\n{s}"
  );
  assert!(
    !s.contains( "session-it112-ghost-long" ),
    "GROUND TRUTH: the long-topic ghost session must be EXCLUDED — its true project \
     (parent/it112main-extra/it112ghost) is not under the anchor, and walk_fs VERIFIED the \
     conflicting sibling it112main-extra. A defective defer re-armed by the long synthetic \
     topic must not discard that verified conflict; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Same Defective Defer (BUG-529), Observed Through Its Other
// Consequence: Retreating the Search Anchor Falsely EXCLUDES a Session Under
// a Deleted Intermediate Anchor
//
// Root Cause: identical defective signal to BUG-529 (it_112) — when the
// defer wrongly fires here, it discards the correctly-verified
// `Partial(surviving-ancestor)` result and retreats the search anchor UP to
// its parent, one level above the point `search_encoded_subtree`'s own
// root-level loose-match suppression (BUG-527) actually protects —
// re-exposing the surviving ancestor's own loose `--`-boundary match as a
// NON-ROOT check inside the rescue.
//
// Why Not Caught: BUG-527's own regression tests (IT-108/109) never
// exercised a fixture where the original `Partial` anchor could itself be
// discarded and replaced with a shallower substitute by a SEPARATE, earlier
// mechanism (the defer) — they assumed the anchor handed to the rescue is
// exactly where `walk_fs` stalled, never a retreated stand-in.
//
// Fix Applied: the SAME corrected `common_prefix_len`-based defer check
// (BUG-529) that stops the false fire in it_112 also stops it here — once
// the defer no longer wrongly retreats the anchor, the rescue starts
// exactly at the verified surviving ancestor, where BUG-527's root-level
// suppression already applies correctly. See it_114 for the no-decoy
// control isolating the decoy (via the defer) as the sole trigger.
//
// Prevention: pair every defer-boundary fixture with a check that the
// search anchor handed downstream is the DEEPEST verified `Partial`, never a
// retreated shallower substitute — a decoy sibling long enough to satisfy
// the defective defer signal is the shape that exposes an incorrect
// retreat.
//
// Pitfall: do not treat this as a bug distinct from BUG-529 requiring its
// own fix — it is the identical defective signal, observed through its
// OTHER consequence (false-exclude via anchor retreat, rather than
// false-include via the conservative `Partial` fallback in it_112).
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-529)
fn it_113_scope_under_includes_session_under_deleted_anchor_despite_long_decoy_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it113parent" );
  let s_ancestor = parent.join( "it113s" );
  let decoy  = parent.join( format!( "it113s{}", "x".repeat( 190 ) ) );
  let deleted_anchor = s_ancestor.join( format!( ".it113y{}", "y".repeat( 90 ) ) );
  let session_project = deleted_anchor.join( format!( "it113gone{}", "g".repeat( 90 ) ) );

  std::fs::create_dir_all( &s_ancestor ).expect( "create surviving ancestor dir" );
  std::fs::create_dir_all( &decoy ).expect( "create decoy dir" );
  // deleted_anchor and session_project deliberately NOT created.

  let enc_s = claude_storage_core::encode_path( &s_ancestor ).expect( "encode surviving ancestor" );
  let enc_t = claude_storage_core::encode_path( &session_project ).expect( "encode session project" );
  let enc_a = claude_storage_core::encode_path( &deleted_anchor ).expect( "encode deleted anchor" );
  assert!( enc_t.len() > 200, "fixture sanity: session key must be truncated; got {}", enc_t.len() );
  assert!(
    enc_t.starts_with( &format!( "{enc_s}--" ) ),
    "fixture sanity: enc(T) must start with enc(s) + '--' (special-leading deleted component);\n\
     enc(s) = {enc_s}\nenc(T) = {enc_t}"
  );
  assert!( enc_a.len() <= 200, "fixture sanity: deleted anchor's own encoding must stay untruncated; got {}", enc_a.len() );

  common::write_path_project_session( &storage_root, &session_project, "session-it113-probe", 2 );

  // Discoverability control: included under the real surviving ancestor.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", s_ancestor.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it113-probe" ),
    "control: session must be INCLUDED under scope::under path::<surviving ancestor s>; got:\n{s}"
  );

  // Non-absorption control: excluded under an unrelated real anchor.
  let unrelated = root.path().join( "it113unrelated" );
  std::fs::create_dir_all( &unrelated ).expect( "create unrelated dir" );
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", unrelated.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    !s.contains( "session-it113-probe" ),
    "control: session must be EXCLUDED under an unrelated anchor; got:\n{s}"
  );

  // The claim: INCLUDED under the deleted intermediate anchor.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", deleted_anchor.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it113-probe" ),
    "GROUND TRUTH: session for deleted <s>/.it113y<90>/it113gone<90> must be INCLUDED under \
     scope::under path::<s>/.it113y<90> — its true project IS nested under the deleted anchor. \
     Exclusion means the defective defer retreated the search anchor above the surviving \
     ancestor s, re-arming the loose '--' self-match at a NON-ROOT level; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — No-Decoy Control for it_113: Without a Long Decoy Sibling,
// the Defer Never Fires, the Rescue Stays Anchored at the Surviving
// Ancestor, and the Session Is Correctly Included
//
// Identical fixture to it_113 WITHOUT the long decoy sibling — isolates the
// decoy (via the defer) as the SOLE trigger of it_113's exclusion. Not a
// `bug_reproducer` itself: this fixture never exercised the defective defer
// even pre-fix, since nothing in it is long enough to satisfy the check.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_114_scope_under_includes_session_under_deleted_anchor_without_decoy()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it114parent" );
  let s_ancestor = parent.join( "it114s" );
  let deleted_anchor = s_ancestor.join( format!( ".it114y{}", "y".repeat( 90 ) ) );
  let session_project = deleted_anchor.join( format!( "it114gone{}", "g".repeat( 90 ) ) );

  std::fs::create_dir_all( &s_ancestor ).expect( "create surviving ancestor dir" );

  let enc_t = claude_storage_core::encode_path( &session_project ).expect( "encode session project" );
  assert!( enc_t.len() > 200, "fixture sanity: session key must be truncated; got {}", enc_t.len() );

  common::write_path_project_session( &storage_root, &session_project, "session-it114-probe", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", deleted_anchor.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it114-probe" ),
    "control (no decoy): session must be INCLUDED under the deleted intermediate anchor \
     (BUG-527's root suppression intact when no defer fires); got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Tied-Candidate Rescue Correctly Includes a Session Under a
// Deleted Anchor Nested Below One of Two Real, Byte-Identically-Encoded
// Siblings (BUG-530)
//
// Root Cause: `search_encoded_subtree_tied`'s rescue (for `decode_path_via_fs`'s
// `AmbiguousPartial` arm) originally suppressed the loose `--`-boundary
// self-match ONLY at the search's own root — mirroring
// `search_encoded_subtree`'s single-candidate design (BUG-527) one level too
// shallow for the tied case. The tied case's search root is the candidates'
// COMMON ANCESTOR, one level ABOVE where `walk_fs` actually stalled
// independently at EACH tied candidate — so the loose match stayed live at
// the candidates themselves (a non-root level under this recursion),
// manufacturing an overconfident `AmbiguousFull` out of a deleted deep
// descendant's own special-leading component.
//
// Why Not Caught: BUG-527's own regression tests (IT-108/109) exercise only
// the SINGLE-candidate `Partial` rescue, where root-only suppression is
// already correct; no prior fixture drove the `AmbiguousPartial`/tied
// rescue path with a deleted descendant nested under one of 2+ tied
// siblings specifically.
//
// Fix Applied: replaced the single root-level `bool` with a
// `stall_points: &[PathBuf]` set threaded through
// `search_encoded_subtree_inner`, suppressing the loose match at every point
// `walk_fs` actually stalled — the tied candidates themselves, for
// `search_encoded_subtree_tied`.
//
// Prevention: any future subtree-rescue fixture covering the tied/
// `AmbiguousPartial` path must nest the deleted target under ONE SPECIFIC
// member of a tied sibling set (not the set's shared ancestor), to confirm
// suppression reaches the actual stall points rather than only the
// shallower root.
//
// Pitfall: do not suppress the loose match only at the tied candidates'
// common ancestor while leaving the candidates themselves live (or vice
// versa) — this fixture's tied siblings collide via a TRAILING suffix
// difference, so their shared ancestor's own loose match was never at risk
// here; see it_96 for the companion fixture where the ancestor's OWN
// suppression is ALSO required (tied siblings colliding via a
// special-LEADING-character escape instead).
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-530)
fn it_115_scope_under_includes_session_under_deleted_anchor_below_tied_sibling()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let parent = root.path().join( "it115parent" );
  let sib1 = parent.join( "it115x-foo" );
  let sib2 = parent.join( "it115x.foo" );
  let deleted_anchor = sib1.join( format!( ".it115y{}", "y".repeat( 90 ) ) );
  let session_project = deleted_anchor.join( format!( "it115gone{}", "g".repeat( 90 ) ) );

  std::fs::create_dir_all( &sib1 ).expect( "create sibling 1 dir" );
  std::fs::create_dir_all( &sib2 ).expect( "create sibling 2 dir" );

  let enc1 = claude_storage_core::encode_path( &sib1 ).expect( "encode sibling 1" );
  let enc2 = claude_storage_core::encode_path( &sib2 ).expect( "encode sibling 2" );
  assert_eq!( enc1, enc2, "fixture sanity: the two siblings must encode identically (collision)" );

  let enc_t = claude_storage_core::encode_path( &session_project ).expect( "encode session project" );
  assert!( enc_t.len() > 200, "fixture sanity: session key must be truncated; got {}", enc_t.len() );
  assert!(
    enc_t.starts_with( &format!( "{enc1}--" ) ),
    "fixture sanity: enc(T) must start with enc(sib1) + '--' (special-leading deleted component)"
  );

  common::write_path_project_session( &storage_root, &session_project, "session-it115-probe", 2 );

  // Discoverability control: included under sibling 1 (real).
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", sib1.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it115-probe" ),
    "control: session must be INCLUDED under scope::under path::<sib1> (AmbiguousFull \
     per-candidate starts_with(sib1) holds for sib1 itself); got:\n{s}"
  );

  // The claim: INCLUDED under the deleted intermediate anchor.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", deleted_anchor.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!(
    s.contains( "session-it115-probe" ),
    "GROUND TRUTH: session must be INCLUDED under scope::under path::<sib1>/.it115y<90> — \
     under the sib1-origin hypothesis its true project IS nested under the deleted anchor, and \
     conservative include-any semantics over the tied set require inclusion; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::relevant / scope::around — A Non-UTF-8 Storage Project Directory
// Name Never Panics a Scoped Query (Verified Clean, No Fix Required)
//
// Hypothesis investigated: a non-UTF-8 storage project directory name
// degrades to `""` at `project_matches`'s `.unwrap_or( "" )` (scope.rs),
// `matches_relevant`'s `is_relevant_encoded( "", eb )` gate passes trivially
// (every absolute-path encoding starts with `-`, so `eb.starts_with(
// "{candidate}-" )` holds for candidate `""`), and `decode_path_via_fs( "" )`
// slices `&encoded[ 1.. ]` on an empty string -> panic ("byte index 1 is out
// of bounds"). Verified NOT to reproduce: `scope::relevant` and
// `scope::around` both exit 0 with no panic for a stray non-UTF-8 project
// directory — `scope::under` is included as a no-panic control (its
// `"{eb}-"` gate rejects `""` before any decode is attempted).
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_116_scope_relevant_and_around_never_panic_on_non_utf8_project_dir()
{
  use std::os::unix::ffi::OsStrExt as _;

  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anchor = root.path().join( "it116anchor" );
  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );
  common::write_path_project_session( &storage_root, &anchor, "session-it116-anchor", 2 );

  // Stray non-UTF-8 project directory (Unix filenames are arbitrary bytes).
  let bad_name = std::ffi::OsStr::from_bytes( b"it116-bad-\xFF-dir" );
  let bad_dir = storage_root.join( "projects" ).join( bad_name );
  std::fs::create_dir_all( &bad_dir ).expect( "create non-UTF-8 project dir" );
  std::fs::write( bad_dir.join( "session-it116-bad.jsonl" ), "" ).expect( "write dummy session file" );

  for scope in [ "relevant", "around", "under" ]
  {
    let out = common::clg_cmd()
      .env( "HOME", root.path().to_str().unwrap() )
      .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
      .arg( ".project.list" )
      .arg( format!( "scope::{scope}" ) )
      .arg( format!( "path::{}", anchor.display() ) )
      .output()
      .unwrap();
    assert_eq!(
      out.status.code().unwrap_or( -1 ),
      0,
      "GROUND TRUTH: scope::{scope} must exit 0 despite a non-UTF-8 storage dir name — \
       the directory simply cannot match any path-based scope; stderr: {}",
      common::stderr( &out )
    );
    assert!(
      !common::stderr( &out ).contains( "byte index 1 is out of bounds" ),
      "scope::{scope} panicked with the predicted empty-slice panic; stderr: {}",
      common::stderr( &out )
    );
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::local / scope::under — Tied-Candidate Rescue Correctly Resolves an
// Asymmetric-Depth Candidate Reached Through a Real Intermediate Directory
// (BUG-531; found by MAAV Round 15 Primary)
//
// Root Cause: `search_encoded_subtree_tied`'s `stall_points` set (scope.rs)
// only ever covered the tied candidates themselves plus their common
// ancestor — never the REAL intermediate directories strictly between them.
// When one tied candidate sits at a DEEPER level than its sibling relative
// to their common ancestor (reached via a real intermediate directory on the
// way down), that intermediate directory's own encoding is, by construction,
// a literal prefix of the deeper candidate's own encoding — so its loose
// `--`-boundary self-match stayed live, reproducing the exact false-
// promotion shape BUG-527/BUG-530 fixed for actual stall points, one level
// shallower, at a non-stall-point neither fix's `stall_points` set covered.
//
// Why Not Caught: BUG-527/BUG-530's own regression tests (IT-108/109/115)
// all construct tied candidates at SYMMETRIC depth relative to their common
// ancestor — each a single direct hop away. None constructs an ASYMMETRIC-
// depth tie where one candidate is reached through a real intermediate
// directory strictly between the common ancestor and the candidate itself.
//
// Fix Applied: `search_encoded_subtree_tied` now walks each tied candidate's
// own ancestor chain up to the common base via repeated `.parent()`, adding
// every real intermediate directory encountered to `stall_points` — not just
// the candidates and the base endpoint.
//
// Prevention: any future stall-point set (single-candidate or tied) must
// include every real directory the incremental walk actually passes through
// on the way to each candidate, not merely its start and end points.
//
// Pitfall: `common_ancestor`'s own construction (repeated `.pop()` on a real
// `PathBuf`) guarantees each candidate is a genuine, component-wise
// descendant of the returned base — this is what lets the walk-up loop
// terminate via a plain `cur != base` check with no separate depth bound.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-531)
fn it_117_scope_local_and_under_include_tied_candidate_via_intermediate_directory()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let ancestor = root.path().join( "it117anc" );
  let mid      = ancestor.join( "b" );
  let cand_a   = mid.join( ".a" );
  let cand_b   = ancestor.join( "b__a" );

  std::fs::create_dir_all( &cand_a ).expect( "create cand_a (nested via intermediate 'mid')" );
  std::fs::create_dir_all( &cand_b ).expect( "create cand_b (direct sibling of 'mid')" );

  let enc_mid    = claude_storage_core::encode_path( &mid ).expect( "encode mid" );
  let enc_cand_a = claude_storage_core::encode_path( &cand_a ).expect( "encode cand_a" );
  let enc_cand_b = claude_storage_core::encode_path( &cand_b ).expect( "encode cand_b" );

  assert_eq!(
    enc_cand_a, enc_cand_b,
    "fixture sanity: cand_a (via mid) and cand_b (direct sibling) must encode identically \
     (the tied-candidate shape this test needs); got enc_cand_a={enc_cand_a}, enc_cand_b={enc_cand_b}"
  );
  assert!(
    enc_cand_a.starts_with( &format!( "{enc_mid}--" ) ),
    "fixture sanity: enc(cand_a) must extend enc(mid) with a '--' boundary; \
     enc_mid={enc_mid}, enc_cand_a={enc_cand_a}"
  );

  // dir_name = cand_a's own encoding + a synthetic topic tag long enough to
  // cross the 200-char rescue-gate boundary (mirrors IT-98/99's
  // `{encoded_anchor}--topic` convention).
  let dir_name = format!( "{enc_cand_a}--{}", "z".repeat( 200 ) );
  assert!(
    dir_name.len() > 200,
    "fixture sanity: dir_name must exceed 200 chars to trigger the tied-candidate rescue; got {}",
    dir_name.len()
  );

  common::write_test_session( &storage_root, &dir_name, "session-it117-probe", 2 );

  // CLAIM 1: session must be INCLUDED under scope::local path::<cand_a> --
  // dir_name IS exactly cand_a's own topic-tagged session. If the loose
  // `--`-boundary self-match spuriously fires at the unlisted intermediate
  // "mid" directory, decode_path_via_fs returns an overconfident Full(mid)
  // instead of Partial/AmbiguousPartial, and matches_local's strict
  // `p == base_path` check on Full then excludes it (mid != cand_a).
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::local" )
    .arg( format!( "path::{}", cand_a.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s1 = common::stdout( &out );
  assert!(
    s1.contains( "session-it117-probe" ),
    "CLAIM 1: session must be INCLUDED under scope::local path::<cand_a> -- dir_name is \
     cand_a's OWN topic-tagged session; got:\n{s1}"
  );

  // CLAIM 2 (confirmation): session must also be INCLUDED under
  // scope::under path::<cand_a> -- observed via matches_under's
  // `p.starts_with(base_path)` check instead of matches_local's equality
  // check. A false Full(mid) fails this too, since mid is an ANCESTOR of
  // cand_a (mid.starts_with(cand_a) is false).
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", cand_a.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s2 = common::stdout( &out );
  assert!(
    s2.contains( "session-it117-probe" ),
    "CLAIM 2: session must be INCLUDED under scope::under path::<cand_a> -- same false-Full(mid) \
     shape, observed via matches_under's ancestor-or-descendant check; got:\n{s2}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Tied-Candidate Rescue Correctly Scales to a Genuine 3-Way
// Encode Collision (Verified Clean, Extends IT-96/111/115's 2-Way Coverage)
//
// Hypothesis investigated: IT-96/111/115's own tied-candidate fixtures all
// construct exactly 2 colliding siblings. Does `search_encoded_subtree_tied`
// correctly generalize to a genuine 3-WAY collision (3 siblings encoding
// identically), with a deleted anchor + session nested under the THIRD
// member specifically? Verified NOT to reproduce a defect: the deleted
// session is correctly included when queried under its own real ancestor
// (the third tied sibling) — the arity-3 case is handled by the same
// candidate-set mechanism as arity-2, with no special-casing needed.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_118_scope_under_includes_session_under_deleted_anchor_below_three_way_tie()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anchor = root.path().join( "it118anc" );
  std::fs::create_dir_all( &anchor ).expect( "create anchor dir" );

  let tail = "a".repeat( 140 );
  let sib1 = anchor.join( format!( "!{tail}" ) );
  let sib2 = anchor.join( format!( "_{tail}" ) );
  let sib3 = anchor.join( format!( ".{tail}" ) );
  std::fs::create_dir_all( &sib1 ).expect( "create sib1" );
  std::fs::create_dir_all( &sib2 ).expect( "create sib2" );
  std::fs::create_dir_all( &sib3 ).expect( "create sib3" );

  let enc1 = claude_storage_core::encode_path( &sib1 ).expect( "encode sib1" );
  let enc2 = claude_storage_core::encode_path( &sib2 ).expect( "encode sib2" );
  let enc3 = claude_storage_core::encode_path( &sib3 ).expect( "encode sib3" );
  assert_eq!( enc1, enc2, "fixture sanity: sib1/sib2 must encode identically" );
  assert_eq!( enc2, enc3, "fixture sanity: sib2/sib3 must encode identically (genuine 3-way collision)" );
  assert!( enc1.len() < 200, "fixture sanity: siblings must stay untruncated; got {}", enc1.len() );

  // Deleted anchor + session nested under sib3 SPECIFICALLY (the third
  // member -- sib1/sib2 have nothing nested at all).
  let deleted_anchor = sib3.join( format!( "y{}", "y".repeat( 90 ) ) );
  let session_project = deleted_anchor.join( format!( "gone{}", "g".repeat( 90 ) ) );
  let enc_t = claude_storage_core::encode_path( &session_project ).expect( "encode session project" );
  assert!( enc_t.len() > 200, "fixture sanity: session key must be truncated; got {}", enc_t.len() );

  common::write_path_project_session( &storage_root, &session_project, "session-it118-probe", 2 );

  // Control: discoverable under sib3 itself (direct real ancestor).
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", sib3.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s_sib3 = common::stdout( &out );
  assert!(
    s_sib3.contains( "session-it118-probe" ),
    "control: session must be discoverable under sib3 (its real ancestor); got:\n{s_sib3}"
  );

  // The claim: discoverable under the deleted anchor nested below sib3.
  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", deleted_anchor.display() ) )
    .output()
    .unwrap();
  common::assert_exit( &out, 0 );
  let s_deleted = common::stdout( &out );
  assert!(
    s_deleted.contains( "session-it118-probe" ),
    "session must be INCLUDED under the deleted anchor nested below sib3 (one of a genuine \
     3-way tie) -- confirms the tied-rescue's stall_points set scales to arity 3; got:\n{s_deleted}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Tied-Candidate Rescue No Longer Silently Drops an
// Unresolved Sibling When It Finds a Real Descendant Through Only One Tied
// Candidate's Own Subtree (BUG-532; found by MAAV Round 15 Dimension
// Adversary)
//
// Root Cause: `decode_path_via_fs`'s `AmbiguousPartial(candidates)` arm
// (scope.rs) handed the whole common-ancestor subtree (covering every tied
// candidate's own descendants) to `search_encoded_subtree_tied`, then
// unconditionally REPLACED the original tied set with whatever
// `Full`/`AmbiguousFull` it found -- even when that find is reachable ONLY
// through ONE original candidate's own subtree, silently discarding every
// OTHER original candidate that was never actually proven unrelated, just
// structurally distinct from wherever the rescue happened to search.
//
// Why Not Caught: IT-96/111/115 (BUG-528/530's own coverage) all construct
// fixtures where the rescue finds NOTHING (`search_encoded_subtree_tied`
// returns `NotFound`), so the original tied set survives unchanged
// trivially. None constructs a fixture where the rescue DOES find something
// through only one tied candidate's own subtree while an equally-tied other
// candidate remains completely unexplored.
//
// Fix Applied: new `merge_tied_rescue_findings` helper (scope.rs) partitions
// the original tied candidates into covered (the rescue's found path(s) are
// nested under it) and uncovered; if every original candidate is covered,
// returns the rescue's `Full`/`AmbiguousFull` result unchanged (preserves
// IT-96's existing behavior); if any candidate is uncovered, merges it into
// the result as `AmbiguousPartial` (never `AmbiguousFull`) -- the uncovered
// candidate's own epistemic status is unchanged by an unrelated rescue
// elsewhere, and `AmbiguousPartial`'s per-candidate checks (`matches_local`/
// `matches_under`/`matches_relevant`) are already a strict superset of
// `AmbiguousFull`'s, so folding a Full-confidence found path into
// `AmbiguousPartial` loses nothing observable.
//
// Prevention: any candidate-set-narrowing rescue must partition by actual
// coverage before replacing a multi-candidate set -- never assume "the
// rescue found something better" implies "for every original candidate."
//
// Pitfall: this fixture's own first-draft `scope::local` sub-assertion was a
// false premise, caught via an independent diagnostic `scope::local` query
// at the REAL owning sibling -- `scope::local`'s own "exact anchor only,
// never a nested real child" contract (BUG-509) excludes a genuinely nested
// real descendant regardless of any tie, and must not be conflated with
// THIS bug's own tied-candidate-drop symptom, which is specific to
// `scope::under`/`scope::relevant`'s ancestor-or-descendant check.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
// bug_reproducer(BUG-532)
fn it_119_scope_under_preserves_unresolved_tied_sibling_after_one_sided_rescue()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anc = root.path().join( "it119anc" );
  let tail = "a".repeat( 140 );
  let sib1 = anc.join( format!( "!{tail}" ) ); // leaf -- nothing nested
  let sib2 = anc.join( format!( "_{tail}" ) ); // same encoding as sib1
  std::fs::create_dir_all( &sib1 ).expect( "create sib1" );

  // Real child of sib2 ONLY -- long enough that sib2's own escape piece plus
  // this child's own piece crosses the 200-char truncation boundary INSIDE
  // the child's own piece, so incremental matching cannot follow it -- only
  // the rescue's independent, freshly recomputed `encode_path()` can.
  let deep_name = format!( "d{}", "d".repeat( 100 ) );
  let deep = sib2.join( &deep_name );
  std::fs::create_dir_all( &deep ).expect( "create deep" );

  let enc1 = claude_storage_core::encode_path( &sib1 ).expect( "encode sib1" );
  let enc2 = claude_storage_core::encode_path( &sib2 ).expect( "encode sib2" );
  assert_eq!( enc1, enc2, "fixture sanity: sib1/sib2 must encode identically (escape collision)" );
  assert!( enc1.len() < 200, "fixture sanity: sib1/sib2 must stay untruncated; got {}", enc1.len() );

  let enc_deep = claude_storage_core::encode_path( &deep ).expect( "encode deep" );
  assert!( enc_deep.len() > 200, "fixture sanity: deep's own encoding must be truncated; got {}", enc_deep.len() );

  let naive_full_piece_of_deep = format!( "-{deep_name}" );
  assert!(
    !enc_deep.starts_with( &format!( "{enc2}{naive_full_piece_of_deep}" ) ),
    "fixture sanity: truncation must corrupt deep's own piece before it fully appears \
     (this is what makes the rescue -- not incremental matching -- the only way to discover \
     `deep`); if this fails, lengthen deep_name and retry"
  );

  // Loose (topic-boundary) session key: enc_deep + "--" + topic, mirroring
  // IT-96/IT-115's own topic-tag convention.
  let topic_tag = "z".repeat( 5 );
  let dir_name = format!( "{enc_deep}--{topic_tag}" );
  assert!( dir_name.len() > 200, "fixture sanity: full session key must exceed 200; got {}", dir_name.len() );
  assert!(
    dir_name.len() < 255,
    "fixture sanity: dir_name must stay under the OS filename limit to be creatable on disk; got {}",
    dir_name.len()
  );

  common::write_test_session( &storage_root, &dir_name, "session-it119-probe", 2 );

  let query = | scope : &str, base : &std::path::Path | -> String
  {
    let out = common::clg_cmd()
      .env( "HOME", root.path().to_str().unwrap() )
      .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
      .arg( ".project.list" )
      .arg( "detail::sessions" )
      .arg( format!( "scope::{scope}" ) )
      .arg( format!( "path::{}", base.display() ) )
      .output()
      .unwrap();
    common::assert_exit( &out, 0 );
    common::stdout( &out )
  };

  // Ground truth controls: discoverable under sib2 (deep's real parent) and
  // under deep itself (the truncation-hidden real candidate).
  let s_sib2 = query( "under", &sib2 );
  assert!( s_sib2.contains( "session-it119-probe" ), "control failed: must be discoverable under sib2; got:\n{s_sib2}" );
  let s_deep = query( "under", &deep );
  assert!( s_deep.contains( "session-it119-probe" ), "control failed: must be discoverable under deep itself; got:\n{s_deep}" );

  // THE CLAIM: sib1 is sib2's escape-collision twin, equally unresolved at
  // the walk_fs level -- a genuine tie, not an ordinary specificity win.
  // Nothing was ever found OR disproven under sib1. Per AmbiguousPartial's
  // documented conservative-include philosophy, a query at sib1 must still
  // include this session even though the rescue's own find sits entirely
  // under sib2's subtree.
  let s_sib1 = query( "under", &sib1 );
  assert!(
    s_sib1.contains( "session-it119-probe" ),
    "scope::under at sib1 -- the OTHER member of a genuine, still-unresolved encode-collision \
     tie with sib2 -- must INCLUDE a session whose rescue-found real project (`deep`) is \
     reachable only through sib2's own subtree; got:\n{s_sib1}"
  );

  // scope::local excludes at BOTH siblings -- `deep` is a real nested child
  // of sib2 (single-hyphen real-path continuation), never sib2's own anchor
  // session, so matches_local's `p == base_path` contract (BUG-509)
  // correctly excludes it at sib2, and therefore at sib1 too.
  let sib2_local_included = query( "local", &sib2 ).contains( "session-it119-probe" );
  let sib1_local_included = query( "local", &sib1 ).contains( "session-it119-probe" );
  assert!( !sib2_local_included, "sanity: scope::local at sib2 (the real owning sibling) must exclude a nested-child session (BUG-509)" );
  assert!( !sib1_local_included, "sanity: scope::local at sib1 must likewise exclude it -- same contract" );
}

// ─────────────────────────────────────────────────────────────────────────────
// encode_component_piece — Escape-Shaped and Normal/Trailing-Shaped Pieces
// Can Never Be Mutually Prefix-Compatible (Verified Clean, Structural
// Confirmation)
//
// Hypothesis investigated: is it possible for an escape-shaped encoded piece
// (leading `--`) and a normal/trailing-shaped piece (leading `-` followed by
// an alnum char) to be a prefix of one another, which would let a same-level
// candidate tie mix collision shapes? Verified NOT reachable: position 1
// (0-indexed) is a hard categorical fork -- `-` for escape shape, alnum for
// normal/trailing shape -- so the two can never share a common prefix beyond
// position 0, confirming this structurally rather than relying on inference
// alone.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_120_encode_component_piece_escape_and_normal_shapes_never_prefix_compatible()
{
  let escape_piece = claude_storage_core::encode_component_piece( "!foo", false );
  let normal_piece = claude_storage_core::encode_component_piece( "foo-bar", false );
  let trailing_piece_a = claude_storage_core::encode_component_piece( "abc-def", false );
  let trailing_piece_b = claude_storage_core::encode_component_piece( "abc.def", false );

  assert_eq!( trailing_piece_a, trailing_piece_b, "sanity: trailing-suffix collision must hold" );

  let escape_bytes : Vec< u8 > = escape_piece.bytes().collect();
  let normal_bytes : Vec< u8 > = normal_piece.bytes().collect();
  assert_eq!( escape_bytes[ 0 ], b'-' );
  assert_eq!( escape_bytes[ 1 ], b'-', "escape shape's own second char must be '-'" );
  assert_eq!( normal_bytes[ 0 ], b'-' );
  assert_ne!( normal_bytes[ 1 ], b'-', "normal/trailing shape's second char must NOT be '-'" );

  assert!(
    !escape_piece.starts_with( normal_piece.as_str() ) && !normal_piece.starts_with( escape_piece.as_str() ),
    "escape-shaped and normal-shaped pieces must never be mutually prefix-compatible \
     ({escape_piece:?} vs {normal_piece:?}) -- otherwise mixed-shape same-level ties would be \
     constructible"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Shallow-Ancestor Escape-Collision False Inclusion, Accepted
// Limitation, Broadened Trigger Condition (BUG-533 -- WON'T FIX, extends
// BUG-520)
//
// `docs/invariant/001_path_encoding.md` and IT-91/IT-92 (BUG-520) document
// the false-inclusion boundary as requiring the two siblings' shared real
// ancestor to itself be deep enough that its own pre-truncation encoding
// already exceeds 200 chars. `double_truncated_and_related` (scope.rs),
// however, only ever inspects the two full encoded strings' lengths and
// common prefix -- it has no notion of "how deep the real shared ancestor
// is" at all. This test confirms the trigger condition is broader than
// documented: a SHALLOW real ancestor (well under 200 chars) combined with a
// `/`-vs-literal-`-` lossy collision in the DIVERGING tail -- one sibling is
// a single real directory component joining N words with literal hyphens,
// the other is the SAME N words as N separate nested real directories --
// produces two encodings that are byte-identical for their entire
// pre-truncation length (not merely a shared 200-char prefix), diverging
// only in the trailing djb2-hash suffix (hashed over the differing REAL path
// strings). This reproduces BUG-520's documented symptom without a deep
// shared ancestor.
//
// Disposition (confirmed via a Tier 2 Dual-Role Self-Check against IT-91/92
// as precedent, MAAV Round 15 Fresh Challenger): NOT independently fixable.
// Any check strong enough to reject this false inclusion -- e.g. comparing a
// freshly-recomputed hash suffix for the query anchor against the stored
// key's own trailing bytes -- would apply equally to IT-91/92's own fixture
// (whose query anchor's encoding ALSO exceeds 200 chars there), silently
// reversing BUG-520's own already-accepted, deliberate won't-fix disposition
// without authorization to do so. The two root causes (sheer ancestor depth
// vs. a shallow ancestor plus an escape collision) produce the identical
// observable shape and are proven unclosable by the identical argument --
// see `double_truncated_and_related`'s own doc comment (scope.rs) and
// `docs/invariant/001_path_encoding.md` for the broadened, combined proof.
// This assertion pins the CURRENT, tolerated inclusion so any future change
// is deliberate, not silent -- see IT-91's own framing for the precedent.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_121_scope_under_shallow_ancestor_escape_collision_false_inclusion_accepted_limitation()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  // shared_ancestor: SHORT real directory -- deliberately the OPPOSITE of
  // IT-91's own fixture (which requires this to independently exceed 200
  // raw chars).
  let shared_ancestor = root.path().join( "it121anc" );
  std::fs::create_dir_all( &shared_ancestor ).expect( "create SHORT shared ancestor" );
  let encoded_shared_ancestor = claude_storage_core::encode_path( &shared_ancestor )
    .expect( "encode shared ancestor" );
  assert!(
    encoded_shared_ancestor.len() < 100,
    "test setup sanity: shared_ancestor's OWN encoding must be SHORT (opposite of IT-91's \
     deep-ancestor precondition); got len={}",
    encoded_shared_ancestor.len()
  );

  // 12 pseudo-word components, 20 alphanumeric chars each -- long enough
  // together to push the TAIL alone (not the ancestor) past 200 chars.
  let words : Vec< String > = ( 0..12_u8 )
    .map( | i | format!( "{}{}", ( b'a' + i ) as char, "x".repeat( 19 ) ) )
    .collect();

  // "alice" -- unrelated sibling under shared_ancestor, encoded as ONE real
  // path component joining all words with LITERAL hyphens. Deliberately NOT
  // created on disk, mirroring IT-91's own unmaterialized alice -- required
  // so the exhaustive `search_encoded_subtree` rescue cannot trivially
  // re-derive it via an exact `encode_path` re-match.
  let alice_tail = words.join( "-" );
  let alice_path = shared_ancestor.join( &alice_tail );

  // "bob" -- query anchor, a genuine sibling of alice under the SAME SHORT
  // shared_ancestor. Encodes the SAME words as SEPARATE nested real
  // directories (the `/`-vs-literal-`-` lossy collision). Created for real.
  let mut bob_path = shared_ancestor.clone();
  for w in &words { bob_path = bob_path.join( w ); }
  std::fs::create_dir_all( &bob_path ).expect( "create bob path" );

  let encoded_alice = claude_storage_core::encode_path( &alice_path ).expect( "encode alice" );
  let encoded_bob = claude_storage_core::encode_path( &bob_path ).expect( "encode bob" );

  assert!(
    encoded_alice.len() > 200 && encoded_bob.len() > 200,
    "test setup sanity: both sides must independently exceed 200 chars; alice len={}, bob len={}",
    encoded_alice.len(), encoded_bob.len()
  );
  assert!(
    !bob_path.starts_with( &alice_path ) && !alice_path.starts_with( &bob_path ),
    "test setup sanity: alice and bob must be genuine siblings, neither an ancestor nor \
     descendant of the other"
  );
  assert_eq!(
    encoded_alice[ ..200 ], encoded_bob[ ..200 ],
    "test setup sanity: alice and bob share a first-200-char body via the /-vs-literal-- lossy \
     collision in their DIVERGING tail, NOT via a deep shared ancestor (shared_ancestor's own \
     encoding is only {} chars); alice={encoded_alice}, bob={encoded_bob}",
    encoded_shared_ancestor.len()
  );
  assert_ne!(
    encoded_alice, encoded_bob,
    "test setup sanity: full keys must still differ (independent hash-of-real-path suffixes)"
  );

  common::write_path_project_session( &storage_root, &alice_path, "session-it121-alice-UNRELATED", 2 );
  common::write_path_project_session( &storage_root, &bob_path, "session-it121-bob-anchor", 2 );

  let out = common::clg_cmd()
    .env( "HOME", root.path().to_str().unwrap() )
    .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
    .arg( ".project.list" )
    .arg( "detail::sessions" )
    .arg( "scope::under" )
    .arg( format!( "path::{}", bob_path.display() ) )
    .output()
    .unwrap();

  common::assert_exit( &out, 0 );
  let s = common::stdout( &out );
  assert!( s.contains( "session-it121-bob-anchor" ), "must include bob (the anchor) itself; got:\n{s}" );
  assert!(
    s.contains( "session-it121-alice-UNRELATED" ),
    "ACCEPTED LIMITATION (BUG-520 broadened by BUG-533, won't-fix): alice -- a genuine SIBLING \
     of bob under a SHORT shared ancestor, never nested under bob at all -- is currently, \
     tolerably, still included whenever both independently >200-char-truncated paths share a \
     first-200-char body, REGARDLESS of whether that comes from ancestor depth (IT-91/92) or a \
     shallow-ancestor escape collision (this test); this assertion pins that known behavior so \
     any future change is deliberate, not silent. If this assertion starts failing (alice no \
     longer appears), the limitation may have been closed -- update this test's framing rather \
     than treating the failure as a regression; got:\n{s}"
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// scope::under — Nested AmbiguousPartial Tie-of-Ties Correctly Merges Credit
// Across Two Stacked Collision Levels (Verified Clean, Extends IT-111/BUG-528
// Coverage)
//
// Hypothesis investigated: IT-111 (BUG-528) exercises exactly ONE level of
// `AmbiguousPartial` tie. Does a STACKED tie -- a level-1 collision (two
// real directories both encoding to the same piece) each containing its OWN
// level-2 collision beneath it -- correctly merge into a flat 4-candidate
// `AmbiguousPartial`, or does credit silently drop one nested tie's own
// candidates when combined with a sibling tie one level up? Verified NOT to
// reproduce a defect: both Claim A and Claim B below pass, confirming credit
// correctly passes through an intermediate AmbiguousPartial-into-
// AmbiguousPartial merge, not just a single Partial-into-competition step.
// ─────────────────────────────────────────────────────────────────────────────
#[ test ]
fn it_122_scope_under_merges_credit_across_stacked_ambiguous_partial_ties()
{
  let root = TempDir::new().unwrap();
  let storage_root = root.path().join( ".claude" );

  let anc = root.path().join( "it122anc" );
  let mid_a = anc.join( "mid-a" );
  let mid_dot_a = anc.join( "mid.a" );
  for mid in [ &mid_a, &mid_dot_a ]
  {
    for leaf in [ "leaf-x", "leaf.x" ]
    {
      let p = mid.join( leaf ).join( "d1" ).join( "d2" );
      std::fs::create_dir_all( &p ).expect( "create leaf/d1/d2 chain" );
    }
  }

  let enc_mid_a = claude_storage_core::encode_path( &mid_a ).expect( "encode mid-a" );
  let enc_mid_dot_a = claude_storage_core::encode_path( &mid_dot_a ).expect( "encode mid.a" );
  assert_eq!( enc_mid_a, enc_mid_dot_a, "fixture sanity: mid-a/mid.a must collide in encoding" );

  // Manually-crafted stored key: real, verified prefix down to one of the 4
  // tied d2 leaves, plus a synthetic unresolvable tail -- forces `Partial`
  // resolution (never `Full`).
  let real_prefix = claude_storage_core::encode_path( &mid_a.join( "leaf-x" ).join( "d1" ).join( "d2" ) )
    .expect( "encode real prefix" );
  let stored_key = format!( "{real_prefix}--faketag" );

  common::write_test_session( &storage_root, &stored_key, "session-it122-tie", 2 );

  let query = | base : &std::path::Path | -> String
  {
    let out = common::clg_cmd()
      .env( "HOME", root.path().to_str().unwrap() )
      .env( "CLAUDE_STORAGE_ROOT", storage_root.to_str().unwrap() )
      .arg( ".project.list" )
      .arg( "detail::sessions" )
      .arg( "scope::under" )
      .arg( format!( "path::{}", base.display() ) )
      .output()
      .unwrap();
    common::assert_exit( &out, 0 );
    common::stdout( &out )
  };

  // Claim A: scope::under path::<mid_a> must include it (2 of the 4 tied
  // candidates ARE genuinely under mid_a).
  let s = query( &mid_a );
  assert!( s.contains( "session-it122-tie" ), "must include under mid_a (2/4 tied candidates ARE under it); got:\n{s}" );

  // Claim B: scope::under path::<mid_dot_a> must ALSO include it (the OTHER
  // 2 tied candidates ARE under mid.a) -- proves the level-1 tie's own
  // candidate set was not dropped when merging with the level-2 tie beneath it.
  let s = query( &mid_dot_a );
  assert!(
    s.contains( "session-it122-tie" ),
    "must ALSO include under mid_dot_a -- if this fails while Claim A passes, the level-1 tie's \
     OWN candidate set was truncated/dropped when merging with the level-2 tie beneath it; got:\n{s}"
  );

  // Control (exclusion): an UNRELATED sibling of `anc` itself must NOT see
  // this session -- rules out "everything gets included regardless" as a
  // trivial explanation for Claims A/B both passing above.
  let unrelated_sibling = root.path().join( "it122_unrelated_sibling" );
  std::fs::create_dir_all( &unrelated_sibling ).expect( "create unrelated sibling of anc" );
  let s = query( &unrelated_sibling );
  assert!(
    !s.contains( "session-it122-tie" ),
    "control: session must be EXCLUDED under an unrelated sibling of anc -- if this fails, \
     Claims A/B above are meaningless; got:\n{s}"
  );
}
