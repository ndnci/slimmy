//! Shared domain model for Slimmy: errors, configuration, size accounting, plans and progress.
//!
//! This crate has no platform or UI dependencies. The CLI, the daemon and the desktop all build
//! on the same types so that a number shown in one place means the same thing everywhere.

pub mod config;
pub mod error;
pub mod model;
pub mod paths;
pub mod plan;
pub mod progress;
pub mod units;

pub use config::Config;
pub use error::{Error, Result};
pub use progress::{CancelToken, Progress, ProgressSink};

/// Version of the Slimmy workspace, shared by every binary.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
