//! Super-app aggregation feature and invariant tests.
//!
//! ## Purpose
//!
//! Verify the behavioural requirements documented in:
//! - `docs/feature/001_super_app_aggregation.md` (FT-1 .. FT-6)
//! - `docs/invariant/001_aggregation_completeness.md` (IC-1, IC-2, IC-3)
//!
//! ## Test Matrix
//!
//! | Test | Spec | Scenario |
//! |------|------|----------|
//! | `ft1_all_five_l2_crates_contribute_commands` | FT-1 | representative command per L2 crate |
//! | `ft2_status_resolves_to_claude_version` | FT-2 | `.status` → claude_version; storage no longer defines it |
//! | `ft3_yaml_backed_commands_reachable` | FT-3 | YAML-sourced commands dispatched via PHF map |
//! | `ft4_claude_stub_prints_redirect` | FT-4 | `.claude` prints redirect, exit 0 |
//! | `ft5_former_storage_names_not_found` | FT-5 | storage's pre-`.subject.verb` names exit 1, "not found" |
//! | `ft6_help_storage_query_lists_routed_storage_commands` | FT-6 | `.help`'s Storage Query group lists exactly the routed storage names |
//! | `ic1_register_commands_contract` | IC-1 | all 5 crates satisfy register_commands() |
//! | `ic2_no_orphan_yaml_commands` | IC-2 | every PHF-mapped command reachable |
//! | `ic3_claude_journal_viewer_registered_in_build_registry` | IC-3 | claude_journal_viewer wired into build_registry() |
//! | `unknown_command_exits_1` | — | exit-code-1 contract for unknown commands |

fn assert_container()
{
  let in_container = std::path::Path::new( "/.dockerenv" ).exists()
    || std::path::Path::new( "/run/.containerenv" ).exists()
    || std::env::var( "RUNBOX_CONTAINER" ).as_deref() == Ok( "1" );
  let escaped = std::env::var( "VERB_LAYER" ).as_deref() == Ok( "l0" );
  assert!(
    in_container || escaped,
    "\n\nTests must run inside a container.\n\
     Standard invocation: cd module/assistant && ./verb/test\n\
     Host bypass:         VERB_LAYER=l0 cargo nextest run --all-features\n"
  );
}

/// Run `ast <args>` in an isolated HOME, return `(exit_code, stdout, stderr)`.
///
/// The temp HOME is also the working directory, so cwd-relative storage
/// commands (`.session_dir.ensure` creates its directory there) leave the
/// crate tree untouched.
fn run_ast( args : &[ &str ] ) -> ( i32, String, String )
{
  assert_container();
  let home = tempfile::TempDir::new().unwrap();
  let out = std::process::Command::new(
    assert_cmd::cargo::cargo_bin!( "ast" )
  )
    .env( "HOME", home.path() )
    .current_dir( home.path() )
    .args( args )
    .output()
    .unwrap();

  (
    out.status.code().unwrap_or( -1 ),
    String::from_utf8_lossy( &out.stdout ).into_owned(),
    String::from_utf8_lossy( &out.stderr ).into_owned(),
  )
}

// ---------- Feature: Super-App Aggregation (FT-*) ----------

/// FT-1: A representative command from each of the 5 Layer 2 crates
/// is found in the registry and dispatched (exit 0 or 2, never 1).
#[test]
fn ft1_all_five_l2_crates_contribute_commands()
{
  let cases : &[ ( &str, &str ) ] = &[
    ( ".kinds",        "claude_assets"  ),
    ( ".version.show", "claude_version" ),
    ( ".paths",        "claude_profile" ),
    ( ".claude",       "claude_runner"  ),
    ( ".project.show", "claude_storage" ),
  ];

  for ( cmd, crate_name ) in cases
  {
    let ( code, _, stderr ) = run_ast( &[ cmd ] );
    assert!(
      code == 0 || code == 2,
      "FT-1: {cmd} ({crate_name}) should exit 0 or 2, not {code}; stderr: {stderr}",
    );
  }
}

/// FT-2: `.status` resolves to `claude_version`'s system status. Storage's YAML
/// no longer defines `.status`: it became `.storage.show`, and `.status` survives
/// only as `clg`'s one-word shortcut, which `ast` doesn't rewrite. So
/// `claude_version` holds the only `.status` registration, with no first-wins
/// collision involved.
#[ test ]
fn ft2_status_resolves_to_claude_version()
{
  let ( code, stdout, stderr ) = run_ast( &[ ".status" ] );
  assert_eq!(
    code, 0,
    "FT-2: .status must exit 0 (version implementation); stderr: {stderr}",
  );
  assert!(
    stdout.contains( "Processes:" ) && !stdout.contains( "Storage:" ),
    "FT-2: .status must print claude_version's status, not storage's; got: {stdout}",
  );
}

/// FT-3: YAML-backed storage commands registered via `register_static_commands()`
/// are reachable through the PHF routine map.
#[test]
fn ft3_yaml_backed_commands_reachable()
{
  let export_dir = tempfile::TempDir::new().unwrap();
  let export_path = export_dir.path().join( "export_out" );
  let export_arg = format!( "output::{}", export_path.display() );

  let yaml_commands : Vec< Vec< &str > > = vec![
    vec![ ".project.show" ],
    vec![ ".storage.count" ],
    vec![ ".session.search", "query::test" ],
    vec![ ".session.export", "session_id::test", &export_arg ],
  ];

  for args in &yaml_commands
  {
    let ( code, _, stderr ) = run_ast( args );
    let label = args[ 0 ];
    assert!(
      code == 0 || code == 2,
      "FT-3: {label} (YAML-backed) should exit 0 or 2, not {code}; stderr: {stderr}",
    );
  }
}

/// FT-4: `.claude` in `ast` context routes to `claude_stub_routine`,
/// printing a redirect message instead of executing Claude Code.
#[test]
fn ft4_claude_stub_prints_redirect()
{
  let ( code, stdout, stderr ) = run_ast( &[ ".claude" ] );
  assert_eq!(
    code, 0,
    "FT-4: .claude should exit 0; stderr: {stderr}",
  );
  assert!(
    stdout.contains( "For Claude Code execution, use clr directly." ),
    "FT-4: .claude stdout must contain redirect message; got: {stdout}",
  );
}

/// FT-5: Storage's pre-`.subject.verb` command names are gone from `ast`: each
/// exits 1 with unilang's unknown-command error. `ast` has no shortcut rewrite,
/// so the ones `clg` keeps as one-word shortcuts (`.show`, `.count`, `.search`,
/// `.projects`) don't resolve here either.
#[ test ]
fn ft5_former_storage_names_not_found()
{
  let former_names = [
    ".show", ".projects", ".count", ".search", ".export",
    ".project.path", ".session.dir", ".session.ensure",
  ];

  for name in former_names
  {
    let ( code, _, stderr ) = run_ast( &[ name ] );
    assert_eq!( code, 1, "FT-5: {name} must exit 1 (not found); stderr: {stderr}" );
    assert!(
      stderr.contains( &format!( "The command '{name}' was not found" ) ),
      "FT-5: {name} must fail as an unknown command; got: {stderr}",
    );
  }
}

/// FT-6: `ast .help`'s "Storage Query" group lists exactly the storage commands
/// `register_static_commands()` routes, under their canonical names, in
/// subject order. No former name or shortcut is listed, and nothing `ast`
/// doesn't dispatch.
#[ test ]
fn ft6_help_storage_query_lists_routed_storage_commands()
{
  let ( code, stdout, stderr ) = run_ast( &[ ".help" ] );
  assert_eq!( code, 0, "FT-6: .help must exit 0; stderr: {stderr}" );

  let listed : Vec< &str > = stdout
    .lines()
    .skip_while( | line | line.trim() != "Storage Query" )
    .skip( 1 )
    .take_while( | line | !line.trim().is_empty() )
    .filter_map( | line | line.split_whitespace().next() )
    .collect();
  let routed = [
    ".storage.show", ".storage.count",
    ".project.list", ".project.show", ".project.locate", ".project.exists",
    ".session.show", ".session.search", ".session.export",
    ".session_dir.locate", ".session_dir.ensure",
  ];
  assert_eq!( listed, routed, "FT-6: Storage Query must list the routed storage commands; help:\n{stdout}" );
}

// ---------- Invariant: Aggregation Completeness (IC-*) ----------

/// IC-1: Compilation of `ast` with `--features enabled` proves
/// `register_commands()` exists in all 5 L2 crates (type-system enforcement).
/// Runtime dispatch proves the commands are reachable (exit != 1).
#[test]
fn ic1_register_commands_contract()
{
  let crate_commands : &[ ( &str, &str ) ] = &[
    ( ".kinds",        "claude_assets"  ),
    ( ".ps",           "claude_version" ),
    ( ".accounts",     "claude_profile" ),
    ( ".claude",       "claude_runner"  ),
    ( ".project.list", "claude_storage" ),
  ];

  for ( cmd, crate_name ) in crate_commands
  {
    let ( code, _, stderr ) = run_ast( &[ cmd ] );
    assert_ne!(
      code, 1,
      "IC-1: {cmd} ({crate_name}) must not exit 1 (unknown command); stderr: {stderr}",
    );
  }
}

/// IC-2: Every command in the `register_static_commands()` PHF map is
/// registered in the `CommandRegistry`. None produce exit 1 (unknown command).
/// Every storage key carries a collision-free `.subject.verb` name, so each one
/// dispatches storage's own routine. `.session.show` gets its required
/// `session_id::`, because a missing argument also exits 1.
#[test]
fn ic2_no_orphan_yaml_commands()
{
  // Fix(BUG-001): `.project.path`/`.project.exists` were excluded here while the
  // PHF map carried mismatched keys (".path"/".exists") that never matched the
  // YAML names — the routines were compiled but unreachable.
  // Root cause: PHF keys drifted from the YAML command names they must mirror.
  // Why Not Caught: this very test documented the mismatch as an exclusion
  // instead of failing on it — the workaround made the suite green while the
  // commands stayed dead; no other test exercised the two routines end-to-end.
  // Fix Applied: PHF keys renamed to the canonical `.project.*` names (matching
  // claude_storage's YAML and its own standalone binary); both commands restored
  // to this coverage list.
  // Prevention: this test now covers every storage entry in the PHF map — a
  // future key/name drift fails here as exit 1 instead of hiding behind an
  // exclusion comment.
  // Pitfall: register_static_commands() silently skips PHF keys with no matching
  // YAML name — absence of a registration error is NOT evidence the command works.
  let export_dir = tempfile::TempDir::new().unwrap();
  let export_path = export_dir.path().join( "export_out" );
  let export_arg = format!( "output::{}", export_path.display() );

  let phf_commands : Vec< Vec< &str > > = vec![
    vec![ ".claude" ], vec![ ".claude.help" ],
    vec![ ".storage.show" ], vec![ ".storage.count" ],
    vec![ ".project.list" ], vec![ ".project.show" ], vec![ ".project.locate" ], vec![ ".project.exists" ],
    vec![ ".session.show", "session_id::test" ], vec![ ".session.search", "query::test" ],
    vec![ ".session.export", "session_id::test", &export_arg ],
    vec![ ".session_dir.locate" ], vec![ ".session_dir.ensure" ],
  ];

  for args in &phf_commands
  {
    let ( code, _, stderr ) = run_ast( args );
    let label = args[ 0 ];
    assert_ne!(
      code, 1,
      "IC-2: {label} must not exit 1 (orphan command); stderr: {stderr}",
    );
    assert!(
      !stderr.contains( "was not found" ),
      "IC-2: {label} must resolve to a registered command; stderr: {stderr}",
    );
  }
}

/// IC-3: `claude_journal_viewer::register_commands` is called inside `build_registry()`,
/// positioned after `claude_storage`'s call and before `register_static_commands()`.
/// Source-inspection only — and permanently so, not as a workaround: the hook is an
/// intentionally empty `pub fn register_commands( _registry ) {}` (the viewer's real
/// commands live in its own binary), so there is no dispatchable surface a behavioral
/// test could observe; wiring an empty hook can only be proven structurally. (An older
/// revision of this comment blamed BUG-015's `build_registry()` panic — that bug is
/// fixed; the source-inspection form is kept for the reason above, not because of it.)
#[test]
fn ic3_claude_journal_viewer_registered_in_build_registry()
{
  let src = std::fs::read_to_string( concat!( env!( "CARGO_MANIFEST_DIR" ), "/src/lib.rs" ) )
    .expect( "read src/lib.rs" );

  // Isolate build_registry()'s own function body first — a whole-file search for
  // "register_static_commands" would otherwise match that function's *definition*
  // (earlier in the file) before reaching build_registry()'s call site.
  let sig_pos = src.find( "fn build_registry" )
    .expect( "build_registry() definition not found in src/lib.rs" );
  let body_open = sig_pos + src[ sig_pos.. ].find( '{' ).expect( "build_registry() opening brace not found" );

  let mut depth = 0i32;
  let mut body_close = body_open;
  for ( offset, ch ) in src[ body_open.. ].char_indices()
  {
    match ch
    {
      '{' => depth += 1,
      '}' =>
      {
        depth -= 1;
        if depth == 0
        {
          body_close = body_open + offset;
          break;
        }
      },
      _ => {},
    }
  }
  let body = &src[ body_open..=body_close ];

  let storage_pos = body.find( "claude_storage::register_commands" )
    .expect( "claude_storage::register_commands call not found in build_registry() body" );
  let journal_pos = body.find( "claude_journal_viewer::register_commands" )
    .expect( "claude_journal_viewer::register_commands call not found in build_registry() body — Task 439 wiring missing" );
  let static_pos = body.find( "register_static_commands(" )
    .expect( "register_static_commands() call not found in build_registry() body" );

  assert!(
    storage_pos < journal_pos,
    "IC-3: claude_journal_viewer::register_commands must be called after claude_storage::register_commands",
  );
  assert!(
    journal_pos < static_pos,
    "IC-3: claude_journal_viewer::register_commands must be called before register_static_commands()",
  );
}

// ---------- Supplementary ----------

/// Validates the exit-code-1 contract: a genuinely unknown command MUST exit 1.
/// Without this, all "exit != 1" assertions in IC-1 and IC-2 would be vacuous
/// if the pipeline silently swallowed unknown commands with exit 0.
#[test]
fn unknown_command_exits_1()
{
  let ( code, _, _ ) = run_ast( &[ ".nonexistent_command_xyz" ] );
  assert_eq!(
    code, 1,
    "Unknown command must exit 1; got {code}",
  );
}
