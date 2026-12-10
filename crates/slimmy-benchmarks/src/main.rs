//! `slimmy-bench`: the reproducible benchmark runner. It measures, records the conditions it
//! measured under, and reports. It never estimates: a workload that cannot run here is
//! written down as skipped, with the reason.
//!
//! It measures with Unix facilities (resource usage of child processes, memory maps, FUSE), so
//! it runs on Linux and macOS; elsewhere it says so and stops.

#[cfg(unix)]
include!("runner.rs");

#[cfg(not(unix))]
fn main() -> std::process::ExitCode {
    eprintln!("slimmy-bench runs on Linux and macOS only");
    std::process::ExitCode::from(6)
}
