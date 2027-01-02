//! CLI command routines for `claude_storage`
//!
//! This module provides command routines that are registered with unilang
//! and called when users invoke CLI commands.
//!
//! ## Known Pitfalls
//!
//! ### Parameter Validation Consistency (Finding #010)
//!
//! **Issue**: Default parameter values do not prevent invalid input — parameters
//! with defaults still require explicit validation.
//!
//! **Solution**: All parameters with value constraints must have explicit
//! validation regardless of default values. Apply validation patterns
//! consistently across all command routines. A Boolean needs no check of its
//! own: unilang's parse takes `1`, `true` or `yes` and `0`, `false` or `no`, in
//! any case, and rejects anything else. Integer parameters (e.g. `min_entries::`,
//! `limit::`) must be validated as non-negative at point of use.
//!
//! **Prevention**: When adding new parameters, check existing command routines
//! for validation patterns and apply them consistently.
//!
//! ### Blank Values Reach Resolvers (BUG-657, BUG-658)
//!
//! **Issue**: The parser rejects a bare `path::`, but a quoted `""` or a
//! spaces-only value reaches the routine, and a resolver with a catch-all arm
//! turns it into a target: the cwd, the storage's own `projects/`, or every session.
//!
//! **Solution**: Read `StoragePath` parameters through `storage_path_param`,
//! `ProjectId` through `project_id_param` and `SessionId` through
//! `session_id_param`; each rejects a blank value before it is resolved.
//!
//! **Prevention**: Never read these parameters with `cmd.get_string`, and test an
//! empty value as `param::""`, which reaches the routine, not as `param::`.
// BUG-657 — Known Pitfalls: blank values reach resolvers
// BUG-658 — Known Pitfalls: blank values reach resolvers
// BUG-668 — Finding #010: a Boolean takes unilang's six spellings, not only `0`/`1`

mod storage;
mod scope;
mod status;
mod show;
mod count;
mod search;
mod export;
mod projects;
mod session;
mod usage;
mod rollup;
mod cost;
mod exit_code;

// The six modules below are `#[ doc( hidden ) ] pub` rather than private
// because their units are exercised by integration tests, and every test in
// this crate lives under `tests/` — which links the library as an external
// consumer and therefore cannot see a private module. `doc( hidden )` is the
// distinction that matters: these are reachable, not supported. Nothing
// outside `tests/` should import them, and the real public surface stays the
// `pub use` list below.
//
// Do not "clean up" these back to private without first moving the
// corresponding tests, or the test files stop compiling.

#[ doc( hidden ) ]
pub mod color;
#[ doc( hidden ) ]
pub mod format;
#[ doc( hidden ) ]
pub mod liveness;
#[ doc( hidden ) ]
pub mod field_selector;
#[ doc( hidden ) ]
pub mod projects_overview;
#[ doc( hidden ) ]
pub mod tail;

pub use storage::parse_project_parameter;
pub use format::truncate_if_needed;
pub use projects::{ Conversation, projects_routine };
pub use status::status_routine;
pub use show::{ project_show_routine, session_show_routine };
pub use count::count_routine;
pub use search::search_routine;
pub use export::export_routine;
pub use session::{ project_path_routine, project_exists_routine, session_dir_routine, session_ensure_routine, session_path_routine };
pub use tail::tail_routine;
pub use usage::usage_routine;
pub use rollup::rollup_routine;
pub use cost::cost_routine;
pub( crate ) use exit_code::failure_exit_code;
