//! Build benchmark: the same real project, the same commands, with the directory Slimmy
//! would manage placed on each backend in turn.

use crate::backend::{Backend, Served};
use crate::fixtures::{self, Workload};
use crate::measure::{self, Cost};
use crate::stats::{self, Summary};
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepResult {
    pub name: String,
    pub wall_ms: Summary,
    /// User plus system CPU time of the whole process tree.
    pub cpu_ms: Summary,
    pub max_rss_mib: Summary,
    pub samples: Vec<Cost>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackendRun {
    pub backend: Backend,
    pub steps: Vec<StepResult>,
    /// The managed directory after the last repetition: what programs see, and what it
    /// occupies on the real disk.
    pub files: u64,
    pub logical_bytes: u64,
    pub physical_bytes: u64,
    /// Set when a step failed; the steps measured before it are kept.
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkloadResult {
    pub workload: String,
    pub title: String,
    pub ecosystem: String,
    pub managed: String,
    /// `measured`, or the reason nothing was measured (`skipped: go is not installed`).
    pub status: String,
    pub runs: Vec<BackendRun>,
}

fn touch(path: &Path) -> Result<()> {
    let file = std::fs::OpenOptions::new().append(true).open(path).map_err(|e| Error::io(path.display().to_string(), e))?;
    file.set_modified(std::time::SystemTime::now()).map_err(|e| Error::io(path.display().to_string(), e))
}

fn run_backend(
    workload: &Workload,
    backend: &Backend,
    fixtures: &Path,
    helper: Option<&Path>,
    repeat: usize,
    keep: bool,
    log: &Path,
) -> Result<BackendRun> {
    let project = workload.dir(fixtures);
    let managed = workload.managed_dir(fixtures);
    if managed.exists() {
        std::fs::remove_dir_all(&managed).map_err(|e| Error::io(managed.display().to_string(), e))?;
    }
    let work = fixtures.join(".work").join(format!("{}-{}", workload.name, backend.id));
    std::fs::create_dir_all(&work).map_err(|e| Error::io(work.display().to_string(), e))?;
    let served = Served::start(backend, &managed, &work, helper)?;
    let env = workload.environment();
    let mut samples: Vec<Vec<Cost>> = vec![Vec::new(); workload.step.len()];
    let mut error = None;
    'repetitions: for _ in 0..repeat.max(1) {
        for (index, step) in workload.step.iter().enumerate() {
            if step.clean {
                fixtures::empty_dir(&managed)?;
            }
            if let Some(source) = &step.touch {
                touch(&project.join(source))?;
            }
            let cost = measure::shell(&step.run, &project, &env, log).map_err(|e| Error::io(step.run.clone(), e))?;
            if !cost.success {
                error = Some(format!("step \"{}\" failed (`{}`); see the log", step.name, step.run));
                break 'repetitions;
            }
            samples[index].push(cost);
        }
    }
    let steps = workload
        .step
        .iter()
        .zip(samples)
        .filter(|(_, samples)| !samples.is_empty())
        .map(|(step, samples)| StepResult {
            name: step.name.clone(),
            wall_ms: stats::summarize(&samples.iter().map(|c| c.wall_ms).collect::<Vec<_>>()),
            cpu_ms: stats::summarize(&samples.iter().map(|c| c.user_ms + c.sys_ms).collect::<Vec<_>>()),
            max_rss_mib: stats::summarize(&samples.iter().map(|c| c.max_rss_kib as f64 / 1024.0).collect::<Vec<_>>()),
            samples,
        })
        .collect();
    let (logical_bytes, _, files) = measure::disk_usage(&managed);
    let physical_bytes = served.physical_bytes();
    if keep && backend.store.is_none() {
        // Left in place: the storage benchmark uses this very directory as its corpus.
        drop(served);
    } else {
        served.finish()?;
    }
    let _ = std::fs::remove_dir_all(&work);
    Ok(BackendRun { backend: backend.clone(), steps, files, logical_bytes, physical_bytes, error })
}

/// Measure one workload on every backend. The original filesystem goes last so that what it
/// leaves in the managed directory can serve as a storage corpus.
pub fn run_workload(
    workload: &Workload,
    backends: &[Backend],
    fixtures: &Path,
    helper: Option<&Path>,
    repeat: usize,
    log: &Path,
    progress: &mut dyn FnMut(&str),
) -> WorkloadResult {
    let mut result = WorkloadResult {
        workload: workload.name.clone(),
        title: workload.title.clone(),
        ecosystem: workload.ecosystem.clone(),
        managed: workload.managed.clone(),
        status: "measured".into(),
        runs: Vec::new(),
    };
    if let Some(tool) = workload.missing_tool() {
        result.status = format!("skipped: {tool} is not installed on this machine");
        progress(&format!("  {}: {}", workload.name, result.status));
        return result;
    }
    if let Err(e) = workload.prepare(fixtures, log) {
        result.status = format!("failed to prepare: {e}");
        progress(&format!("  {}: {}", workload.name, result.status));
        return result;
    }
    let mut ordered: Vec<&Backend> = backends.iter().filter(|b| b.store.is_some()).collect();
    ordered.extend(backends.iter().filter(|b| b.store.is_none()));
    for backend in ordered {
        if backend.store.is_some() && !slimmy_platform::volumes::fuse_available() {
            progress(&format!("  {} on {}: skipped, FUSE mounts are not available here", workload.name, backend.id));
            continue;
        }
        match run_backend(workload, backend, fixtures, helper, repeat, workload.corpus.is_some(), log) {
            Ok(run) => {
                let line: Vec<String> = run.steps.iter().map(|s| format!("{} {:.2} s", s.name, s.wall_ms.median / 1000.0)).collect();
                progress(&format!(
                    "  {} on {}: {}{}",
                    workload.name,
                    backend.id,
                    line.join(", "),
                    run.error.as_ref().map(|e| format!(" — {e}")).unwrap_or_default()
                ));
                result.runs.push(run);
            }
            Err(e) => {
                progress(&format!("  {} on {}: {e}", workload.name, backend.id));
                result.runs.push(BackendRun {
                    backend: backend.clone(),
                    steps: Vec::new(),
                    files: 0,
                    logical_bytes: 0,
                    physical_bytes: 0,
                    error: Some(e.to_string()),
                });
            }
        }
    }
    // Results are listed in the order the backends were asked for.
    result.runs.sort_by_key(|run| backends.iter().position(|b| b.id == run.backend.id));
    result
}
