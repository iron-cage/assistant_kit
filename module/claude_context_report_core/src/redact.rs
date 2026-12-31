//! Path-tokenisation layer for [`RedactionLevel`] (R5).
//!
//! This is deliberately the *only* redaction logic this module owns. Credential and
//! token detection is a separate, always-on pass delegated to `json_redact` from
//! `fold.rs` — see `docs/invariant/001_no_private_data.md` § Delegation. A path that
//! survives tokenisation here can still contain a secret-shaped substring, and it is
//! `fold.rs`'s job, not this module's, to catch that.

use std::path::Path;

use crate::model::RedactionLevel;

/// Placeholder a path collapses to when no more specific token applies.
const GENERIC_TOKEN : &str = "{path}";

/// Placeholder for a path at or under the repository root, in [`RedactionLevel::Paths`].
const REPO_TOKEN : &str = "{repo}";

/// Apply `level`'s path-tokenisation policy to one raw, absolute path string.
///
/// The three levels differ only in how much of the path survives:
/// - [`RedactionLevel::Off`] returns `raw` unchanged.
/// - [`RedactionLevel::Strict`] collapses every path to [`GENERIC_TOKEN`] — no
///   remainder survives, matching the invariant's "every path replaced by its
///   placeholder token."
/// - [`RedactionLevel::Paths`] shows a path under `repo_root` relative to it;
///   anything else (or no known `repo_root`) tokenises to [`REPO_TOKEN`].
#[ must_use ]
pub fn redact_path( raw : &str, level : RedactionLevel, repo_root : Option< &Path > ) -> String
{
  match level
  {
    RedactionLevel::Off => raw.to_string(),
    RedactionLevel::Strict => GENERIC_TOKEN.to_string(),
    RedactionLevel::Paths => tokenise_relative_to_repo( raw, repo_root ),
  }
}

/// `Paths`-level treatment: relative to `repo_root` when the path is under it, else
/// fully tokenised — a path above or outside the root, or no root at all, discloses
/// nothing about its real location.
// Fix(BUG-620): `Path::strip_prefix` is lexical, not filesystem-aware — it compares
//   components without resolving `..`, so a raw path like `/repo/../../home/x/.ssh`
//   lexically shares `/repo`'s component prefix and stripped to `../../home/x/.ssh`,
//   leaking the real escaping structure instead of tokenising it per the Fail-Closed
//   Rule (`docs/invariant/001_no_private_data.md`). Root cause: the function checked
//   "does this path start with the repo's components" but needed "does this path
//   stay under the repo once resolved" — those differ exactly when `..` is present.
// Pitfall: don't canonicalize `raw` on disk to fix this — the path need not exist
//   (it comes from recorded transcript text, not a live filesystem check), and
//   resolving against a nonexistent path can itself error or behave inconsistently
//   across platforms. Rejecting any `ParentDir` component in the stripped remainder
//   is sufficient and needs no I/O.
fn tokenise_relative_to_repo( raw : &str, repo_root : Option< &Path > ) -> String
{
  let path = Path::new( raw );

  let Some( root ) = repo_root else { return REPO_TOKEN.to_string() };

  if path == root
  {
    return REPO_TOKEN.to_string();
  }

  match path.strip_prefix( root )
  {
    Ok( rel ) if rel.components().any( | c | matches!( c, std::path::Component::ParentDir ) ) => REPO_TOKEN.to_string(),
    Ok( rel ) => format!( "{REPO_TOKEN}/{}", rel.display() ),
    Err( _ ) => REPO_TOKEN.to_string(),
  }
}

#[ cfg( test ) ]
mod tests
{
  use super::*;

  #[ test ]
  fn off_leaves_path_unchanged()
  {
    assert_eq!( redact_path( "/home/user1/secret/file.txt", RedactionLevel::Off, None ), "/home/user1/secret/file.txt" );
  }

  #[ test ]
  fn strict_collapses_every_path_to_one_token()
  {
    assert_eq!( redact_path( "/home/user1/secret/file.txt", RedactionLevel::Strict, None ), "{path}" );
    assert_eq!( redact_path( "/repo/src/lib.rs", RedactionLevel::Strict, Some( Path::new( "/repo" ) ) ), "{path}" );
  }

  #[ test ]
  fn paths_shows_repo_relative_path_and_tokenises_outside_it()
  {
    let repo = Path::new( "/repo" );
    assert_eq!( redact_path( "/repo/src/lib.rs", RedactionLevel::Paths, Some( repo ) ), "{repo}/src/lib.rs" );
    assert_eq!( redact_path( "/repo", RedactionLevel::Paths, Some( repo ) ), "{repo}" );
    assert_eq!( redact_path( "/etc/passwd", RedactionLevel::Paths, Some( repo ) ), "{repo}" );
    assert_eq!( redact_path( "/etc/passwd", RedactionLevel::Paths, None ), "{repo}" );
  }

  /// bug_reproducer(BUG-620): `Paths`-level redaction must fully tokenise a raw path
  /// that escapes above `repo_root` via `..`, not disclose the escaping structure.
  ///
  /// # Root Cause
  /// `tokenise_relative_to_repo()` used `Path::strip_prefix()` alone to decide whether
  /// `raw` was under `repo_root`. `strip_prefix` compares path components lexically and
  /// never resolves `..`, so `/repo/../../home/x/.ssh` shares `/repo`'s component prefix
  /// and strips to `../../home/x/.ssh` — a path that is NOT actually under the repo once
  /// resolved, but was treated as if it were.
  ///
  /// # Why Not Caught
  /// The existing `paths_shows_repo_relative_path_and_tokenises_outside_it` test only
  /// covered a path genuinely under the root, the root itself, and a path sharing no
  /// prefix at all (`/etc/passwd`) — never a path that lexically shares the prefix while
  /// escaping it via `..`, the one case where lexical and resolved containment diverge.
  ///
  /// # Fix Applied
  /// After `strip_prefix` succeeds, reject the result (fall back to `REPO_TOKEN`) when
  /// the stripped remainder contains any `Component::ParentDir` — no filesystem I/O
  /// needed, since `raw` need not exist on disk (it comes from recorded transcript text).
  ///
  /// # Prevention
  /// Asserts a deep `..`-escape out of the repo, and a shallow one that nets out exactly
  /// at the repo root, both fully tokenise to `"{repo}"` with no remainder leaking through.
  ///
  /// # Pitfall
  /// Don't "fix" this by canonicalizing `raw` against the real filesystem — the path is
  /// text from a recorded transcript and need not exist; canonicalizing a nonexistent path
  /// errors or behaves inconsistently across platforms. Rejecting `ParentDir` components
  /// in the stripped remainder is sufficient and stays pure.
  #[ doc = "bug_reproducer(BUG-620)" ]
  #[ test ]
  fn paths_fully_tokenises_a_dotdot_escape_instead_of_leaking_it()
  {
    let repo = Path::new( "/repo" );
    assert_eq!(
      redact_path( "/repo/../../home/user1/.ssh/id_rsa", RedactionLevel::Paths, Some( repo ) ),
      "{repo}",
      "a `..`-escaping path must not leak its real target under the repo-relative token",
    );
    // Same escape, but shallow enough to stay exactly at the repo root — still a
    // `..`-containing remainder, still must not pass through literally.
    assert_eq!(
      redact_path( "/repo/sub/../../outside", RedactionLevel::Paths, Some( repo ) ),
      "{repo}",
    );
  }
}
