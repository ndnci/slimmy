// The runner itself, included by main.rs on Unix only.

mod backend;
mod build;
mod charts;
mod daily;
mod env;
mod fixtures;
mod fsops;
mod measure;
mod report;
mod stats;
mod storage;

use backend::{Backend, StoreConfig};
use clap::{Args, Parser, Subcommand};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use slimmy_core::{Error, Result};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "slimmy-bench", version, about = "Reproducible benchmarks for Slimmy")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Args, Clone)]
struct Common {
    /// Where pinned projects are checked out and built. Must be on the filesystem under test.
    #[arg(long, default_value = "target/bench/fixtures")]
    fixtures: PathBuf,
    /// Where result files are written.
    #[arg(long, default_value = "target/bench/results")]
    out: PathBuf,
    /// Repetitions of every measurement.
    #[arg(long, default_value_t = 3)]
    repeat: usize,
    /// The `slimmy-fs` helper to mount stores with (default: next to this program).
    #[arg(long)]
    helper: Option<PathBuf>,
    /// A workload file to use instead of the built-in definitions.
    #[arg(long)]
    workloads: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Check out and prepare the pinned projects.
    Fetch {
        #[command(flatten)]
        common: Common,
        /// Only these workloads.
        #[arg(long = "workload")]
        only: Vec<String>,
    },
    /// Compression matrix over real directories.
    Storage {
        #[command(flatten)]
        common: Common,
        /// Extra corpus as `name=path` (the directories built by the workloads are used by default).
        #[arg(long = "corpus")]
        corpora: Vec<String>,
    },
    /// Filesystem micro-benchmarks on every backend.
    Fs {
        #[command(flatten)]
        common: Common,
    },
    /// Real builds with the managed directory on every backend.
    Build {
        #[command(flatten)]
        common: Common,
        #[arg(long = "workload")]
        only: Vec<String>,
    },
    /// What mounted folders cost while nobody uses them.
    Idle {
        #[command(flatten)]
        common: Common,
        /// How many folders are mounted; 0 is the machine without Slimmy.
        #[arg(long, value_delimiter = ',', default_value = "0,1,10,30")]
        folders: Vec<usize>,
        /// Length of each measurement.
        #[arg(long, default_value_t = 30)]
        seconds: u64,
    },
    /// A folder rebuilt again and again, then compacted.
    Churn {
        #[command(flatten)]
        common: Common,
        #[arg(long, default_value_t = 20)]
        rebuilds: usize,
    },
    /// Reading small files with 1 to 8 threads on every backend.
    Threads {
        #[command(flatten)]
        common: Common,
    },
    /// Turn result files into CSV, a Markdown report and SVG charts.
    Report {
        /// Directory holding the `.json` files the other commands wrote.
        #[arg(long)]
        results: PathBuf,
        /// Where the charts are written.
        #[arg(long, default_value = "assets/benchmarks")]
        assets: PathBuf,
    },
    /// One storage measurement in its own process (used by `storage`).
    #[command(hide = true)]
    StorageOne {
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        work: PathBuf,
        #[arg(long)]
        codec: String,
        #[arg(long)]
        level: i32,
        #[arg(long)]
        block_kib: u32,
    },
}

/// A result file: the measurements and the conditions they were taken under.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultFile<T> {
    pub environment: env::Environment,
    pub repetitions: usize,
    pub results: T,
}

const TOOLS: [&str; 14] = ["rustc", "cargo", "node", "npm", "pnpm", "python3", "gcc", "make", "php", "composer", "go", "java", "gradle", "git"];

fn write_results<T: Serialize>(common: &Common, name: &str, results: T) -> Result<PathBuf> {
    std::fs::create_dir_all(&common.out).map_err(|e| Error::io(common.out.display().to_string(), e))?;
    let file = ResultFile { environment: env::Environment::capture(&common.fixtures, &TOOLS), repetitions: common.repeat, results };
    let path = common.out.join(name);
    let text = serde_json::to_string_pretty(&file).map_err(|e| Error::Invalid(e.to_string()))?;
    std::fs::write(&path, text + "\n").map_err(|e| Error::io(path.display().to_string(), e))?;
    Ok(path)
}

pub fn read_results<T: DeserializeOwned>(dir: &Path, name: &str) -> Option<ResultFile<T>> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(name)).ok()?).ok()
}

fn workloads(common: &Common, only: &[String]) -> Result<Vec<fixtures::Workload>> {
    let text = match &common.workloads {
        Some(path) => std::fs::read_to_string(path).map_err(|e| Error::io(path.display().to_string(), e))?,
        None => fixtures::BUILTIN.to_string(),
    };
    let all = fixtures::parse(&text)?;
    if let Some(unknown) = only.iter().find(|name| !all.iter().any(|w| &w.name == *name)) {
        return Err(Error::NotFound(format!("workload {unknown}")));
    }
    Ok(all.into_iter().filter(|w| only.is_empty() || only.contains(&w.name)).collect())
}

fn prepared(common: &Common) -> Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(&common.fixtures).map_err(|e| Error::io(common.fixtures.display().to_string(), e))?;
    std::fs::create_dir_all(&common.out).map_err(|e| Error::io(common.out.display().to_string(), e))?;
    let absolute = |path: &Path| std::fs::canonicalize(path).map_err(|e| Error::io(path.display().to_string(), e));
    Ok((absolute(&common.fixtures)?, absolute(&common.out)?.join("commands.log")))
}

fn scratch(common: &Common) -> Result<PathBuf> {
    let dir = prepared(common)?.0.join(".work");
    std::fs::create_dir_all(&dir).map_err(|e| Error::io(dir.display().to_string(), e))?;
    Ok(dir)
}

/// The backends that work on this machine, announced one by one.
fn usable(backends: impl IntoIterator<Item = Backend>, say: &mut impl FnMut(&str)) -> Vec<Backend> {
    let fuse = slimmy_platform::volumes::fuse_available();
    let (usable, skipped): (Vec<_>, Vec<_>) = backends.into_iter().partition(|backend| fuse || backend.store.is_none());
    for backend in skipped {
        say(&format!("{}: skipped, FUSE mounts are not available here", backend.id));
    }
    usable
}

fn run(cli: Cli) -> Result<()> {
    let mut say = |line: &str| eprintln!("{line}");
    match cli.command {
        Command::Fetch { common, only } => {
            let (fixtures, log) = prepared(&common)?;
            for workload in workloads(&common, &only)? {
                match workload.missing_tool() {
                    Some(tool) => say(&format!("{}: skipped, {tool} is not installed", workload.name)),
                    None => {
                        say(&format!("{}: preparing", workload.name));
                        if let Err(error) = workload.prepare(&fixtures, &log) {
                            say(&format!("{}: {error}", workload.name));
                        }
                    }
                }
            }
            Ok(())
        }
        Command::Storage { common, corpora } => {
            let (fixtures, _) = prepared(&common)?;
            let mut list: Vec<(String, PathBuf, String)> = Vec::new();
            for workload in workloads(&common, &[])? {
                let path = workload.corpus_path(&fixtures);
                if let Some(name) = &workload.corpus
                    && workload.is_ready(&fixtures)
                    && workload.managed_dir(&fixtures).is_dir()
                {
                    list.push((
                        name.clone(),
                        path,
                        format!("{} — `{}` after the build benchmark", workload.title, workload.corpus_dir.as_deref().unwrap_or(&workload.managed)),
                    ));
                }
            }
            for spec in &corpora {
                list.push(storage::parse_corpus(spec)?);
            }
            if list.is_empty() {
                return Err(Error::NotFound("a corpus: run `slimmy-bench build` first, or pass --corpus name=path".into()));
            }
            let work = fixtures.join(".work").join("storage");
            std::fs::create_dir_all(&work).map_err(|e| Error::io(work.display().to_string(), e))?;
            let mut results = Vec::new();
            for (name, path, description) in list {
                say(&format!("{name} ({})", path.display()));
                results.push(storage::run_corpus(&name, &description, &path, &work, &storage::matrix(), common.repeat, &mut say)?);
            }
            let _ = std::fs::remove_dir_all(&work);
            say(&format!("wrote {}", write_results(&common, "storage.json", results)?.display()));
            Ok(())
        }
        Command::Fs { common } => {
            let (fixtures, _) = prepared(&common)?;
            let scratch = fixtures.join(".work");
            std::fs::create_dir_all(&scratch).map_err(|e| Error::io(scratch.display().to_string(), e))?;
            let mut results = Vec::new();
            for backend in Backend::defaults() {
                if backend.store.is_some() && !slimmy_platform::volumes::fuse_available() {
                    say(&format!("{}: skipped, FUSE mounts are not available here", backend.id));
                    continue;
                }
                say(&format!("{}: measuring", backend.id));
                let result = fsops::run_backend(&backend, &scratch, common.helper.as_deref(), common.repeat);
                if let Some(error) = &result.error {
                    say(&format!("{}: {error}", backend.id));
                }
                results.push(result);
            }
            say(&format!("wrote {}", write_results(&common, "fs.json", results)?.display()));
            Ok(())
        }
        Command::Build { common, only } => {
            let (fixtures, log) = prepared(&common)?;
            let mut results = Vec::new();
            for workload in workloads(&common, &only)? {
                say(&workload.title);
                results.push(build::run_workload(
                    &workload,
                    &Backend::defaults(),
                    &fixtures,
                    common.helper.as_deref(),
                    common.repeat,
                    &log,
                    &mut say,
                ));
            }
            say(&format!("wrote {}", write_results(&common, "build.json", results)?.display()));
            Ok(())
        }
        Command::Idle { common, folders, seconds } => {
            let scratch = scratch(&common)?;
            let mut results = Vec::new();
            for count in folders {
                if count > 0 && !slimmy_platform::volumes::fuse_available() {
                    say(&format!("{count} folders: skipped, FUSE mounts are not available here"));
                    continue;
                }
                say(&format!("{count} folders: measuring"));
                let result = daily::idle(count, seconds, &scratch, common.helper.as_deref(), common.repeat);
                if let Some(error) = &result.error {
                    say(&format!("{count} folders: {error}"));
                }
                results.push(result);
            }
            say(&format!("wrote {}", write_results(&common, "idle.json", results)?.display()));
            Ok(())
        }
        Command::Churn { common, rebuilds } => {
            let scratch = scratch(&common)?;
            let mut results = Vec::new();
            for backend in usable([Backend::original(), Backend::fuse("zstd", 3)], &mut say) {
                let result = daily::churn(&backend, rebuilds, &scratch, common.helper.as_deref());
                if let Some(error) = &result.error {
                    say(&format!("{}: {error}", backend.id));
                }
                results.push(result);
            }
            say(&format!("wrote {}", write_results(&common, "churn.json", results)?.display()));
            Ok(())
        }
        Command::Threads { common } => {
            let scratch = scratch(&common)?;
            let mut results = Vec::new();
            for backend in usable(Backend::defaults(), &mut say) {
                let measured = daily::threads(&backend, &scratch, common.helper.as_deref(), common.repeat);
                if let Some(error) = measured.iter().find_map(|r| r.error.as_ref()) {
                    say(&format!("{}: {error}", backend.id));
                }
                results.extend(measured);
            }
            say(&format!("wrote {}", write_results(&common, "threads.json", results)?.display()));
            Ok(())
        }
        Command::Report { results, assets } => {
            for path in report::generate(&results, &assets)? {
                say(&format!("wrote {}", path.display()));
            }
            Ok(())
        }
        Command::StorageOne { corpus, work, codec, level, block_kib } => {
            let sample = storage::run_one(&corpus, &work, &StoreConfig { codec, level, block_kib })?;
            println!("{}", serde_json::to_string(&sample).map_err(|e| Error::Invalid(e.to_string()))?);
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("slimmy-bench: {error}");
            ExitCode::FAILURE
        }
    }
}
