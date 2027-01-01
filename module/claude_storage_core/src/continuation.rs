//! Continuation detection for Claude Code sessions.
//!
//! # Design
//!
//! Claude Code v2.0+ tracks conversations by EXECUTION DIRECTORY.
//! When Claude runs from `/path/to/-session/`, it stores conversation files in
//! `~/.claude/projects/{encoded}/` where `{encoded}` is the v1 lossy encoding
//! of the execution directory path (see [`encode_path`][crate::encode_path]).
//!
//! # Examples
//!
//! ```no_run
//! use claude_storage_core::continuation;
//! use std::path::PathBuf;
//!
//! let session_dir = PathBuf::from( "/tmp/my-session" );
//! if continuation::check_continuation( &session_dir )
//! {
//!   println!( "Session has conversation history — resuming" );
//! }
//! else
//! {
//!   println!( "No history — starting fresh" );
//! }
//! ```

use std::path::{ Path, PathBuf };
use crate::{ encode_path, SessionId };

/// Compute the Claude storage path for a given execution directory.
///
/// Claude Code stores conversations at `~/.claude/projects/{encoded}/`
/// where `{encoded}` is the v1 lossy encoding of the execution directory path.
///
/// # Parameters
///
/// - `session_dir`: Execution directory to compute storage path for
///
/// # Returns
///
/// `Some(PathBuf)` with the `~/.claude/projects/{encoded}/` path,
/// or `None` if neither `CLAUDE_HOME` nor `HOME` is set, or the path cannot
/// be encoded (empty path, invalid UTF-8).
///
/// # Examples
///
/// ```no_run
/// use claude_storage_core::continuation;
/// use std::path::PathBuf;
///
/// let session_dir = PathBuf::from( "/home/user/project/-debug" );
/// if let Some( storage ) = continuation::to_storage_path_for( &session_dir )
/// {
///   println!( "Claude stores sessions at: {}", storage.display() );
/// }
/// ```
// Fix(TSK-338): honour CLAUDE_HOME override — consistent with scope_for().
// Root cause: CLAUDE_HOME was never consulted; to_storage_path_for() always used
//   $HOME/.claude, diverging from scope_for() when CLAUDE_HOME is set.
//   Default continuation detection (no --from) looked in the wrong dir.
// Pitfall: CLAUDE_HOME replaces the entire base — do NOT append .claude; only
//   the HOME fallback appends .claude (single suffix, matching scope_for()).
#[ inline ]
#[ must_use ]
pub fn to_storage_path_for( session_dir : &Path ) -> Option< PathBuf >
{
  let claude_base = std::env::var( "CLAUDE_HOME" )
    .map( PathBuf::from )
    .or_else( | _ |
      std::env::var( "HOME" ).map( | h | PathBuf::from( h ).join( ".claude" ) )
    )
    .ok()?;
  let encoded = encode_path( session_dir ).ok()?;
  Some( claude_base.join( "projects" ).join( encoded ) )
}

/// Return the `SessionId` of the most-recently-modified qualifying `.jsonl` session
/// file in a Claude storage directory.
///
/// A file qualifies when it has a `.jsonl` extension, does not start with `agent-`,
/// is non-empty (> 0 bytes), and contains at least one recorded user/assistant turn
/// (BUG-632 — see [`has_model_turn`]).  Returns the UUID stem (filename without
/// `.jsonl`) as a [`SessionId`].
///
/// Among files passing the first three (purely structural) checks, candidates are
/// tried from most-recently-modified to least, returning the first that also passes
/// the content check — a dead, zero-turn file sitting newer than a real prior session
/// no longer shadows it (BUG-632).
///
/// Returns `None` if the directory does not exist, cannot be read, or contains no
/// qualifying files.
///
/// This is a low-level primitive for callers that already have the encoded storage
/// path.  Most callers should use [`most_recent_session_id`], which handles the
/// CWD-encoding step.
///
/// # Parameters
///
/// - `storage_path`: The `~/.claude/projects/{encoded}/` directory to scan.
///
/// # Examples
///
/// ```no_run
/// use claude_storage_core::continuation;
/// use std::path::PathBuf;
///
/// let storage = PathBuf::from( "/home/user/.claude/projects/-home-user-project" );
/// if let Some( id ) = continuation::most_recent_session_in_dir( &storage )
/// {
///   println!( "Most recent session UUID: {}", id.as_str() );
/// }
/// ```
///
/// Fix(BUG-632): also require at least one recorded user/assistant turn before a
/// `.jsonl` file qualifies as a resume candidate — not just non-empty.
///
/// Root cause: the structural checks below this fix once stopped at extension,
///   `agent-` prefix, and non-zero size, and picked by mtime alone — a `.jsonl` file
///   left behind by a `-p` run that recorded zero model turns passed every one of
///   them, so `-c` got injected for it, and claude's own real `--resume` logic then
///   rejected it with "No conversation found to continue"
///   (`contract/claude_code/docs/version/088_v2_1_187.md:19`). BUG-428 fixed the
///   symptom reactively in `claude_runner`'s `run_print_mode()` (detect the rejection
///   string in captured subprocess output, retry once without `-c`) — but
///   `run_interactive()` and `claude_daemon_core::serve()`'s PTY-based resume both
///   inherit the child's stdio directly and never capture output to scan, so neither
///   had any equivalent coverage.
///
/// Pitfall: fixing this at the source instead of reactively at each caller covers
///   every consumer uniformly, including ones with no output to react to — but it
///   only catches the specific zero-model-turn signature this function can see (no
///   `"type":"user"`/`"type":"assistant"` line anywhere in the file); any other,
///   currently-undocumented content-level rejection reason claude's real engine might
///   apply would still need BUG-428's reactive fallback as a second line of defense
///   where the caller can capture output (print mode only).
#[ inline ]
#[ must_use ]
pub fn most_recent_session_in_dir( storage_path : &Path ) -> Option< SessionId >
{
  let entries = std::fs::read_dir( storage_path ).ok()?;
  let mut candidates : Vec< ( std::time::SystemTime, String, PathBuf ) > = Vec::new();

  for entry in entries.flatten()
  {
    let name = entry.file_name();
    let Some( filename ) = name.to_str() else { continue };

    if filename.starts_with( "agent-" ) { continue; }

    if !Path::new( filename )
      .extension()
      .is_some_and( | ext | ext.eq_ignore_ascii_case( "jsonl" ) )
    {
      continue;
    }

    let Ok( meta ) = entry.metadata() else { continue };
    if meta.len() == 0 { continue; }
    // Fix(BUG-632): a directory can satisfy every check above it (an extension-matching
    // name, no `agent-` prefix, non-zero reported length) on common filesystems, but
    // `has_model_turn()` below opens and line-reads the candidate — `File::open` succeeds
    // on a directory fd on Linux, every subsequent read() then fails with the same error,
    // and `BufReader::lines()` does not fuse after an `Err`, so an unguarded directory
    // candidate here would spin forever rather than just failing to qualify.
    if !meta.is_file() { continue; }

    let Some( stem ) = Path::new( filename )
      .file_stem()
      .and_then( | s | s.to_str() )
      .map( str::to_owned )
    else { continue };

    let Some( mtime ) = meta.modified().ok() else { continue };
    candidates.push( ( mtime, stem, entry.path() ) );
  }

  // Fix(BUG-632): stable-sort descending by mtime, then take the first candidate that
  // also passes the content check — never the raw max-mtime winner regardless of
  // content. A stable sort preserves read_dir()'s own enumeration order within an
  // exact mtime tie, matching the strict-`>` tie-breaking the previous single-pass
  // `best` tracking used (first-encountered-on-tie wins either way).
  //
  // Fix(BUG-640): `sort_by_key` with `Reverse`, not a reversed `sort_by` comparator.
  // Root cause: a comparator that only compares one `Copy` key in reverse trips clippy's
  // `unnecessary_sort_by`, which the `-D warnings` gate turns into a hard failure.
  // Pitfall: `sort_by_key` is stable too, so the tie order above still holds — but only the
  // level-3 gate (`verb/test`, `verb/lint`) runs clippy, so passing tests alone prove nothing.
  candidates.sort_by_key( | a | core::cmp::Reverse( a.0 ) );

  candidates
    .into_iter()
    .find( | ( _, _, path ) | has_model_turn( path ) )
    .map( | ( _, stem, _ ) | SessionId::new( stem ) )
}

/// Returns `true` if `path` contains at least one line recording a real user or
/// assistant turn, early-exiting on the first match rather than scanning the whole
/// file. Returns `false` on a read failure or if no qualifying line is found.
///
/// Fix(BUG-632): content-qualification step for [`most_recent_session_in_dir`] —
///   see that function's own Fix(BUG-632) comment for the root cause.
///
/// Root cause: see [`most_recent_session_in_dir`] above.
///
/// Pitfall: a top-level `"type":"user"`/`"type":"assistant"` field can never appear,
///   unescaped, inside a nested JSON string value (JSON escaping turns an embedded
///   occurrence into `\"type\":\"user\"`), so this literal substring match is safe
///   without a full JSON parse per line — the same safety invariant already
///   established and proven at scale by `claude_storage_core::session::Session::
///   count_entries()` (`session.rs`). Deliberately NOT reusing that function
///   directly: it always scans every line to produce an exact count (the right
///   contract for `.project.list min_entries::N`'s filtering), where this call site runs on
///   every `clr` invocation's session-continuation lookup and only ever needs a
///   boolean — reusing the proven invariant via this early-exiting sibling, not the
///   function itself, avoids paying for a full-file scan when the first line already
///   answers the question (the common case for any real session).
fn has_model_turn( path : &Path ) -> bool
{
  use std::io::{ BufRead, BufReader };

  let Ok( file ) = std::fs::File::open( path ) else { return false; };
  let reader = BufReader::new( file );

  for line in reader.lines()
  {
    let Ok( line ) = line else { continue; };
    let t = line.trim();
    if t.contains( r#""type":"user""# )
      || t.contains( r#""type":"assistant""# )
      || t.contains( r#""type": "user""# )
      || t.contains( r#""type": "assistant""# )
    {
      return true;
    }
  }

  false
}

/// Return the `SessionId` of the most-recently-modified qualifying session file for
/// an execution directory.
///
/// Encodes `session_dir` to its Claude storage path via [`to_storage_path_for`],
/// then delegates to [`most_recent_session_in_dir`].
///
/// Returns `None` if `HOME` is unset, if the path cannot be encoded, if the storage
/// directory does not exist, or if no qualifying `.jsonl` session files are found.
///
/// # Parameters
///
/// - `session_dir`: Execution directory whose Claude storage should be scanned.
///
/// # Examples
///
/// ```no_run
/// use claude_storage_core::continuation;
/// use std::path::PathBuf;
///
/// let session_dir = PathBuf::from( "/home/user/project/-debug" );
/// if let Some( id ) = continuation::most_recent_session_id( &session_dir )
/// {
///   println!( "Expected session UUID: {}", id.as_str() );
/// }
/// ```
#[ inline ]
#[ must_use ]
pub fn most_recent_session_id( session_dir : &Path ) -> Option< SessionId >
{
  to_storage_path_for( session_dir ).and_then( | p | most_recent_session_in_dir( &p ) )
}

/// Check if Claude storage contains conversation history for an execution directory.
///
/// Returns `true` if `~/.claude/projects/{encoded}/` exists and contains at
/// least one non-empty, non-agent conversation file.
///
/// # Conversation File Detection
///
/// A file counts as conversation history if it:
/// - Has a `.jsonl` extension (case-insensitive)
/// - Is named `conversation.json`
/// - Starts with `.claude`
///
/// Excluded from detection:
/// - `agent-*.jsonl` — agent definition files, not user conversations
/// - Empty files (0 bytes) — created by Claude Code during initialization or crash
///
/// # Parameters
///
/// - `session_dir`: Execution directory to check for conversation history
///
/// # Returns
///
/// `true` if at least one valid conversation file exists
///
/// # Examples
///
/// ```no_run
/// use claude_storage_core::continuation;
/// use std::path::PathBuf;
///
/// let session_dir = PathBuf::from( "/home/user/project/-debug" );
/// if continuation::check_continuation( &session_dir )
/// {
///   println!( "Has conversation history" );
/// }
/// ```
// Fix(BUG-320): For callers that need the session UUID (not just a bool), use
// `most_recent_session_id(session_dir)` — the typed companion API that returns
// `Option<SessionId>` for `.jsonl`-based session files.  This function is kept
// for backward compatibility and also detects legacy `conversation.json` and
// `.claude*` formats that `most_recent_session_id` intentionally excludes.
//
// Root cause: `check_continuation` returns only `bool`, making the UUID inaccessible
//   to callers that need to verify which session will be resumed by `claude -c`.
// Pitfall: do not replace this function with `most_recent_session_id().is_some()` —
//   that would silently drop detection of legacy file formats and break callers
//   relying on `conversation.json` / `.claude*` continuation detection.
#[ inline ]
#[ must_use ]
pub fn check_continuation( session_dir : &Path ) -> bool
{
  let Some( storage_path ) = to_storage_path_for( session_dir ) else
  {
    return false;
  };

  if !storage_path.exists()
  {
    return false;
  }

  if let Ok( entries ) = std::fs::read_dir( &storage_path )
  {
    for entry in entries.flatten()
    {
      if let Some( filename ) = entry.file_name().to_str()
      {
        // Skip agent definition files (not user conversations)
        if filename.starts_with( "agent-" )
        {
          continue;
        }

        // Fix(issue-consumer_runner-empty-session-file): Skip empty files in continuation detection
        //
        // Root cause: Claude Code creates 0-byte .jsonl files during initialization.
        // When Claude crashes before writing content, these 0-byte files remain and
        // would otherwise produce false-positive continuation detection.
        //
        // Pitfall: File existence alone does not guarantee valid session state.
        // Always check file size — empty files must be skipped.
        if let Ok( metadata ) = entry.metadata()
        {
          if metadata.len() == 0
          {
            continue;
          }
        }

        if Path::new( filename )
            .extension()
            .is_some_and( | ext | ext.eq_ignore_ascii_case( "jsonl" ) )
          || filename == "conversation.json"
          || filename.starts_with( ".claude" )
        {
          return true;
        }
      }
    }
  }

  false
}
