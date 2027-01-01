//! `.usage` command — quota fetch, render, and live-monitor for all saved accounts.
//!
//! Public surface: `usage_routine` (command handler), `PreSwitchOutcome`,
//! `validate_imodel_str`, `validate_effort_str`, `validate_set_model`,
//! `pre_switch_touch_ctx`, `apply_post_switch_touch`, `attempt_expired_token_refresh`.

mod types;
mod fetch;
mod fetch_cache;
mod format;
mod sort;
mod sort_next;
mod stalest;
mod render;
mod render_sessions;
mod render_json;
mod render_tsv;
mod live;
mod subprocess;
mod refresh;
mod refresh_predicate;
mod touch;
mod params;
mod api_switch;
mod api_dispatch;
mod api;
pub( crate ) mod approx;
pub( crate ) mod forecast;

pub( crate ) use api::{
  validate_imodel_str, validate_effort_str, pre_switch_touch_ctx, apply_post_switch_touch,
  attempt_expired_token_refresh,
  PreSwitchOutcome,
};
pub( crate ) use types::{
  validate_set_model, map_model_shorthand,
  OPUS_MODEL_ID, SONNET_MODEL_ID, HAIKU_MODEL_ID,
};
pub( crate ) use fetch_cache::read_cached_quota;
// Fix(unify-accounts-usage-mutation): shared with `.accounts` (commands/accounts.rs),
//   which now calls this directly instead of carrying its own duplicated copy.
pub( crate ) use api_dispatch::handle_mutation_dispatch;
// Fix(audit-accounts-no-color): shared with `.accounts` (commands/accounts.rs), which
// registers no_color:: but previously never applied it — sole emoji→plain mapping.
// BUG-582 — `shared_session_warning` is shared the same way, so both views warn alike.
pub( crate ) use render::{ apply_no_color, shared_session_warning };
// Fix(BUG-605): shared with `.account.renewal` (commands/account_renewal.rs), which
// validates `at::` at write-time using the same parser `renewal_secs()` reads with.
pub( crate ) use format::parse_iso_secs;
pub use api::usage_routine;

// ── Test support ──────────────────────────────────────────────────────────────

#[ cfg( feature = "testing" ) ]
pub mod test_support;

// ── Test visibility bridge ─────────────────────────────────────────────────────

#[ cfg( feature = "testing" ) ]
pub mod test_bridge;


// Tests live in tests/usage/mod_tests.rs (integration tests via test_bridge).
