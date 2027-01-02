//! Workspace-membership guard (BUG-320 follow-up, TSK-562) — Baseline Gate,
//! guard, override, and zero-friction coverage.
//!
//! `claude_storage_core::encode_path`'s own doc documents its encoding as
//! *lossy*: `_`, `.`, `-`, and `/` all collapse to `-`. Two distinct real
//! directories — e.g. a project named `foo_bar` and one named `foo-bar` in the
//! same parent — therefore share one Claude session storage bucket.
//! `session_exists`/`most_recent_session_in_dir` only scan that bucket by
//! name; before this task neither they nor `-c` injection ever confirmed the
//! session found there actually belonged to the directory asking for it. That
//! is the exact shape of BUG-320's own symptom (operator gets a stranger's
//! conversation, silently) — reproduced here directly via the encoding
//! collision, with no daemon, no `CLR_DIR`, and no timing dependency at all.
//!
//! The Baseline Gate (M1 — this collision reproduces BUG-320's own symptom
//! shape silently against code with no guard: exit 0, no warning) was run
//! once, empirically, with `check_workspace_membership`'s call site
//! temporarily commented out — not kept as a permanent test, since "this
//! defect still reproduces silently" cannot be a passing assertion once the
//! permanent fix beneath it is restored. The transcript is recorded in this
//! task's own Outcomes.
//!
//! | Test | Covers |
//! |------|--------|
//! | `wsg01_collision_blocked_by_guard` | M2 — guard active, divergence blocked, exit 1, message names both directories |
//! | `wsg02_matching_directory_zero_friction` | M3 — no divergence, guard adds no friction (no guard text in stderr) |
//! | `wsg03_override_flag_bypasses_guard` | `--allow-workspace-mismatch` proceeds past a real divergence |
//! | `wsg04_descendant_directory_zero_friction` | BUG-673 — recorded dir's own subdirectory resumes with no friction, no flag needed |
//! | `wsg05_ancestor_directory_still_blocked` | BUG-673 — the reverse direction (a shallower ancestor) still blocks; the exemption is one-directional |

mod cli_binary_test_helpers;
use cli_binary_test_helpers::{ fake_claude_binary_dir, run_cli_with_env };

const SESSION_ID : &str = "11111111-1111-1111-1111-111111111111";

/// Write a minimal one-line session transcript recording `cwd` as the
/// session's creation directory — the exact shape `Session::stats()` extracts
/// `cwd` from (`claude_storage_core/src/session.rs`'s cwd-extraction: a line
/// with `"type":"user"` plus a `"cwd"` field, first-entry-wins).
fn write_session_fixture( bucket : &std::path::Path, cwd : &std::path::Path )
{
  std::fs::create_dir_all( bucket ).expect( "creating session storage bucket" );
  let line = format!( "{{\"type\":\"user\",\"cwd\":\"{}\"}}\n", cwd.display() );
  std::fs::write( bucket.join( format!( "{SESSION_ID}.jsonl" ) ), line )
    .expect( "writing session fixture" );
}

/// Two sibling directories (`foo_bar`, `foo-bar`) under an isolated `HOME`
/// whose paths are confirmed, not assumed, to encode to the same storage
/// bucket; a session fixture recorded as created in `foo_bar`; the bucket
/// itself. Returns `(HOME TempDir, foo_bar, foo-bar)`.
fn setup_collision() -> ( tempfile::TempDir, std::path::PathBuf, std::path::PathBuf )
{
  let home = tempfile::TempDir::new().expect( "creating isolated HOME" );
  let created_dir = home.path().join( "ws" ).join( "foo_bar" );
  let target_dir = home.path().join( "ws" ).join( "foo-bar" );
  std::fs::create_dir_all( &created_dir ).expect( "creating foo_bar" );
  std::fs::create_dir_all( &target_dir ).expect( "creating foo-bar" );
  let encoded_created = claude_storage_core::encode_path( &created_dir ).expect( "encoding foo_bar" );
  let encoded_target = claude_storage_core::encode_path( &target_dir ).expect( "encoding foo-bar" );
  assert_eq!(
    encoded_created, encoded_target,
    "test premise: foo_bar and foo-bar must encode to the same storage bucket"
  );
  let bucket = home.path().join( ".claude" ).join( "projects" ).join( &encoded_created );
  write_session_fixture( &bucket, &created_dir );
  ( home, created_dir, target_dir )
}

#[ test ]
fn wsg01_collision_blocked_by_guard()
{
  let ( home, created_dir, target_dir ) = setup_collision();
  let ( _fake_dir, path_val ) = fake_claude_binary_dir();
  let out = run_cli_with_env(
    &[ "--dir", target_dir.to_str().unwrap(), "hello" ],
    &[
      ( "HOME", home.path().to_str().unwrap() ),
      ( "PATH", path_val.as_str() ),
    ],
  );
  assert!( !out.status.success(), "a confirmed divergence must block, not merely warn" );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!( stderr.contains( "workspace-membership guard" ), "stderr: {stderr}" );
  assert!( stderr.contains( "--allow-workspace-mismatch" ), "stderr: {stderr}" );
  // Both directories named, per the task's own Acceptance Criteria (C2).
  assert!( stderr.contains( created_dir.to_str().unwrap() ), "stderr: {stderr}" );
  assert!( stderr.contains( target_dir.to_str().unwrap() ), "stderr: {stderr}" );
}

#[ test ]
fn wsg02_matching_directory_zero_friction()
{
  let home = tempfile::TempDir::new().expect( "creating isolated HOME" );
  let dir = home.path().join( "ws" ).join( "same_dir" );
  std::fs::create_dir_all( &dir ).expect( "creating same_dir" );
  let encoded = claude_storage_core::encode_path( &dir ).expect( "encoding same_dir" );
  let bucket = home.path().join( ".claude" ).join( "projects" ).join( &encoded );
  write_session_fixture( &bucket, &dir );
  let ( _fake_dir, path_val ) = fake_claude_binary_dir();
  let out = run_cli_with_env(
    &[ "--retry-on-transient", "0", "--retry-on-unknown", "0", "--dir", dir.to_str().unwrap(), "hello" ],
    &[
      ( "HOME", home.path().to_str().unwrap() ),
      ( "PATH", path_val.as_str() ),
    ],
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!( !stderr.contains( "workspace-membership guard" ), "stderr: {stderr}" );
}

#[ test ]
fn wsg03_override_flag_bypasses_guard()
{
  let ( home, _created_dir, target_dir ) = setup_collision();
  let ( _fake_dir, path_val ) = fake_claude_binary_dir();
  let out = run_cli_with_env(
    &[ "--allow-workspace-mismatch", "--retry-on-transient", "0", "--retry-on-unknown", "0", "--dir", target_dir.to_str().unwrap(), "hello" ],
    &[
      ( "HOME", home.path().to_str().unwrap() ),
      ( "PATH", path_val.as_str() ),
    ],
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!( !stderr.contains( "workspace-membership guard" ), "stderr: {stderr}" );
}

/// BUG-673: a session recorded as created in a parent directory (e.g. `swarm`,
/// before it was split into `agent1`/`agent2`/`agent3`) must resume with zero
/// friction from a real subdirectory of that recorded directory (`swarm/agent1`)
/// — the session's own storage bucket is keyed to the subdirectory (where every
/// later turn actually ran), but its first-recorded `cwd` never updates, so the
/// pre-fix equality check refused this forever with no way to clear it short of
/// passing `--allow-workspace-mismatch` on every single future invocation.
#[ test ]
fn wsg04_descendant_directory_zero_friction()
{
  let home = tempfile::TempDir::new().expect( "creating isolated HOME" );
  let recorded_dir = home.path().join( "ws" ).join( "swarm" );
  let target_dir = recorded_dir.join( "agent1" );
  std::fs::create_dir_all( &target_dir ).expect( "creating swarm/agent1" );
  let encoded_target = claude_storage_core::encode_path( &target_dir ).expect( "encoding swarm/agent1" );
  let bucket = home.path().join( ".claude" ).join( "projects" ).join( &encoded_target );
  write_session_fixture( &bucket, &recorded_dir );
  let ( _fake_dir, path_val ) = fake_claude_binary_dir();
  let out = run_cli_with_env(
    &[ "--retry-on-transient", "0", "--retry-on-unknown", "0", "--dir", target_dir.to_str().unwrap(), "hello" ],
    &[
      ( "HOME", home.path().to_str().unwrap() ),
      ( "PATH", path_val.as_str() ),
    ],
  );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!( !stderr.contains( "workspace-membership guard" ), "stderr: {stderr}" );
}

/// BUG-673's exemption is deliberately one-directional: resuming from a
/// shallower ancestor directory than the one recorded must still block. A
/// shallower directory does not uniquely identify which of several deeper
/// sessions (`agent1`'s vs `agent2`'s) was actually meant, so relaxing this
/// direction too would reintroduce a real ambiguity, not just a false positive.
#[ test ]
fn wsg05_ancestor_directory_still_blocked()
{
  let home = tempfile::TempDir::new().expect( "creating isolated HOME" );
  let target_dir = home.path().join( "ws" ).join( "swarm" );
  let recorded_dir = target_dir.join( "agent1" );
  std::fs::create_dir_all( &recorded_dir ).expect( "creating swarm/agent1" );
  let encoded_target = claude_storage_core::encode_path( &target_dir ).expect( "encoding swarm" );
  let bucket = home.path().join( ".claude" ).join( "projects" ).join( &encoded_target );
  write_session_fixture( &bucket, &recorded_dir );
  let ( _fake_dir, path_val ) = fake_claude_binary_dir();
  let out = run_cli_with_env(
    &[ "--dir", target_dir.to_str().unwrap(), "hello" ],
    &[
      ( "HOME", home.path().to_str().unwrap() ),
      ( "PATH", path_val.as_str() ),
    ],
  );
  assert!( !out.status.success(), "resuming from a shallower ancestor directory must still block" );
  let stderr = String::from_utf8_lossy( &out.stderr );
  assert!( stderr.contains( "workspace-membership guard" ), "stderr: {stderr}" );
}
