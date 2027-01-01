//! Build script for `assistant`.
//!
//! Aggregates command YAML from Layer 2 crates that expose static YAML definitions:
//!   - `claude_runner`  — `module/claude_runner/claude.commands.yaml`  (`.claude`, `.claude.help`)
//!   - `claude_storage` — `module/claude_storage/unilang.commands.yaml`  (16 storage commands;
//!     `src/lib.rs`'s `register_static_commands()` routes all 16, so `ast` reaches every one)
//!
//! Manager and profile use programmatic registration via `register_commands()`
//! (hybrid approach — their YAML is metadata-only, not aggregated here).
//!
//! Generates `static_commands.rs` into `$OUT_DIR` for O(1) command lookup of
//! YAML-sourced commands at runtime.

use std::{ collections::HashMap, env, path::PathBuf };

// Fix(issue-build-dep-host-target-conflict): Use inline paths instead of crate constants.
// Root cause: importing claude_storage/claude_runner/claude_assets as build-deps forced Cargo
// to create a separate HOST-triple compilation unit for those crates. When Job 1 ran nextest
// from the package dir, the TARGET-triple fingerprint dirs were not yet created, causing
// "No such file or directory" on fresh target dirs.
// Pitfall: each crate uses a different YAML filename — claude_runner uses claude.commands.yaml
// (not unilang.commands.yaml), while claude_assets and claude_storage use unilang.commands.yaml.
const ASSETS_YAML  : &str = concat!( env!( "CARGO_MANIFEST_DIR" ), "/../claude_assets/unilang.commands.yaml" );
const RUNNER_YAML  : &str = concat!( env!( "CARGO_MANIFEST_DIR" ), "/../claude_runner/claude.commands.yaml" );
const STORAGE_YAML : &str = concat!( env!( "CARGO_MANIFEST_DIR" ), "/../claude_storage/unilang.commands.yaml" );
const JOURNAL_YAML : &str = concat!( env!( "CARGO_MANIFEST_DIR" ), "/../claude_journal_viewer/claude_journal.commands.yaml" );

fn main()
{
  println!( "cargo:rerun-if-changed=build.rs" );
  println!( "cargo:rerun-if-changed={ASSETS_YAML}" );
  println!( "cargo:rerun-if-changed={RUNNER_YAML}" );
  println!( "cargo:rerun-if-changed={STORAGE_YAML}" );
  println!( "cargo:rerun-if-changed={JOURNAL_YAML}" );

  if env::var( "CARGO_FEATURE_ENABLED" ).is_ok()
  {
    generate_static_commands();
  }
}

/// Transform a simplified YAML argument (flat `optional`/`default`) into
/// unilang's nested `attributes` structure.
///
/// Mirrors the same transformation in `claude_storage/build.rs`.
fn transform_argument_attributes( arg_map : &mut serde_yaml::Mapping )
{
  let optional = arg_map
    .remove( serde_yaml::Value::String( "optional".to_string() ) )
    .and_then( | v | v.as_bool() )
    .unwrap_or( false );

  let default_val = arg_map
    .remove( serde_yaml::Value::String( "default".to_string() ) )
    .and_then( | v | match v
    {
      serde_yaml::Value::String( s )  => Some( s ),
      serde_yaml::Value::Number( n )  => Some( n.to_string() ),
      serde_yaml::Value::Bool( b )    => Some( b.to_string() ),
      _                               => None,
    } );

  let mut attributes = serde_yaml::Mapping::new();
  attributes.insert( serde_yaml::Value::String( "optional".to_string() ),    serde_yaml::Value::Bool( optional ) );
  attributes.insert( serde_yaml::Value::String( "sensitive".to_string() ),   serde_yaml::Value::Bool( false ) );
  attributes.insert( serde_yaml::Value::String( "interactive".to_string() ), serde_yaml::Value::Bool( false ) );
  attributes.insert( serde_yaml::Value::String( "multiple".to_string() ),    serde_yaml::Value::Bool( false ) );

  if let Some( default_str ) = default_val
  {
    attributes.insert(
      serde_yaml::Value::String( "default".to_string() ),
      serde_yaml::Value::String( default_str ),
    );
  }

  arg_map.insert(
    serde_yaml::Value::String( "attributes".to_string() ),
    serde_yaml::Value::Mapping( attributes ),
  );
}

/// Read a YAML file at `src_path`, transform its argument attributes, and write
/// the result to `$OUT_DIR/<out_name>`. Returns the relative filename.
fn transform_yaml( src_path : &str, out_name : &str, out_dir : &str ) -> String
{
  let content = std::fs::read_to_string( src_path )
    .unwrap_or_else( | e | panic!( "Failed to read {src_path}: {e}" ) );

  let mut commands : Vec< serde_yaml::Value > = serde_yaml::from_str( &content )
    .unwrap_or_else( | e | panic!( "Failed to parse {src_path}: {e}" ) );

  for command in &mut commands
  {
    if let Some( args ) = command.get_mut( "arguments" ).and_then( | v | v.as_sequence_mut() )
    {
      for arg in args
      {
        if let Some( map ) = arg.as_mapping_mut()
        {
          transform_argument_attributes( map );
        }
      }
    }
  }

  let temp_path = PathBuf::from( out_dir ).join( out_name );
  let yaml = serde_yaml::to_string( &commands )
    .unwrap_or_else( | e | panic!( "Failed to serialize {out_name}: {e}" ) );
  std::fs::write( &temp_path, yaml )
    .unwrap_or_else( | e | panic!( "Failed to write {out_name}: {e}" ) );

  out_name.to_string()
}

fn generate_static_commands()
{
  let out_dir = env::var( "OUT_DIR" ).expect( "OUT_DIR not set" );

  // Fix(BUG-003): sibling YAML files are absent in the cargo publish sandbox —
  // Cargo extracts only the assistant package to a temp dir, so the
  // concat!(env!("CARGO_MANIFEST_DIR"), "/../<sibling>/...") paths do not exist.
  // Generate an empty registry that compiles cleanly; normal workspace builds
  // always have the files present and generate the full registry.
  // See: task/assistant/bug/003_build_rs_sibling_path_publish_panic.md
  if !std::path::Path::new( RUNNER_YAML ).exists() || !std::path::Path::new( STORAGE_YAML ).exists()
  {
    generate_empty_static_commands( &out_dir );
    return;
  }

  // Transform YAML from Layer 2 YAML-based crates.
  // claude_version uses programmatic registration (no YAML file).
  let runner_yaml  = transform_yaml( RUNNER_YAML,  "claude_runner.yaml",  &out_dir );
  let storage_yaml = transform_yaml( STORAGE_YAML, "claude_storage.yaml", &out_dir );

  // Journal viewer YAML is optional — absent when claude_journal_viewer not present.
  let journal_yaml_enabled = std::path::Path::new( JOURNAL_YAML ).exists();
  let journal_yaml = if journal_yaml_enabled
  {
    transform_yaml( JOURNAL_YAML, "claude_journal.yaml", &out_dir )
  }
  else
  {
    String::new()
  };

  let mut modules = vec!
  [
    unilang::multi_yaml::ModuleConfig
    {
      name      : "claude_runner".to_string(),
      yaml_path : runner_yaml,
      prefix    : None,
      enabled   : true,
    },
    unilang::multi_yaml::ModuleConfig
    {
      name      : "claude_storage".to_string(),
      yaml_path : storage_yaml,
      prefix    : None,
      enabled   : true,
    },
  ];
  if journal_yaml_enabled
  {
    modules.push( unilang::multi_yaml::ModuleConfig
    {
      name      : "claude_journal_viewer".to_string(),
      yaml_path : journal_yaml,
      prefix    : None,
      enabled   : true,
    } );
  }

  let config = unilang::multi_yaml::AggregationConfig
  {
    base_dir            : PathBuf::from( &out_dir ),
    modules,
    global_prefix       : None,
    detect_conflicts    : true,
    env_overrides       : HashMap::new(),
    conflict_resolution : unilang::multi_yaml::ConflictResolutionStrategy::Fail,
    auto_discovery      : false,
    discovery_patterns  : vec![],
    namespace_isolation : unilang::multi_yaml::NamespaceIsolation
    {
      enabled     : false,
      separator   : ".".to_string(),
      strict_mode : false,
    },
  };

  let mut aggregator = unilang::multi_yaml::MultiYamlAggregator::new( config );

  match aggregator.aggregate()
  {
    Ok( () ) =>
    {
      let mut source = aggregator.generate_static_registry_source();

      // Fix(issue-unilang-show-version): inject missing field as in claude_storage/build.rs.
      if !source.contains( "show_version_in_help:" )
      {
        source = source.replace(
          "  auto_help_enabled: true,\n",
          "  auto_help_enabled: true,\n  show_version_in_help: true,\n",
        );
        source = source.replace(
          "  auto_help_enabled: false,\n",
          "  auto_help_enabled: false,\n  show_version_in_help: true,\n",
        );
      }

      let output_path = PathBuf::from( &out_dir ).join( "static_commands.rs" );
      std::fs::write( &output_path, &source )
        .expect( "Failed to write static_commands.rs" );

      println!( "cargo:warning=assistant: generated static command registry" );
    }
    Err( e ) => panic!( "Failed to aggregate commands: {e}" ),
  }
}

/// Generate an empty static command registry for the cargo publish sandbox.
///
/// During `cargo publish`, only the assistant package is present in the sandbox —
/// sibling crate YAML files are absent. Aggregating zero modules produces a valid
/// but empty `AGGREGATED_COMMANDS` map of the correct type; the package compiles
/// cleanly. Normal workspace builds never reach this path (YAML files present).
fn generate_empty_static_commands( out_dir : &str )
{
  let config = unilang::multi_yaml::AggregationConfig
  {
    base_dir            : PathBuf::from( out_dir ),
    modules             : vec![],
    global_prefix       : None,
    detect_conflicts    : false,
    env_overrides       : HashMap::new(),
    conflict_resolution : unilang::multi_yaml::ConflictResolutionStrategy::Fail,
    auto_discovery      : false,
    discovery_patterns  : vec![],
    namespace_isolation : unilang::multi_yaml::NamespaceIsolation
    {
      enabled     : false,
      separator   : ".".to_string(),
      strict_mode : false,
    },
  };

  let mut aggregator = unilang::multi_yaml::MultiYamlAggregator::new( config );
  aggregator.aggregate().expect( "Failed to create empty command aggregation" );
  let source = aggregator.generate_static_registry_source();
  let output_path = PathBuf::from( out_dir ).join( "static_commands.rs" );
  std::fs::write( &output_path, &source )
    .expect( "Failed to write empty static_commands.rs" );
}
