//! Print what Slimmy sees of the local Docker daemons, and what a cleanup would propose.
//! Read-only: `cargo run -p slimmy-docker --example report`.

use slimmy_core::config::Docker as DockerConfig;
use slimmy_docker::{CleanupOptions, analyze, contexts, plan_cleanup};

fn main() {
    let config = DockerConfig::default();
    for context in contexts() {
        println!("context {} ({}){}", context.name, context.host, if context.current { " [current]" } else { "" });
        match analyze(&context, &config) {
            Ok(report) => {
                println!("  engine {} on {}, driver {}", report.engine.version, report.engine.operating_system, report.engine.storage_driver);
                println!(
                    "  {} images, {} containers, {} volumes, {} networks, {} cache records, {} builders",
                    report.images.len(),
                    report.containers.len(),
                    report.volumes.len(),
                    report.networks.len(),
                    report.build_cache.len(),
                    report.builders.len()
                );
                println!("  totals {:?}", report.totals);
                println!("  coolify detected: {}", report.coolify.detected);
                println!("  advice {:?}", report.advice.iter().map(|a| a.id.as_str()).collect::<Vec<_>>());
                let all = CleanupOptions { images: true, stopped_containers: true, unused_networks: true, build_cache: true };
                let plan = plan_cleanup(&report, &config, all);
                println!(
                    "  a full cleanup would remove {} resources (about {} bytes), keep {}; build cache: {:?}",
                    plan.remove.len(),
                    plan.estimated_bytes,
                    plan.kept.len(),
                    plan.build_cache
                );
            }
            Err(error) => println!("  {error}"),
        }
    }
}
