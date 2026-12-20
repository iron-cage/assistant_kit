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
}
