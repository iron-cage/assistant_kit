//! Command handlers: one function per `claude_profile` CLI command.
//!
//! Each handler receives a `VerifiedCommand` and `ExecutionContext` and returns
//! `Result<OutputData, ErrorData>`. Handlers are registered via
//! [`register_commands()`](crate::register_commands) in `lib.rs`;
//! the binary-specific `.` handler is registered inline in `build_registry()` in `lib.rs`.
//!
//! # Note on `needless_pass_by_value`
//!
//! Every handler takes `VerifiedCommand` by value because the `CommandRoutine`
//! type alias requires ownership.

pub( crate ) mod cmd_args;
pub( crate ) mod cmd_context;
mod credentials;
mod accounts;
mod accounts_render;
mod accounts_help;
mod account_ops;
mod account_relogin;
mod account_renewal;
mod account_inspect;
mod account_inspect_render;
mod limits;
mod model;
mod models;
mod model_select;
mod provider_select;
mod profiles;
mod profile_ops;
mod token_paths;
mod dot;

pub use credentials::credentials_status_routine;
pub use accounts::accounts_view_routine;
pub use accounts_help::print_accounts_help;
pub use account_ops::{
  account_use_routine,
  account_save_routine,
  account_delete_routine,
};
pub use account_relogin::account_relogin_routine;
pub use account_renewal::account_renewal_routine;
pub use account_inspect::account_inspect_routine;
pub use limits::account_limits_routine;
pub use model::model_routine;
pub use models::models_routine;
pub use model_select::model_select_routine;
pub use provider_select::provider_select_routine;
pub use profiles::profiles_routine;
pub use profile_ops::{
  profile_save_routine,
  profile_delete_routine,
  profile_use_routine,
};
pub use token_paths::paths_routine;
pub use dot::dot_routine;
