//! Tests for `claude_profile` library-level exports.
//!
//! # Test Matrix
//!
//! | TC | Description | P/N |
//! |----|-------------|-----|
//! | TC-500 | `COMMANDS_YAML` is a non-empty path string ending in `.yaml` | P |
//! | TC-501 | `register_commands()` is callable and adds commands to a registry | P |
//! | TC-502 | all 11 explicitly-registered commands present (`.help` auto-registered = 12 total) | P |
//! | TC-503 | `.accounts`/`.usage` param-name sets match except the documented 14-legacy-toggle / `stalest::`+`max_age::` exceptions | P |

#[ cfg( feature = "enabled" ) ]
mod enabled
{
  use unilang::registry::CommandRegistry;

  #[ test ]
  fn tc500_commands_yaml_is_valid_path()
  {
    let path = claude_profile::COMMANDS_YAML;
    assert!( !path.is_empty(), "COMMANDS_YAML must not be empty" );
    // Use Path::extension() rather than str::ends_with(".yaml") — the latter triggers
    // clippy::case_sensitive_file_extension_comparisons on paths that may arrive with
    // uppercase extensions on case-insensitive file systems.
    assert!(
      std::path::Path::new( path ).extension().is_some_and( | ext | ext.eq_ignore_ascii_case( "yaml" ) ),
      "COMMANDS_YAML must end with .yaml: {path}"
    );
  }

  #[ test ]
  fn tc501_register_commands_callable()
  {
    let mut registry = CommandRegistry::new();
    claude_profile::register_commands( &mut registry );
    assert!( registry.command( ".accounts" ).is_some(), ".accounts must be registered" );
    assert!( registry.command( ".usage" ).is_some(), ".usage must be registered" );
    assert!( registry.command( ".paths" ).is_some(), ".paths must be registered" );
  }

  #[ test ]
  fn tc502_all_shared_commands_registered()
  {
    let mut registry = CommandRegistry::new();
    claude_profile::register_commands( &mut registry );
    let expected = [
      ".accounts",
      ".account.limits",
      ".account.save",
      ".account.use",
      ".account.delete",
      ".account.relogin",
      ".credentials.status",
      ".paths",
      ".usage",
    ];
    for name in &expected
    {
      assert!(
        registry.command( name ).is_some(),
        "command {name} must be registered"
      );
    }
  }

  // Fix(unify-accounts-usage-mutation) follow-up: filed after a documentation sweep found
  // repeated drift of the form "docs claim `.accounts` lacks param X" when `registry.rs`
  // actually registers it (just behaviorally gated). This test guards the mechanical
  // param-NAME-set contract Feature 037 established, so that drift is caught here instead
  // of only in prose. It is NOT a behavior test — param-level rejection vs. real-shared
  // behavior vs. accepted-unread is covered by `tests/cli/accounts_ft_test.rs`.
  #[ test ]
  fn tc503_accounts_usage_param_parity()
  {
    let mut registry = CommandRegistry::new();
    claude_profile::register_commands( &mut registry );
    let accounts = registry.command( ".accounts" ).expect( ".accounts must be registered" );
    let usage = registry.command( ".usage" ).expect( ".usage must be registered" );

    let accounts_params : std::collections::BTreeSet< &str > =
      accounts.arguments().iter().map( | a | a.name.as_str() ).collect();
    let usage_params : std::collections::BTreeSet< &str > =
      usage.arguments().iter().map( | a | a.name.as_str() ).collect();

    // The only two permitted asymmetries (Feature 037 Design; verified against `src/registry.rs`).
    // 14 legacy field-toggle REMOVED_TOGGLE stubs are `.accounts`-only — `.usage` never had
    // standalone field toggles to migrate away from.
    let accounts_only_allowed : std::collections::BTreeSet< &str > =
    [
      "current", "sub", "tier", "expires", "email", "display_name", "host",
      "role", "billing", "model", "uuid", "capabilities", "org_uuid", "org_name",
    ].into_iter().collect();
    // `stalest::`/`max_age::` (stale-first fetch reduction) are `.usage`-only — they require
    // live quota cache-age data `.accounts` never fetches.
    let usage_only_allowed : std::collections::BTreeSet< &str > =
      [ "stalest", "max_age" ].into_iter().collect();

    let accounts_only : std::collections::BTreeSet< &str > = accounts_params.iter()
    .filter( | p | !usage_params.contains( *p ) )
    .copied()
    .collect();
    let usage_only : std::collections::BTreeSet< &str > = usage_params.iter()
    .filter( | p | !accounts_params.contains( *p ) )
    .copied()
    .collect();

    assert_eq!(
      accounts_only, accounts_only_allowed,
      "`.accounts`-only param set changed — a param was added to or removed from `.accounts` \
       without a matching `.usage` registration (or vice versa) and without updating this test \
       and docs/feature/037_accounts_usage_param_unification.md's Design table together"
    );
    assert_eq!(
      usage_only, usage_only_allowed,
      "`.usage`-only param set changed — a param was added to or removed from `.usage` without \
       a matching `.accounts` registration (or vice versa) and without updating this test and \
       docs/feature/037_accounts_usage_param_unification.md's Design table together"
    );
  }
}
