//! Scan the home directory (or the directories given as arguments) and print a summary.
//! Read-only. `cargo run --release -p slimmy-scanner --example scan [-- <dir>...]`

use slimmy_core::model::ScanMode;
use slimmy_core::progress::{CancelToken, NoProgress};
use slimmy_core::units::format_bytes;
use slimmy_ecosystems::{Env, Registry};
use slimmy_scanner::{ScanOptions, scan};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let roots: Vec<std::path::PathBuf> = std::env::args().skip(1).map(Into::into).collect();
    let env = Env::from_process().ok_or("the home directory is unknown")?;
    let mut options = ScanOptions::default();
    if !roots.is_empty() {
        options.mode = ScanMode::Custom;
        options.roots = roots;
        options.include_global = false;
    }
    let report = scan(&options, &Registry::builtin(), &env, &NoProgress, &CancelToken::new())?;
    println!(
        "{} projects, {} global locations, {} files in {:.1} s ({} warnings)",
        report.projects.len(),
        report.global_caches.len(),
        report.files_scanned,
        report.duration_ms as f64 / 1000.0,
        report.warnings.len()
    );
    println!(
        "on disk {}  logical {}  shared {}  estimated: compression {}, duplicates {}, optional cleanup {}",
        format_bytes(report.totals.physical),
        format_bytes(report.totals.logical),
        format_bytes(report.totals.shared),
        format_bytes(report.estimate.compression),
        format_bytes(report.estimate.dedup),
        format_bytes(report.estimate.cleanup)
    );
    for summary in &report.by_ecosystem {
        println!(
            "  {:<12} {:>4} projects  {:>10} on disk  ~{:>10} compressible",
            summary.ecosystem,
            summary.projects,
            format_bytes(summary.size.physical),
            format_bytes(summary.estimate.compression)
        );
    }
    let mut targets: Vec<_> = report.targets().collect();
    targets.sort_by_key(|t| std::cmp::Reverse(t.size.physical));
    for target in targets.iter().take(15) {
        println!(
            "  {:>10}  ~{:>10}  {:<4} {}{} {}",
            format_bytes(target.size.physical),
            format_bytes(target.estimate.compression),
            target.tier.id(),
            target.rule,
            if target.active { " (in use)" } else { "" },
            target.path.display()
        );
    }
    Ok(())
}
