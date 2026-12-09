//! Docker as a first-class citizen, through its public interfaces only: the Engine API and
//! the `docker` command line. Slimmy never reads or writes Docker's own files (overlay2,
//! containerd, snapshotters, volume data).
//!
//! The rules this crate enforces everywhere:
//! * volumes are never part of a cleanup; removing one is a separate call that names it;
//! * nothing is ever removed with `force`, and never with a blanket prune;
//! * every resource is checked again, against fresh data, immediately before it is removed;
//! * sizes reported by Docker are reported as Docker's figures, not as measured free space;
//! * what Coolify manages is protected, and its own retention is left in charge.

pub mod analyze;
pub mod client;
pub mod contexts;
pub mod daemon_json;
pub mod execute;
pub mod model;
pub mod policy;

pub use analyze::analyze;
pub use client::Api;
pub use contexts::{Context, contexts};
pub use execute::Executor;
pub use model::{DockerReport, Protection};
pub use policy::{CleanupOptions, CleanupPlan, plan_cleanup};
