//! `user_yaml_path_from()` / `project_yaml_path_from()` resolution tests.
//!
//! `user_yaml_path_from` is a direct structural parallel of
//! `user_config_path_from` (same `CLR_CONFIG_DIR`/`HOME` decision table,
//! `config.yaml` instead of `config.toml`) — see `config_path_test.rs`'s
//! full T01-T12 matrix, which already proves every combination of that
//! logic; this file covers it with 3 representative cases rather than
//! re-deriving all 12, and spends the rest of its coverage on
//! `project_yaml_path_from`'s walk-up, which is genuinely new logic with no
//! existing test precedent.
//!
//! ## Test Matrix
//!
//! | Test | Scenario |
//! |------|----------|
//! | `user_yaml_override_wins_over_home` | override set, `HOME` set -> override's `config.yaml` |
//! | `user_yaml_falls_through_to_home` | override unset, `HOME` set -> `$HOME/.clr/config.yaml` |
//! | `user_yaml_both_absent_is_none` | both unset -> `None`, never cwd-relative |
//! | `project_yaml_finds_file_in_start_dir` | `.clr.yaml` in `start_dir` itself -> found immediately |
//! | `project_yaml_finds_file_in_ancestor_before_git` | file two levels up, `.git` three levels up -> found |
//! | `project_yaml_stops_at_git_boundary` | `.git` one level up, no file anywhere -> `None`, never walks past `.git` |
//! | `project_yaml_boundary_dir_own_file_still_counts` | `.clr.yaml` AND `.git` both in the same ancestor -> found (inclusive boundary) |
//! | `project_yaml_stops_at_home_boundary` | no `.git` anywhere, `home` reached with no file -> `None` |
//! | `project_yaml_returns_none_when_nothing_found` | no file, no `.git`, `home` never reached -> `None` (walk exhausts to filesystem root) |

use claude_runner_core::{ user_yaml_path_from, project_yaml_path_from };
use std::ffi::OsStr;
use std::path::PathBuf;

fn resolve_user( clr_config_dir : Option< &str >, home : Option< &str > ) -> Option< PathBuf >
{
  user_yaml_path_from( clr_config_dir.map( OsStr::new ), home.map( OsStr::new ) )
}

#[ test ]
fn user_yaml_override_wins_over_home()
{
  assert_eq!( resolve_user( Some( "/cfg" ), Some( "/home/u" ) ), Some( PathBuf::from( "/cfg/config.yaml" ) ) );
}

#[ test ]
fn user_yaml_falls_through_to_home()
{
  assert_eq!( resolve_user( None, Some( "/home/u" ) ), Some( PathBuf::from( "/home/u/.clr/config.yaml" ) ) );
}

#[ test ]
fn user_yaml_both_absent_is_none()
{
  assert_eq!( resolve_user( None, None ), None );
}

fn mkdirs( root : &std::path::Path, rel : &str ) -> std::path::PathBuf
{
  let dir = root.join( rel );
  std::fs::create_dir_all( &dir ).expect( "create nested dir" );
  dir
}

#[ test ]
fn project_yaml_finds_file_in_start_dir()
{
  let tmp   = tempfile::TempDir::new().expect( "temp dir" );
  let start = mkdirs( tmp.path(), "a" );
  std::fs::write( start.join( ".clr.yaml" ), "chat:\n  model: x\n" ).expect( "write .clr.yaml" );
  assert_eq!( project_yaml_path_from( &start, None ), Some( start.join( ".clr.yaml" ) ) );
}

#[ test ]
fn project_yaml_finds_file_in_ancestor_before_git()
{
  let tmp   = tempfile::TempDir::new().expect( "temp dir" );
  let repo  = mkdirs( tmp.path(), "repo" );
  std::fs::create_dir_all( repo.join( ".git" ) ).expect( "create .git" );
  std::fs::write( repo.join( ".clr.yaml" ), "chat:\n  model: x\n" ).expect( "write .clr.yaml" );
  let start = mkdirs( tmp.path(), "repo/a/b" );
  assert_eq!( project_yaml_path_from( &start, None ), Some( repo.join( ".clr.yaml" ) ) );
}

#[ test ]
fn project_yaml_stops_at_git_boundary()
{
  let tmp  = tempfile::TempDir::new().expect( "temp dir" );
  let repo = mkdirs( tmp.path(), "repo" );
  std::fs::create_dir_all( repo.join( ".git" ) ).expect( "create .git" );
  // No .clr.yaml anywhere, including outside the repo — a file placed above
  // the repo root must never be found.
  std::fs::write( tmp.path().join( ".clr.yaml" ), "chat:\n  model: x\n" ).expect( "write outer .clr.yaml" );
  let start = mkdirs( tmp.path(), "repo/a" );
  assert_eq!(
    project_yaml_path_from( &start, None ), None,
    "the walk must stop at the .git boundary and never see the outer .clr.yaml"
  );
}

#[ test ]
fn project_yaml_boundary_dir_own_file_still_counts()
{
  let tmp  = tempfile::TempDir::new().expect( "temp dir" );
  let repo = mkdirs( tmp.path(), "repo" );
  std::fs::create_dir_all( repo.join( ".git" ) ).expect( "create .git" );
  std::fs::write( repo.join( ".clr.yaml" ), "chat:\n  model: x\n" ).expect( "write .clr.yaml" );
  let start = mkdirs( tmp.path(), "repo/a" );
  assert_eq!(
    project_yaml_path_from( &start, None ), Some( repo.join( ".clr.yaml" ) ),
    "the boundary directory's own .clr.yaml must still be found before the walk stops"
  );
}

#[ test ]
fn project_yaml_stops_at_home_boundary()
{
  let tmp   = tempfile::TempDir::new().expect( "temp dir" );
  let home  = mkdirs( tmp.path(), "home" );
  let start = mkdirs( tmp.path(), "home/a/b" );
  // No .git anywhere and no .clr.yaml anywhere — home must stop the walk.
  assert_eq!( project_yaml_path_from( &start, Some( &home ) ), None );
}

#[ test ]
fn project_yaml_returns_none_when_nothing_found()
{
  let tmp   = tempfile::TempDir::new().expect( "temp dir" );
  let start = mkdirs( tmp.path(), "a/b/c" );
  assert_eq!( project_yaml_path_from( &start, None ), None );
}
