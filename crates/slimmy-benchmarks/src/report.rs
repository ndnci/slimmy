//! Turning result files into what people read: CSV for spreadsheets, a Markdown report with
//! every number and its conditions, and the charts.

use crate::build::WorkloadResult;
use crate::daily::{ChurnResult, IdleResult, ThreadsResult};
use crate::charts::{self, BuildRow, StorageRow, Theme, mib};
use crate::env::Environment;
use crate::fsops::FsResult;
use crate::stats::{Latency, Summary};
use crate::storage::{ConfigResult, CorpusResult};
use crate::{ResultFile, read_results};
use slimmy_core::{Error, Result};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The configuration shown in the headline chart: Slimmy's defaults.
fn headline(corpus: &CorpusResult) -> Option<&ConfigResult> {
    corpus.configs.iter().find(|c| c.config.codec == "zstd" && c.config.level == 3 && c.config.block_kib == 128)
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n']) { format!("\"{}\"", value.replace('"', "\"\"")) } else { value.to_string() }
}

fn csv_line(fields: &[String]) -> String {
    fields.iter().map(|f| csv_field(f)).collect::<Vec<_>>().join(",") + "\n"
}

fn seconds(ms: f64) -> String {
    if ms >= 10_000.0 {
        format!("{:.1} s", ms / 1000.0)
    } else if ms >= 1000.0 {
        format!("{:.2} s", ms / 1000.0)
    } else {
        format!("{ms:.0} ms")
    }
}

/// Median with the observed range: `12.3 (11.9–13.0)`.
fn spread(summary: &Summary, decimals: usize) -> String {
    if summary.n == 0 {
        return "—".into();
    }
    format!("{:.d$} ({:.d$}–{:.d$})", summary.median, summary.min, summary.max, d = decimals)
}

fn percentiles(latency: &Latency) -> String {
    if latency.samples == 0 { "—".into() } else { format!("{:.0} / {:.0} / {:.0}", latency.p50_us, latency.p95_us, latency.p99_us) }
}

fn environment_line(env: &Environment) -> String {
    format!(
        "Measured {} with Slimmy {} ({}{}) on {}, Linux {}, {} ({} threads), {:.0} GiB RAM, {}.",
        env.date,
        env.slimmy_version,
        env.git_commit,
        if env.git_dirty { ", uncommitted changes" } else { "" },
        env.os,
        env.kernel,
        env.cpu,
        env.cpu_threads,
        env.ram_bytes as f64 / 1_073_741_824.0,
        storage_line(env)
    )
}

/// `ssd, ext4` or `Samsung SSD 990 PRO ssd, btrfs`: only what is known.
fn storage_line(env: &Environment) -> String {
    let disk = [env.disk_model.as_str(), env.disk.as_str()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
    [disk.as_str(), env.filesystem.as_str()].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ")
}

/// `value (detail)`, or just the one that is known.
fn with_detail(value: &str, detail: &str) -> String {
    match (value.is_empty(), detail.is_empty()) {
        (false, false) => format!("{value} ({detail})"),
        (false, true) => value.to_string(),
        (true, _) => detail.to_string(),
    }
}

fn environment_table(env: &Environment, repetitions: usize) -> String {
    let mut out = String::from("| | |\n|---|---|\n");
    let mut row = |name: &str, value: String| {
        let _ = writeln!(out, "| {name} | {} |", value.replace('|', "\\|"));
    };
    row("Slimmy", format!("{} (commit `{}`{})", env.slimmy_version, env.git_commit, if env.git_dirty { ", with uncommitted changes" } else { "" }));
    row("Date", env.date.clone());
    row("OS", env.os.clone());
    row("Kernel", env.kernel.clone());
    row("CPU", format!("{} ({} threads, {})", env.cpu, env.cpu_threads, env.arch));
    row("RAM", format!("{:.1} GiB", env.ram_bytes as f64 / 1_073_741_824.0));
    row("Disk", with_detail(&env.disk_model, &env.disk));
    row("Filesystem", with_detail(&env.filesystem, &if env.mount_options.is_empty() { String::new() } else { format!("`{}`", env.mount_options) }));
    row("FUSE", env.fuse.clone());
    row("Repetitions", repetitions.to_string());
    for (tool, version) in &env.tools {
        row(tool, version.clone());
    }
    row(
        "Load average at the end (1, 5, 15 min)",
        format!("{:.2}, {:.2}, {:.2} on {} threads", env.load_average[0], env.load_average[1], env.load_average[2], env.cpu_threads),
    );
    row("Cache conditions", env.cache_conditions.clone());
    out
}

fn storage_csv(corpora: &[CorpusResult]) -> String {
    let mut out = csv_line(
        &[
            "corpus",
            "files",
            "logical_bytes",
            "original_physical_bytes",
            "codec",
            "level",
            "block_kib",
            "physical_bytes",
            "metadata_bytes",
            "stored_bytes",
            "compression_only_bytes",
            "dedup_only_bytes",
            "ratio",
            "saved_percent",
            "compress_mib_s_median",
            "compress_mib_s_min",
            "compress_mib_s_max",
            "decompress_mib_s_median",
            "decompress_mib_s_min",
            "decompress_mib_s_max",
            "import_cpu_ms_median",
            "read_cpu_ms_median",
            "peak_rss_mib_median",
            "write_amplification",
            "random_read_p50_us",
            "random_read_p95_us",
            "random_read_p99_us",
        ]
        .map(String::from),
    );
    for corpus in corpora {
        for c in &corpus.configs {
            out += &csv_line(&[
                corpus.name.clone(),
                corpus.files.to_string(),
                corpus.logical_bytes.to_string(),
                corpus.original_physical_bytes.to_string(),
                c.config.codec.clone(),
                c.config.level.to_string(),
                c.config.block_kib.to_string(),
                c.physical_bytes.to_string(),
                c.metadata_bytes.to_string(),
                c.stored_bytes.to_string(),
                c.compression_only_bytes.to_string(),
                c.dedup_only_bytes.to_string(),
                format!("{:.4}", c.ratio),
                format!("{:.2}", c.saved_percent),
                format!("{:.2}", c.compress_mib_s.median),
                format!("{:.2}", c.compress_mib_s.min),
                format!("{:.2}", c.compress_mib_s.max),
                format!("{:.2}", c.decompress_mib_s.median),
                format!("{:.2}", c.decompress_mib_s.min),
                format!("{:.2}", c.decompress_mib_s.max),
                format!("{:.1}", c.import_cpu_ms.median),
                format!("{:.1}", c.read_cpu_ms.median),
                format!("{:.1}", c.peak_rss_mib.median),
                c.write_amplification.map(|w| format!("{w:.3}")).unwrap_or_default(),
                format!("{:.1}", c.random_read.p50_us),
                format!("{:.1}", c.random_read.p95_us),
                format!("{:.1}", c.random_read.p99_us),
            ]);
        }
    }
    out
}

type FsMetric = (&'static str, &'static str, fn(&FsResult) -> String);

fn fs_metrics() -> Vec<FsMetric> {
    vec![
        ("Create 5 000 small files", "files/s", |r| spread(&r.create_small, 0)),
        ("Stat 5 000 files", "files/s", |r| spread(&r.stat_small, 0)),
        ("Read 5 000 small files, cold", "files/s", |r| spread(&r.read_small, 0)),
        ("Read 5 000 small files, 8 threads, cold", "files/s", |r| spread(&r.read_small_parallel, 0)),
        ("Delete 5 000 files", "files/s", |r| spread(&r.delete_small, 0)),
        ("Sequential write, 256 MiB + fsync", "MiB/s", |r| spread(&r.sequential_write, 0)),
        ("Sequential read, cold", "MiB/s", |r| spread(&r.sequential_read_cold, 0)),
        ("Sequential read, warm", "MiB/s", |r| spread(&r.sequential_read_warm, 0)),
        ("Random 4 KiB read, cold", "µs p50 / p95 / p99", |r| percentiles(&r.random_read_cold)),
        ("Random 4 KiB read, warm", "µs p50 / p95 / p99", |r| percentiles(&r.random_read_warm)),
        ("mmap random page touch, cold", "µs p50 / p95 / p99", |r| percentiles(&r.mmap_random_cold)),
        ("Launch an executable", "µs p50 / p95 / p99", |r| percentiles(&r.launch)),
    ]
}

fn fs_csv(results: &[FsResult]) -> String {
    let mut header = vec!["operation".to_string(), "unit".to_string()];
    header.extend(results.iter().map(|r| r.backend.id.clone()));
    let mut out = csv_line(&header);
    for (name, unit, value) in fs_metrics() {
        let mut line = vec![name.to_string(), format!("{unit}; median (min–max) or percentiles")];
        line.extend(results.iter().map(value));
        out += &csv_line(&line);
    }
    out
}

/// Column titles, then a line per row: the same cells go to CSV and to the Markdown table.
struct Sheet {
    titles: Vec<&'static str>,
    rows: Vec<Vec<String>>,
}

impl Sheet {
    fn csv(&self) -> String {
        let titles: Vec<String> = self.titles.iter().map(|t| t.to_string()).collect();
        std::iter::once(&titles).chain(&self.rows).map(|row| csv_line(row)).collect()
    }

    fn markdown(&self) -> String {
        let line = |cells: Vec<&str>| format!("| {} |\n", cells.join(" | "));
        let mut out = line(self.titles.clone()) + "|---|" + &"---:|".repeat(self.titles.len() - 1) + "\n";
        out.extend(self.rows.iter().map(|row| line(row.iter().map(String::as_str).collect())));
        out
    }
}

fn failure(error: &Option<String>) -> String {
    error.as_ref().map_or_else(String::new, |error| format!(" (failed: {})", error.replace('|', "\\|")))
}

fn idle_sheet(results: &[IdleResult]) -> Sheet {
    Sheet {
        titles: vec![
            "Folders mounted",
            "Written, KiB/s",
            "Wake-ups per second",
            "CPU, % of one core",
            "Memory, MiB",
            "Flushes of the disk per second",
            "`fsync` of another program, µs (p50 / p95 / p99)",
        ],
        rows: results
            .iter()
            .map(|r| {
                vec![
                    format!("{}{}", r.folders, failure(&r.error)),
                    spread(&r.written_kib_s, 1),
                    spread(&r.wakeups_s, 1),
                    spread(&r.cpu_percent, 2),
                    spread(&r.memory_mib, 1),
                    spread(&r.disk_flushes_s, 1),
                    percentiles(&r.sync),
                ]
            })
            .collect(),
    }
}

fn churn_sheet(results: &[ChurnResult]) -> Sheet {
    let mut rows = Vec::new();
    for r in results {
        let label = &r.backend.label;
        for (index, rebuild) in r.rebuilds.iter().enumerate() {
            let written = rebuild.written_bytes.map_or("—".into(), mib);
            rows.push(vec![format!("{label}, rebuild {}", index + 1), seconds(rebuild.wall_ms), mib(rebuild.disk_bytes), written]);
        }
        if let Some((ms, bytes)) = r.compact_ms.zip(r.compacted_bytes) {
            rows.push(vec![format!("{label}, `compact`"), seconds(ms), mib(bytes), "—".into()]);
        }
        if r.error.is_some() {
            rows.push(vec![format!("{label}{}", failure(&r.error)), "—".into(), "—".into(), "—".into()]);
        }
    }
    Sheet { titles: vec!["Step", "Duration", "On disk afterwards", "Sent to storage"], rows }
}

fn threads_sheet(results: &[ThreadsResult]) -> Sheet {
    let rows = results.iter().map(|r| {
        vec![format!("{}{}", r.backend.label, failure(&r.error)), r.threads.to_string(), spread(&r.first, 0), spread(&r.again, 0)]
    });
    Sheet { titles: vec!["Backend", "Threads", "First read, files/s", "Same files again, files/s"], rows: rows.collect() }
}

fn build_csv(workloads: &[WorkloadResult]) -> String {
    let mut out = csv_line(
        &[
            "workload",
            "status",
            "backend",
            "step",
            "repetitions",
            "wall_ms_median",
            "wall_ms_min",
            "wall_ms_max",
            "wall_ms_mad",
            "cpu_ms_median",
            "max_rss_mib_median",
            "relative_to_original",
            "error",
        ]
        .map(String::from),
    );
    for workload in workloads {
        if workload.runs.is_empty() {
            out += &csv_line(
                &[workload.workload.clone(), workload.status.clone()].into_iter().chain(std::iter::repeat_n(String::new(), 11)).collect::<Vec<_>>(),
            );
        }
        for run in &workload.runs {
            for step in &run.steps {
                out += &csv_line(&[
                    workload.workload.clone(),
                    workload.status.clone(),
                    run.backend.id.clone(),
                    step.name.clone(),
                    step.wall_ms.n.to_string(),
                    format!("{:.1}", step.wall_ms.median),
                    format!("{:.1}", step.wall_ms.min),
                    format!("{:.1}", step.wall_ms.max),
                    format!("{:.1}", step.wall_ms.mad),
                    format!("{:.1}", step.cpu_ms.median),
                    format!("{:.1}", step.max_rss_mib.median),
                    relative(workload, &run.backend.id, &step.name).map(|r| format!("{r:.3}")).unwrap_or_default(),
                    run.error.clone().unwrap_or_default(),
                ]);
            }
        }
    }
    out
}

fn median_of(workload: &WorkloadResult, backend: &str, step: &str) -> Option<f64> {
    workload.runs.iter().find(|r| r.backend.id == backend)?.steps.iter().find(|s| s.name == step).map(|s| s.wall_ms.median)
}

/// Wall time of a step on `backend` over the same step on the original filesystem.
fn relative(workload: &WorkloadResult, backend: &str, step: &str) -> Option<f64> {
    let original = median_of(workload, "original", step)?;
    (original > 0.0).then(|| median_of(workload, backend, step).map(|value| value / original))?
}

fn storage_markdown(corpora: &[CorpusResult]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "### Summary (Slimmy defaults: zstd 3, 128 KiB blocks)\n");
    let _ = writeln!(out, "| Corpus | Files | Logical | On disk before | In a Slimmy store | Saved |\n|---|---:|---:|---:|---:|---:|");
    let (mut before, mut after) = (0u64, 0u64);
    for corpus in corpora {
        if let Some(c) = headline(corpus) {
            before += corpus.original_physical_bytes;
            after += c.physical_bytes;
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {:.1} % |",
                corpus.name,
                corpus.files,
                mib(corpus.logical_bytes),
                mib(corpus.original_physical_bytes),
                mib(c.physical_bytes),
                c.saved_percent
            );
        }
    }
    if before > 0 && corpora.len() > 1 {
        let _ =
            writeln!(out, "| **Total** | | | **{}** | **{}** | **{:.1} %** |", mib(before), mib(after), (1.0 - after as f64 / before as f64) * 100.0);
    }
    let _ = writeln!(out, "\n\"On disk\" is allocated blocks, each inode counted once. The store figure includes its index and log.\n");
    let _ = writeln!(out, "### Compression alone, deduplication alone, both\n");
    let _ = writeln!(out, "Block data only (no index or log), for zstd 3 with 128 KiB blocks. Deduplication is by block content.\n");
    let _ = writeln!(out, "| Corpus | Logical | Compression only | Deduplication only | Both |\n|---|---:|---:|---:|---:|");
    for corpus in corpora {
        if let Some(c) = headline(corpus) {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                corpus.name,
                mib(corpus.logical_bytes),
                mib(c.compression_only_bytes),
                mib(c.dedup_only_bytes),
                mib(c.stored_bytes)
            );
        }
    }
    for corpus in corpora {
        let _ = writeln!(out, "\n### {}\n", corpus.name);
        if !corpus.description.is_empty() {
            let _ = writeln!(out, "{}\n", corpus.description);
        }
        let _ = writeln!(
            out,
            "{} files, {} logical, {} allocated on the original filesystem.\n",
            corpus.files,
            mib(corpus.logical_bytes),
            mib(corpus.original_physical_bytes)
        );
        let _ = writeln!(
            out,
            "| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
        );
        for c in &corpus.configs {
            let codec = match c.config.codec.as_str() {
                "zstd" => format!("zstd {}", c.config.level),
                "none" => "none (dedup only)".to_string(),
                other => other.to_string(),
            };
            let _ = writeln!(
                out,
                "| {codec} | {} KiB | {} | {} | {:.2} | {:.1} % | {} | {} | {} | {} / {} | {:.0} MiB | {} |",
                c.config.block_kib,
                mib(c.physical_bytes),
                mib(c.metadata_bytes),
                c.ratio,
                c.saved_percent,
                spread(&c.compress_mib_s, 0),
                spread(&c.decompress_mib_s, 0),
                percentiles(&c.random_read),
                seconds(c.import_cpu_ms.median),
                seconds(c.read_cpu_ms.median),
                c.peak_rss_mib.median,
                c.write_amplification.map(|w| format!("{w:.2}×")).unwrap_or_else(|| "—".into())
            );
        }
    }
    out
}

fn fs_markdown(results: &[FsResult]) -> String {
    let mut out = String::from("| Operation | Unit |");
    for r in results {
        let _ = write!(out, " {} |", r.backend.label);
    }
    out += "\n|---|---|";
    out += &"---:|".repeat(results.len());
    out.push('\n');
    for (name, unit, value) in fs_metrics() {
        let _ = write!(out, "| {name} | {unit} |");
        for r in results {
            let _ = write!(out, " {} |", if r.error.is_some() { "failed".to_string() } else { value(r) });
        }
        out.push('\n');
    }
    for r in results.iter().filter(|r| r.error.is_some()) {
        let _ = writeln!(out, "\n{} failed: {}", r.backend.label, r.error.as_deref().unwrap_or(""));
    }
    out
}

fn build_markdown(workloads: &[WorkloadResult]) -> String {
    let mut out = String::new();
    for workload in workloads {
        let _ = writeln!(out, "### {}\n", workload.title);
        if workload.runs.is_empty() {
            let _ = writeln!(out, "Not measured — {}.\n", workload.status);
            continue;
        }
        let _ = writeln!(
            out,
            "Managed directory: `{}`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.\n",
            workload.managed
        );
        let mut steps: Vec<&str> = Vec::new();
        for run in &workload.runs {
            for step in &run.steps {
                if !steps.contains(&step.name.as_str()) {
                    steps.push(&step.name);
                }
            }
        }
        out += "| Step |";
        for run in &workload.runs {
            let _ = write!(out, " {} |", run.backend.label);
        }
        out += "\n|---|";
        out += &"---:|".repeat(workload.runs.len());
        out.push('\n');
        for step in &steps {
            let _ = write!(out, "| {step} |");
            for run in &workload.runs {
                match run.steps.iter().find(|s| s.name == *step) {
                    Some(s) => {
                        let ratio = if run.backend.id == "original" {
                            String::new()
                        } else {
                            relative(workload, &run.backend.id, step).map(|r| format!(" [{r:.2}×]")).unwrap_or_default()
                        };
                        let _ = write!(out, " {} ({}–{}){ratio} |", seconds(s.wall_ms.median), seconds(s.wall_ms.min), seconds(s.wall_ms.max));
                    }
                    None => out += " — |",
                }
            }
            out.push('\n');
        }
        out += "| Directory on disk afterwards |";
        for run in &workload.runs {
            let _ = write!(out, " {} for {} logical |", mib(run.physical_bytes), mib(run.logical_bytes));
        }
        out.push('\n');
        for run in workload.runs.iter().filter(|r| r.error.is_some()) {
            let _ = writeln!(out, "\n{}: {}", run.backend.label, run.error.as_deref().unwrap_or(""));
        }
        out.push('\n');
    }
    out
}

fn storage_rows(corpora: &[CorpusResult]) -> Vec<StorageRow> {
    let mut rows: Vec<StorageRow> = corpora
        .iter()
        .filter_map(|corpus| {
            headline(corpus).map(|c| StorageRow {
                label: corpus.name.clone(),
                detail: format!("{} files", corpus.files),
                original_bytes: corpus.original_physical_bytes,
                slimmy_bytes: c.physical_bytes,
            })
        })
        .collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.original_bytes));
    rows
}

fn build_groups(workloads: &[WorkloadResult]) -> Vec<(String, Vec<BuildRow>)> {
    workloads
        .iter()
        .filter_map(|workload| {
            let original = workload.runs.iter().find(|r| r.backend.id == "original")?;
            let rows: Vec<BuildRow> = original
                .steps
                .iter()
                .map(|step| BuildRow {
                    label: step.name.clone(),
                    reference: seconds(step.wall_ms.median),
                    uncompressed: relative(workload, "fuse-none", &step.name),
                    compressed: relative(workload, "fuse-zstd-3", &step.name),
                })
                .collect();
            (!rows.is_empty() && rows.iter().any(|r| r.uncompressed.is_some() || r.compressed.is_some())).then(|| (workload.title.clone(), rows))
        })
        .collect()
}

/// Render a PNG next to an SVG when a converter is installed. Returns the PNG's path.
fn rasterize(svg: &Path) -> Option<PathBuf> {
    let png = svg.with_extension("png");
    let ok = |command: &mut std::process::Command| {
        command.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
    };
    let done = (slimmy_platform::which("rsvg-convert").is_some()
        && ok(std::process::Command::new("rsvg-convert").args(["-z", "2", "-o"]).arg(&png).arg(svg)))
        || (slimmy_platform::which("inkscape").is_some()
            && ok(std::process::Command::new("inkscape")
                .arg(svg)
                .arg("--export-type=png")
                .arg("--export-dpi=192")
                .arg("--export-filename")
                .arg(&png)));
    (done && png.exists()).then_some(png)
}

/// Generate every report from the result files found in `results`.
pub fn generate(results: &Path, assets: &Path) -> Result<Vec<PathBuf>> {
    let storage: Option<ResultFile<Vec<CorpusResult>>> = read_results(results, "storage.json");
    let fs: Option<ResultFile<Vec<FsResult>>> = read_results(results, "fs.json");
    let build: Option<ResultFile<Vec<WorkloadResult>>> = read_results(results, "build.json");
    let idle: Option<ResultFile<Vec<IdleResult>>> = read_results(results, "idle.json");
    let churn: Option<ResultFile<Vec<ChurnResult>>> = read_results(results, "churn.json");
    let threads: Option<ResultFile<Vec<ThreadsResult>>> = read_results(results, "threads.json");
    if storage.is_none() && fs.is_none() && build.is_none() && idle.is_none() && churn.is_none() && threads.is_none() {
        return Err(Error::NotFound(format!("result files in {}", results.display())));
    }
    let mut written = Vec::new();
    let mut write = |path: PathBuf, content: &str| -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Error::io(parent.display().to_string(), e))?;
        }
        std::fs::write(&path, content).map_err(|e| Error::io(path.display().to_string(), e))?;
        written.push(path);
        Ok(())
    };
    let mut report = String::from(
        "# Slimmy benchmark results\n\nEvery number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.\n",
    );
    let mut charts: Vec<PathBuf> = Vec::new();

    if let Some(file) = &storage {
        write(results.join("storage.csv"), &storage_csv(&file.results))?;
        let _ = write!(
            report,
            "\n## Storage\n\nReal directories imported into a Slimmy store under each configuration, each in its own process, {} time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.\n\n{}\n{}",
            file.repetitions,
            environment_table(&file.environment, file.repetitions),
            storage_markdown(&file.results)
        );
        let rows = storage_rows(&file.results);
        if !rows.is_empty() {
            let footer = format!(
                "{} Each directory imported into its own store; sizes are allocated blocks. Reproduce with `slimmy-bench build`, `storage`, `report`.",
                environment_line(&file.environment)
            );
            for theme in [Theme::Light, Theme::Dark] {
                let path = assets.join(format!("storage-{}.svg", theme.suffix()));
                write(path.clone(), &charts::storage(&rows, "Zstandard level 3, 128 KiB blocks.", &footer, theme))?;
                charts.push(path);
            }
        }
    }
    if let Some(file) = &build {
        write(results.join("build.csv"), &build_csv(&file.results))?;
        let _ = write!(
            report,
            "\n## Builds\n\nThe same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, {} time(s); a \"cold\" step starts from an empty managed directory.\n\n{}\n{}",
            file.repetitions,
            environment_table(&file.environment, file.repetitions),
            build_markdown(&file.results)
        );
        let groups = build_groups(&file.results);
        if !groups.is_empty() {
            let footer = format!(
                "{} {} repetitions per step, page cache warm. Reproduce with `slimmy-bench build` and `report`.",
                environment_line(&file.environment),
                file.repetitions
            );
            for theme in [Theme::Light, Theme::Dark] {
                let path = assets.join(format!("build-performance-{}.svg", theme.suffix()));
                write(path.clone(), &charts::build(&groups, &footer, theme))?;
                charts.push(path);
            }
        }
    }
    if let Some(file) = &fs {
        write(results.join("fs.csv"), &fs_csv(&file.results))?;
        let _ = write!(
            report,
            "\n## Filesystem operations\n\nPrimitive operations on a directory served by each backend, {} round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. \"Cold\" means the file's pages were evicted and the FUSE helper restarted just before.\n\n{}\n{}",
            file.repetitions,
            environment_table(&file.environment, file.repetitions),
            fs_markdown(&file.results)
        );
    }
    let mut section = |name: &str, title: &str, about: String, environment: &Environment, repetitions: usize, sheet: Sheet| -> Result<()> {
        write(results.join(format!("{name}.csv")), &sheet.csv())?;
        let _ = write!(report, "\n## {title}\n\n{about}\n\n{}\n{}", environment_table(environment, repetitions), sheet.markdown());
        Ok(())
    };
    if let Some(file) = &idle {
        let length = file.results.first().map_or(0, |r| r.seconds);
        let about = format!(
            "Mounted folders that nobody touches, each with a small store and a process of its own, {} measurement(s) of {length} s. Median (min–max), summed over the processes. The flushes are those of the whole disk, other programs included, and 0 folders shows what the machine does without Slimmy. The last column is another program that writes 4 KiB and calls `fsync` every 50 ms.",
            file.repetitions
        );
        section("idle", "Folders nobody uses", about, &file.environment, file.repetitions, idle_sheet(&file.results))?;
    }
    if let Some(file) = &churn {
        let (files, bytes) = file.results.first().map_or((0, 0), |r| (r.files, r.logical_bytes));
        let about = format!(
            "The same {files} files ({}) written again and again, each time with new content, then `compact`. This is generated text, not a real build, and the worst case: nothing of the previous build can be shared. One series per backend, whatever the repetitions.",
            mib(bytes)
        );
        section("churn", "Rebuilding again and again", about, &file.environment, file.repetitions, churn_sheet(&file.results))?;
    }
    if let Some(file) = &threads {
        let about = format!(
            "The same 5,000 files of 1 to 8 KiB read by a number of threads, {} time(s), median (min–max). The folder is mounted again before each first read, so every read reaches the process that serves it. The original filesystem answers from the page cache both times.",
            file.repetitions
        );
        section("threads", "Several threads reading", about, &file.environment, file.repetitions, threads_sheet(&file.results))?;
    }
    report += "\n## Not measured\n\n- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.\n- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.\n- IDE start-up and file watching.\n- Workloads listed above as skipped.\n";
    write(results.join("REPORT.md"), &report)?;
    for chart in charts {
        if let Some(png) = rasterize(&chart) {
            written.push(png);
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_fields_are_quoted_only_when_needed() {
        assert_eq!(csv_line(&["a".into(), "b,c".into(), "say \"hi\"".into()]), "a,\"b,c\",\"say \"\"hi\"\"\"\n");
        assert_eq!(seconds(950.4), "950 ms");
        assert_eq!(seconds(2500.0), "2.50 s");
        assert_eq!(seconds(21_400.0), "21.4 s");
        assert_eq!(spread(&Summary { n: 3, median: 2.0, min: 1.0, max: 3.5, mad: 0.5 }, 1), "2.0 (1.0–3.5)");
        assert_eq!(spread(&Summary::default(), 1), "—");
    }
}
