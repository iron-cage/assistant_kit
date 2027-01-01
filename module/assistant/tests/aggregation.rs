//! Super-app aggregation feature and invariant tests.
//!
//! ## Purpose
//!
//! Verify the behavioural requirements documented in:
//! - `docs/feature/001_super_app_aggregation.md` (FT-1 .. FT-9)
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
//! | `ft7_routed_storage_commands_reach_own_routine` | FT-7 | each storage key reaches its own routine |
//! | `ft8_usage_stays_profile_quota` | FT-8 | `.usage` stays `claude_profile`'s quota command |
//! | `ft9_help_tells_usage_commands_apart` | FT-9 | help tells `.usage` from the `.usage.*` tables |
//! | `ic1_register_commands_contract` | IC-1 | all 5 crates satisfy register_commands() |
//! | `ic2_no_orphan_yaml_commands` | IC-2 | every storage YAML command and runner stub reachable |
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

/// Run `ast <args>` in a fresh, empty temp HOME, return `(exit_code, stdout, stderr)`.
///
/// The temp HOME is also the working directory, so cwd-relative storage
/// commands (`.session_dir.ensure` creates its directory there) leave the
/// crate tree untouched.
fn run_ast( args : &[ &str ] ) -> ( i32, String, String )
{
  let home = tempfile::TempDir::new().unwrap();
  run_ast_in( home.path(), args )
}

/// Run `ast <args>` with `home` as both HOME and the working directory.
///
/// `CLAUDE_STORAGE_ROOT` is removed, so storage commands read `<home>/.claude`,
/// where `seed_session()` writes, and never an ambient storage root.
fn run_ast_in( home : &std::path::Path, args : &[ &str ] ) -> ( i32, String, String )
{
  assert_container();
  let out = std::process::Command::new(
    assert_cmd::cargo::cargo_bin!( "ast" )
  )
    .env( "HOME", home )
    .env_remove( "CLAUDE_STORAGE_ROOT" )
    .current_dir( home )
    .args( args )
    .output()
    .unwrap();

  (
    out.status.code().unwrap_or( -1 ),
    String::from_utf8_lossy( &out.stdout ).into_owned(),
    String::from_utf8_lossy( &out.stderr ).into_owned(),
  )
}

/// Each `- name:` in `claude_storage`'s command YAML with its `hint:`, in file order.
///
/// IC-2 and FT-9 read the YAML itself, so a storage command added there is
/// checked without anyone editing this file.
fn storage_yaml_commands() -> Vec< ( String, String ) >
{
  let path = concat!( env!( "CARGO_MANIFEST_DIR" ), "/../claude_storage/unilang.commands.yaml" );
  let yaml = std::fs::read_to_string( path ).unwrap_or_else( | e | panic!( "read {path}: {e}" ) );
  let mut commands : Vec< ( String, String ) > = Vec::new();
  for line in yaml.lines()
  {
    if let Some( name ) = quoted_value( line, "- name: \"" )
    {
      commands.push( ( name.to_string(), String::new() ) );
    }
    else if let Some( hint ) = quoted_value( line, "  hint: \"" )
    {
      let command = commands.last_mut().expect( "a `hint:` line follows its command's `- name:`" );
      command.1 = hint.to_string();
    }
  }
  commands
}

/// The text between `prefix` and the closing quote that ends `line`, when `line` has that shape.
fn quoted_value< 'a >( line : &'a str, prefix : &str ) -> Option< &'a str >
{
  line.strip_prefix( prefix ).and_then( | rest | rest.strip_suffix( '"' ) )
}

/// The entry lines under `group`'s heading in `ast .help`'s output, up to the
/// blank line that ends the group.
fn help_group< 'a >( help : &'a str, group : &str ) -> Vec< &'a str >
{
  help
  .lines()
  .skip_while( | line | line.trim() != group )
  .skip( 1 )
  .take_while( | line | !line.trim().is_empty() )
  .collect()
}

/// The line of `entries` whose first word is `name`, the command it describes.
fn help_entry< 'a >( entries : &[ &'a str ], name : &str ) -> Option< &'a str >
{
  entries.iter().copied().find( | line | line.split_whitespace().next() == Some( name ) )
}

/// `.usage.list`'s own table header word, captured from the real routine's output.
const USAGE_LIST_MARKER : &str = "Turns";
/// `.usage.aggregate`'s own table header word, captured from the real routine's output.
const USAGE_AGGREGATE_MARKER : &str = "Sessions";
/// `.usage.price`'s own table header word, captured from the real routine's output.
const USAGE_PRICE_MARKER : &str = "Conversation";
/// The assistant reply `seed_session()` writes. `.session.tail` prints it back.
const FIXTURE_REPLY : &str = "ft7 fixture reply";

/// Seed one session in `home`'s own project: a user prompt, then an assistant
/// reply with token usage.
///
/// It lands where storage looks for the working directory's project,
/// `<home>/.claude/projects/<encoded home>/<session_id>.jsonl`, so every
/// cwd-scoped storage command that `run_ast_in( home, … )` runs finds it.
fn seed_session( home : &std::path::Path, session_id : &str )
{
  let encoded = claude_storage::encode_path( home ).expect( "encode the fixture HOME" );
  let project = home.join( ".claude" ).join( "projects" ).join( encoded );
  std::fs::create_dir_all( &project ).expect( "create the fixture project directory" );
  let user = format!(
    concat!(
      r#"{{"type":"user","uuid":"u-000","parentUuid":null,"timestamp":"2025-01-01T00:00:00Z","#,
      r#""cwd":"{dir}","sessionId":"{id}","version":"2.0.0","gitBranch":"master","#,
      r#""userType":"human","isSidechain":false,"#,
      r#""message":{{"role":"user","content":"ft7 fixture prompt"}}}}"#,
    ),
    dir = home.display(),
    id = session_id,
  );
  let assistant = format!(
    concat!(
      r#"{{"type":"assistant","uuid":"a-m1","parentUuid":"u-000","timestamp":"2025-01-01T00:00:01Z","#,
      r#""cwd":"{dir}","sessionId":"{id}","version":"2.0.0","gitBranch":"master","#,
      r#""userType":"external","isSidechain":false,"requestId":"req_m1","#,
      r#""message":{{"role":"assistant","model":"claude-test","id":"m1","#,
      r#""content":[{{"type":"text","text":"{reply}"}}],"stop_reason":"end_turn","stop_sequence":null,"#,
      r#""usage":{{"input_tokens":20,"output_tokens":10,"#,
      r#""cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}"#,
    ),
    dir = home.display(),
    id = session_id,
    reply = FIXTURE_REPLY,
  );
  let path = project.join( format!( "{session_id}.jsonl" ) );
  std::fs::write( &path, format!( "{user}\n{assistant}\n" ) ).expect( "write the fixture session" );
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
/// `register_static_commands()` routes, all 16, under their canonical names, in
/// subject order. No former name or shortcut is listed, and nothing `ast`
/// doesn't dispatch. Task 638, Test Matrix T02.
#[ test ]
fn ft6_help_storage_query_lists_routed_storage_commands()
{
  let ( code, stdout, stderr ) = run_ast( &[ ".help" ] );
  assert_eq!( code, 0, "FT-6: .help must exit 0; stderr: {stderr}" );

  let group = help_group( &stdout, "Storage Query" );
  let listed : Vec< &str > = group.iter().filter_map( | line | line.split_whitespace().next() ).collect();
  let routed = [
    ".storage.show", ".storage.count",
    ".project.list", ".project.show", ".project.locate", ".project.exists",
    ".session.show", ".session.tail", ".session.search", ".session.export", ".session.locate",
    ".session_dir.locate", ".session_dir.ensure",
    ".usage.list", ".usage.aggregate", ".usage.price",
  ];
  assert_eq!( listed, routed, "FT-6: Storage Query must list the routed storage commands; help:\n{stdout}" );
}

/// FT-7: `.session.locate`, `.session.tail`, `.usage.list`, `.usage.aggregate` and
/// `.usage.price` each reach their own storage routine, run against one seeded
/// session. Each output must carry its own routine's marker and none of the
/// other 4's, so a key wired to a sibling's routine fails. Task 638, Test Matrix T03.
#[ test ]
fn ft7_routed_storage_commands_reach_own_routine()
{
  let home = tempfile::TempDir::new().unwrap();
  let session_id = "63800000-0000-4000-8000-000000000001";
  seed_session( home.path(), session_id );

  let session_file = format!( "{session_id}.jsonl" );
  let markers = [
    ( ".session.locate",  session_file.as_str() ),
    ( ".session.tail",    FIXTURE_REPLY ),
    ( ".usage.list",      USAGE_LIST_MARKER ),
    ( ".usage.aggregate", USAGE_AGGREGATE_MARKER ),
    ( ".usage.price",     USAGE_PRICE_MARKER ),
  ];
  for ( command, own ) in markers
  {
    let ( code, stdout, stderr ) = run_ast_in( home.path(), &[ command ] );
    assert_eq!( code, 0, "FT-7: {command} must exit 0 on the seeded session; stderr: {stderr}" );
    assert!( stdout.contains( own ), "FT-7: {command} must print its own marker {own:?}; got:\n{stdout}" );
    for ( other, marker ) in markers
    {
      assert!(
        other == command || !stdout.contains( marker ),
        "FT-7: {command} printed {other}'s marker {marker:?}; got:\n{stdout}",
      );
    }
  }
}

/// FT-8: `ast .usage` is still `claude_profile`'s live-quota command, not one of
/// storage's `.usage.*` tables. With no saved account it prints the profile's own
/// empty quota report and exits 0. Task 638, Test Matrix T04.
#[ test ]
fn ft8_usage_stays_profile_quota()
{
  let ( code, stdout, stderr ) = run_ast( &[ ".usage" ] );
  assert_eq!( code, 0, "FT-8: .usage must exit 0 with no saved account; stderr: {stderr}" );
  assert!( !stderr.contains( "was not found" ), "FT-8: .usage must stay registered; stderr: {stderr}" );
  assert!(
    stdout.contains( "Quota" ) && stdout.contains( "(no accounts configured)" ),
    "FT-8: .usage must print claude_profile's empty quota report; got:\n{stdout}",
  );
  for marker in [ USAGE_LIST_MARKER, USAGE_AGGREGATE_MARKER, USAGE_PRICE_MARKER ]
  {
    assert!(
      !stdout.contains( marker ),
      "FT-8: .usage printed a storage table ({marker:?}); got:\n{stdout}",
    );
  }
}

/// FT-9: `ast .help` tells the two kinds of usage command apart. Token & Model's
/// `.usage` entry says live quota, and each of Storage Query's `.usage.*` entries
/// carries its YAML `hint:`. Task 638, Test Matrix T05.
#[ test ]
fn ft9_help_tells_usage_commands_apart()
{
  let ( code, stdout, stderr ) = run_ast( &[ ".help" ] );
  assert_eq!( code, 0, "FT-9: .help must exit 0; stderr: {stderr}" );

  let quota = help_entry( &help_group( &stdout, "Token & Model" ), ".usage" );
  assert!(
    quota.is_some_and( | line | line.contains( "Show live rate-limit quota for all saved accounts" ) ),
    "FT-9: Token & Model's .usage must say live quota; help:\n{stdout}",
  );

  let storage = help_group( &stdout, "Storage Query" );
  let mut hints = storage_yaml_commands();
  hints.retain( | ( name, _ ) | name.starts_with( ".usage." ) );
  assert!( hints.len() >= 3, "FT-9: storage's YAML should define the 3 .usage.* commands; got {hints:?}" );
  for ( name, hint ) in &hints
  {
    assert!(
      help_entry( &storage, name ).is_some_and( | line | line.contains( hint.as_str() ) ),
      "FT-9: Storage Query's {name} must carry its YAML hint {hint:?}; help:\n{stdout}",
    );
  }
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

/// IC-2: every command `claude_storage` defines is reachable from `ast`. It
/// dispatches each `- name:` in `claude_storage`'s `unilang.commands.yaml`, plus
/// the runner stubs `.claude` and `.claude.help`, and none may exit 1 (unknown
/// command). The storage list is read from the YAML, so a command added there
/// without a routine key fails here. No `.journal.*` key is dispatched, since
/// `.journal.tail` and `.journal.serve` block. Commands with required parameters
/// get them, because a missing argument also exits 1. Task 638, Test Matrix T01.
#[ test ]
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

  let storage = storage_yaml_commands();
  assert!( storage.len() >= 16, "IC-2: expected at least 16 storage YAML commands, parsed {storage:?}" );

  let mut dispatched = vec![ vec![ ".claude".to_string() ], vec![ ".claude.help".to_string() ] ];
  for ( name, _ ) in storage
  {
    let required : Vec< String > = match name.as_str()
    {
      ".session.show"   => vec![ "session_id::test".to_string() ],
      ".session.search" => vec![ "query::test".to_string() ],
      ".session.export" => vec![ "session_id::test".to_string(), export_arg.clone() ],
      _                 => Vec::new(),
    };
    dispatched.push( core::iter::once( name ).chain( required ).collect::< Vec< String > >() );
  }

  for args in &dispatched
  {
    let argv : Vec< &str > = args.iter().map( String::as_str ).collect();
    let ( code, _, stderr ) = run_ast( &argv );
    let label = &args[ 0 ];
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
