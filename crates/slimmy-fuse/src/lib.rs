//! FUSE backend: serves a Slimmy store as a regular directory.
//!
//! The filesystem runs in its own process (`slimmy-fs`), separate from the daemon and from any
//! user interface, so that closing the desktop app, pausing automation or restarting the daemon
//! never interrupts access to files. Linux only; other platforms report it as unavailable.

pub mod control;
#[cfg(target_os = "linux")]
mod fs;
#[cfg(target_os = "linux")]
mod group;
pub mod mount;

#[cfg(target_os = "linux")]
pub use fs::{MountGuard, MountSettings, SlimFs, serve};
#[cfg(target_os = "linux")]
pub use group::serve_group;
