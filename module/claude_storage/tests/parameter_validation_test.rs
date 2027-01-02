//! Parameter Validation Tests
//!
//! The `.list` cases this file began with (Root Cause item 1, Fix Applied 1-2) left
//! with `.list` itself in task 633. `.project.list` validates the same parameters;
//! its `type::` and `min_entries::` rejections are covered in
//! `cli_cmd_project_list_test.rs` and `projects_command_test.rs`. BUG-658's reproducer,
//! a blank `path::`, `output::` or `project::` given to every reader, is documented on
//! its own test below.
//!
//! # Root Cause
//!
//! During manual testing of v1.3.0, we discovered that several CLI commands silently
//! accept invalid parameter values instead of returning clear error messages. This creates
//! user confusion and makes debugging difficult.
//!
//! Specifically:
//!
//! 1. **`.list type::invalid`** - The `type` parameter accepts ANY value without validation.
//!    The code has a catch-all `_` pattern in the match statement that treats all invalid
//!    values as "all", silently listing all projects instead of erroring.
//!
//! 2. **`.count target::invalid`** (Finding #009) - The `target` parameter accepts ANY string
//!    value without validation. Invalid values like "project" (singular) are processed with
//!    confusing errors instead of clear parameter validation messages.
//!
//! # Why Not Caught
//!
//! The existing test suite (55 tests) focused on:
//! - Valid parameter combinations
//! - Functional correctness
//! - Integration workflows
//!
//! But did NOT test:
//! - Invalid parameter value handling
//! - Error message clarity
//! - Parameter value range validation
//!
//! The code relied on unilang's type checking (integer, string, boolean) but didn't add
//! application-level value validation on top of that.
//!
//! # Fix Applied
//!
//! 1. **`.list type::` validation**: Replace catch-all `_` pattern with explicit "all" case
//!    and error return for invalid values.
//!
//! 2. **`.list min_entries::` validation**: Add check to reject negative values.
//!
//! # Prevention
//!
//! ## Parameter Validation Policy
//!
//! All CLI commands must validate parameter values at the application level:
//!
//! 1. **Enum-like parameters** (type, target, etc): Explicitly list all valid values,
//!    error on anything else. Never use catch-all `_` patterns for parameter values.
//!
//! 2. **Error messages**: Always include:
//!    - What value was provided
//!    - Why it's invalid
//!    - What values are valid
//!
//!    Example: "Invalid type: foo. Valid values: uuid, path, all"
//!
//! 3. **Booleans** (`agent::`, `show_tree::`): Rely on unilang's Boolean type checking,
//!    which takes `1`/`true`/`yes` and `0`/`false`/`no` in any case and rejects the rest.
//!
//! # Pitfall to Avoid
//!
//! **Pitfall**: Using catch-all patterns (`_`) or silent clamping for parameter values.
//!
//! **Reality**: Users need clear feedback when they provide invalid parameter values.
//! Silent acceptance leads to:
//! - Confusion about why command behaves unexpectedly
//! - Difficulty debugging typos in parameter values
//! - Undocumented behavior (what does invalid value do?)
//!
//! **Lesson**: Validate ALL parameter values explicitly. Fail fast with clear error
//! messages. Don't silently accept or clamp invalid values without documentation.
// BUG-667 — `entry_type::`/`target::` take any case, and fail with the documented message
// BUG-668 — a Boolean takes six spellings, not only `0`/`1`
// BUG-669 — code spans in its doc comments showed stray backticks
#![ cfg( unix ) ]
// BUG-658 — reproducer for a blank `path::`, `output::` or `project::` given to every reader
// BUG-659 — reproducer: an empty value given to each reader; the empty-target test gives `target::""`

mod common;

use tempfile::TempDir;

/// Test that .session.show `entries::1` is accepted in content mode (Fix issue-022)
///
/// ## Root Cause
/// A prior "fix" (issue-008) added an error when `entries::1` was used in content
/// mode (content display && !`metadata_only`), intending to prevent silent-ignore of
/// the parameter. However, the YAML spec example 6 explicitly lists
/// `.show session_id::abc123 entries::1` as valid without `metadata::1`.
/// Content mode already displays all entries by default — `entries::1` is a valid
/// no-op in this context, not an invalid parameter combination.
///
/// ## Why Not Caught
/// The previous fix prioritised "no garbage parameters" over spec compliance.
/// The YAML examples were not checked against the implementation restriction.
///
/// ## Fix Applied
/// Removed the error block in `show_routine` (src/cli/mod.rs) that rejected
/// `entries::1` when not in metadata mode. `entries::1` in content mode is now
/// accepted as a no-op (content mode already shows all entries).
///
/// ## Prevention
/// Before adding an error for a parameter combination, verify that the YAML spec
/// examples do not show that combination as valid. YAML examples are authoritative —
/// they define the user-visible contract.
///
/// ## Pitfall
/// Over-correcting a "garbage parameter" issue by rejecting spec-valid combinations.
/// A no-op is always preferable to an error when the spec documents the combination.
// test_kind: bug_reproducer(issue-022)
#[ test ]
fn test_show_entries_accepted_in_content_mode()
{
  // session_id::test-session-id won't exist, so we get a project-not-found error,
  // but the key assertion is that the error is NOT about entries/metadata mode.
  // The empty root is what *guarantees* it won't exist — against the developer's
  // real `~/.claude/` that premise would only be probable.
  let root = TempDir::new().unwrap();

  let output = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .args( [ ".session.show", "session_id::test-session-id", "show_entries::1" ] )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  let stderr = String::from_utf8_lossy( &output.stderr );
  let stdout = String::from_utf8_lossy( &output.stdout );
  let combined = format!( "{stderr}{stdout}" );

  // The command will fail (session not found / project not found) but must NOT
  // fail with "entries only works in metadata mode"
  assert!(
    !combined.contains( "entries" ) || !combined.contains( "metadata mode" ),
    "entries::1 must NOT be rejected as invalid in content mode. Got: {combined}"
  );
}

/// Test that .session.show entries works correctly in metadata mode
#[ test ]
fn test_show_entries_works_in_metadata_mode()
{
  // This test verifies that entries::1 IS accepted when in metadata mode
  // We expect this to fail for a different reason (session not found),
  // NOT because of parameter validation. The empty root is what makes
  // "session not found" a guarantee rather than an assumption about the machine.

  let root = TempDir::new().unwrap();

  let output = common::clg_cmd()
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .args( [ ".session.show", "session_id::test-session-id", "show_metadata::1", "show_entries::1" ] )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  let stderr = String::from_utf8_lossy( &output.stderr );
  let stdout = String::from_utf8_lossy( &output.stdout );
  let combined = format!( "{stderr}{stdout}" );

  // Should fail because session doesn't exist, NOT because of parameter validation
  assert!(
    !output.status.success(),
    "Command should fail (session not found), but for different reason than parameter validation"
  );

  // Should NOT mention "entries" + "metadata" validation error
  let is_param_validation_error = combined.contains( "entries" ) && combined.contains( "metadata" ) && combined.contains( "only works" );

  assert!(
    !is_param_validation_error,
    "Should fail due to missing session, NOT parameter validation. Got: {combined}"
  );
}

/// Test .storage.count target parameter validation (Finding #009)
///
/// ## Root Cause
/// .count command accepts any string for target parameter without validation.
/// Invalid values like "project" (singular) or "foo" are silently processed,
/// causing confusing behavior or silent failures.
///
/// ## Why Not Caught
/// .count command has minimal test coverage. The existing tests only verify
/// valid target values (projects, sessions, entries). No tests checked invalid
/// values or error handling.
///
/// ## Fix Applied
/// Added explicit validation in `count_routine()` to check target parameter
/// against valid values (projects, sessions, entries). Returns clear error
/// message listing valid values when invalid target provided.
///
/// ## Prevention
/// All enumerated parameters must validate against allowed values at routine
/// entry. Return clear error messages that include:
/// - What value was provided
/// - List of valid values
/// - Parameter name
///
/// ## Pitfall
/// Don't assume unilang parser validates enum value constraints. Parser only
/// validates type (String), not value constraints. Application code must
/// validate enumerated parameter values explicitly.
// test_kind: bug_reproducer(issue-009)
#[ test ]
fn test_count_target_invalid_value()
{
  let output = common::clg_cmd()
    .args( [ ".storage.count", "target::invalid" ] )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  let stderr = String::from_utf8_lossy( &output.stderr );
  let stdout = String::from_utf8_lossy( &output.stdout );
  let combined = format!( "{stderr}{stdout}" );

  assert!(
    !output.status.success(),
    "Command should fail with invalid target. Got: {combined}"
  );

  assert!(
    combined.to_lowercase().contains( "invalid" ) &&
    combined.to_lowercase().contains( "target" ),
    "Error should mention invalid target. Got: {combined}"
  );
}

/// Test .storage.count target accepts valid values
#[ test ]
fn test_count_target_valid_values()
{
  // CLAUDE_STORAGE_ROOT isolation: see test_list_type_parameter_valid_values.

  // target::projects (default) - should always succeed
  let output = common::clg_cmd()
    .args( [ ".storage.count" ] )
    .env( "CLAUDE_STORAGE_ROOT", "/tmp/claude_tests_empty" )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  assert!( output.status.success(), "target::projects (default) should be valid" );

  // target::projects (explicit) - should succeed
  let output = common::clg_cmd()
    .args( [ ".storage.count", "target::projects" ] )
    .env( "CLAUDE_STORAGE_ROOT", "/tmp/claude_tests_empty" )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  assert!( output.status.success(), "target::projects should be valid" );

  // target::sessions — counts all sessions globally; no project required
  let output = common::clg_cmd()
    .args( [ ".storage.count", "target::sessions" ] )
    .env( "CLAUDE_STORAGE_ROOT", "/tmp/claude_tests_empty" )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  let stderr = String::from_utf8_lossy( &output.stderr );
  let stdout = String::from_utf8_lossy( &output.stdout );
  let combined = format!( "{stderr}{stdout}" );

  // target::sessions succeeds without project:: (counts across all projects)
  assert!(
    output.status.success(),
    "target::sessions must succeed without project:: parameter. Got: {combined}"
  );

  assert!(
    stdout.trim().parse::< u64 >().is_ok(),
    "target::sessions must output a bare integer. Got: {combined}"
  );

  // Must NOT produce an "invalid target" error
  assert!(
    !combined.to_lowercase().contains( "invalid" ) || !combined.to_lowercase().contains( "target" ),
    "Should not error on target validation. Got: {combined}"
  );
}

/// Test .storage.count target singular form (common typo)
#[ test ]
fn test_count_target_singular_form()
{
  let output = common::clg_cmd()
    .args( [ ".storage.count", "target::project" ] )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  let stderr = String::from_utf8_lossy( &output.stderr );
  let stdout = String::from_utf8_lossy( &output.stdout );
  let combined = format!( "{stderr}{stdout}" );

  assert!(
    !output.status.success(),
    "Command should fail with singular 'project'. Got: {combined}"
  );

  assert!(
    combined.contains( "project" ) && (combined.contains( "valid" ) || combined.contains( "projects" )),
    "Error should mention valid plural form 'projects'. Got: {combined}"
  );
}

/// Test .storage.count target empty value
///
/// Gives `target::""`, which reaches the target check; a bare `target::` is the parser's
/// own error, which a test asserting only a failure would accept as well.
#[ test ]
fn test_count_target_empty_value()
{
  let root = TempDir::new().unwrap();

  let output = common::clg_cmd()
    .args( [ ".storage.count", "target::\"\"" ] )
    .env( "CLAUDE_STORAGE_ROOT", root.path() )
    .current_dir( env!( "CARGO_MANIFEST_DIR" ) )
    .output()
    .expect( "Failed to execute command" );

  let stderr = String::from_utf8_lossy( &output.stderr );
  let stdout = String::from_utf8_lossy( &output.stdout );
  let combined = format!( "{stderr}{stdout}" );

  assert_eq!( output.status.code(), Some( 1 ), "Command should fail with empty target. Got: {combined}" );
  assert!(
    stderr.contains( "target must be " ),
    "The target check must reject the empty value. Got: {combined}"
  );
}

/// BUG-658 reproducer: a blank `path::`, `output::` or `project::` is rejected by
/// every command that reads one, never resolved to a target.
///
/// ## Root Cause
///
/// Every routine read the three parameters with `cmd.get_string` and passed the
/// value on. `resolve_path_parameter` keeps a value without `/` as a relative
/// path, so `""` named the cwd and `"   "` a directory named three spaces, and
/// `parse_project_parameter` made a UUID of it: `ProjectId::uuid( "" )` loads the
/// storage's own `projects/` directory. `.session_dir.ensure` created
/// `./-default_topic`, and `.session.export` wrote a file named three spaces.
///
/// ## Why Not Caught
///
/// The empty-value tests for the three parameters (`path::` EC-4, `project::`
/// EC-6, `output::` EC-5) passed the bare `param::`, which the parser rejects
/// before any routine runs, and accepted any error naming the parameter.
///
/// ## Fix Applied
///
/// Every `StoragePath` parameter is read through `storage_path_param` and every
/// `ProjectId` through `project_id_param`, at the top of the routine, and an
/// empty or spaces-only value is rejected with the type's documented error.
///
/// ## Prevention
///
/// One test gives an empty and a spaces-only value to every reader of the three
/// parameters, and asserts the documented error and that nothing was created.
///
/// ## Pitfall
///
/// A resolver with a catch-all arm turns a blank value into a target. An
/// empty-value test has to pass a value the parser lets through: `""`, not `param::`.
// test_kind: bug_reproducer(BUG-658)
#[ test ]
fn bug_658_blank_path_output_or_project_is_rejected_by_every_reader()
{
  const PATH : &str = "path must be non-empty";
  const PROJECT : &str = "project must be non-empty";
  const SESSION : &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
  // Each takes nothing but `path::` here.
  const PATH_COMMANDS : [ &str; 12 ] =
  [
    ".storage.show", ".storage.count", ".project.list", ".project.locate", ".project.exists",
    ".session_dir.locate", ".session_dir.ensure", ".session.locate", ".session.tail",
    ".usage.list", ".usage.aggregate", ".usage.price",
  ];

  let root = TempDir::new().unwrap();
  let cwd = TempDir::new().unwrap();
  common::write_path_project_session( root.path(), cwd.path(), SESSION, 2 );
  let session_id = format!( "session_id::{SESSION}" );

  // `""` reaches the routine as an empty string; three spaces, as argv `path::   `,
  // reach it quoted and untrimmed.
  for blank in [ "\"\"", "   " ]
  {
    let path = format!( "path::{blank}" );
    let output = format!( "output::{blank}" );
    let project = format!( "project::{blank}" );
    let mut runs : Vec< ( Vec< &str >, &str ) > = vec!
    [
      ( vec![ ".project.show", project.as_str() ], PROJECT ),
      ( vec![ ".session.show", session_id.as_str(), project.as_str() ], PROJECT ),
      ( vec![ ".storage.count", "target::entries", project.as_str() ], PROJECT ),
      ( vec![ ".session.search", "query::entry", project.as_str() ], PROJECT ),
      ( vec![ ".session.export", session_id.as_str(), "output::o", project.as_str() ], PROJECT ),
      ( vec![ ".project.list", "ids::1", project.as_str() ], PROJECT ),
      // Rejected though unused: without `ids::1`, `.project.list` ignores `project::`.
      ( vec![ ".project.list", project.as_str() ], PROJECT ),
      // Rejected though unused: `.session.search` defaults to `scope::global`.
      ( vec![ ".session.search", "query::entry", path.as_str() ], PATH ),
      ( vec![ ".session.show", session_id.as_str(), path.as_str() ], PATH ),
      ( vec![ ".session.export", session_id.as_str(), "output::o", path.as_str() ], PATH ),
      ( vec![ ".session.export", session_id.as_str(), output.as_str() ], PATH ),
    ];
    runs.extend( PATH_COMMANDS.iter().map( | command | ( vec![ *command, path.as_str() ], PATH ) ) );

    for ( args, message ) in runs
    {
      let out = common::clg_cmd()
        .env( "CLAUDE_STORAGE_ROOT", root.path() )
        .env( "CLAUDE_HOME", root.path() )
        .current_dir( cwd.path() )
        .args( &args )
        .output()
        .expect( "clg must run" );
      let stderr = common::stderr( &out );
      assert!(
        out.status.code() == Some( 1 ) && stderr.contains( message ),
        "`{}` must reject the blank value with exit 1 and `{message}`, got {:?}:\n{stderr}",
        args.join( " " ), out.status.code()
      );
    }
  }

  let left : Vec< _ > = std::fs::read_dir( cwd.path() ).unwrap()
    .map( | entry | entry.unwrap().file_name() )
    .collect();
  assert!( left.is_empty(), "a rejected command must create nothing in the cwd, found {left:?}" );
}

/// BUG-659 reproducer: an empty value given to each reader of `topic::`,
/// `session::`, `query::`, `session_id::` and `target::` reaches that reader's
/// own check, and is rejected with its message.
///
/// # Root Cause
///
/// The empty-value tests gave `param::` bare, which the parser rejects before
/// any routine runs, and asserted only a failure, some output, or an error
/// naming the parameter, all of which that parse error meets. EC-7 gave
/// spaces, which reach `.session.show`, but accepted any error naming the
/// session, which the lookup gives once the check is gone.
///
/// # Why Not Caught
///
/// No test ran with its check removed. Taken out one at a time, the empty
/// checks of `topic::` and `target::` failed no test at all.
///
/// # Fix Applied
///
/// The 15 tests give `param::""` (EC-7: spaces, against a storage root of its
/// own) and assert the routine's message. This test gives `""` to all ten
/// readers, and spaces where the value is trimmed.
///
/// # Prevention
///
/// An empty-value test asserts the message only its check produces, so it
/// fails when that check is removed.
///
/// # Pitfall
///
/// A failed run proves nothing about which check failed it: the parser's
/// error for a bare `param::` names the parameter too.
// test_kind: bug_reproducer(BUG-659)
#[ test ]
fn bug_659_empty_value_is_rejected_by_the_readers_own_check()
{
  const TOPIC : &str = "topic must be non-empty";
  const SESSION : &str = "session must be a non-empty UUID (no path separators)";
  const QUERY : &str = "query must be non-empty";
  const SESSION_ID : &str = "session_id must be non-empty";
  let root = TempDir::new().unwrap();
  let cwd = TempDir::new().unwrap();
  let path = format!( "path::{}", cwd.path().display() );

  let runs : Vec< ( Vec< &str >, &str ) > = vec!
  [
    ( vec![ ".project.locate", "topic::\"\"" ], TOPIC ),
    ( vec![ ".project.exists", "topic::\"\"" ], TOPIC ),
    ( vec![ ".session.tail", "topic::\"\"" ], TOPIC ),
    ( vec![ ".session_dir.locate", path.as_str(), "topic::\"\"" ], TOPIC ),
    ( vec![ ".session_dir.ensure", path.as_str(), "topic::\"\"" ], TOPIC ),
    ( vec![ ".session.locate", path.as_str(), "topic::\"\"" ], TOPIC ),
    ( vec![ ".session.locate", path.as_str(), "session::\"\"" ], SESSION ),
    ( vec![ ".session.locate", path.as_str(), "session::   " ], SESSION ),
    ( vec![ ".session.search", "query::\"\"" ], QUERY ),
    ( vec![ ".session.search", "query::   " ], QUERY ),
    ( vec![ ".session.show", "session_id::\"\"" ], SESSION_ID ),
    ( vec![ ".session.show", "session_id::   " ], SESSION_ID ),
    ( vec![ ".storage.count", "target::\"\"" ], "target must be " ),
  ];

  for ( args, message ) in runs
  {
    let out = common::clg_cmd()
      .env( "CLAUDE_STORAGE_ROOT", root.path() )
      .env( "CLAUDE_HOME", root.path() )
      .current_dir( cwd.path() )
      .args( &args )
      .output()
      .expect( "clg must run" );
    let stderr = common::stderr( &out );
    assert!(
      out.status.code() == Some( 1 ) && stderr.contains( message ),
      "`{}` must reach its own check: exit 1 and `{message}`, got {:?}:\n{stderr}",
      args.join( " " ), out.status.code()
    );
  }

  let left : Vec< _ > = std::fs::read_dir( cwd.path() ).unwrap()
    .map( | entry | entry.unwrap().file_name() )
    .collect();
  assert!( left.is_empty(), "a rejected command must create nothing in the cwd, found {left:?}" );
}
