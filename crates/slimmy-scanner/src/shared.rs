//! State shared by the worker threads of a scan: counters, warnings, progress, and the queue
//! that feeds them.

use slimmy_core::model::ScanWarning;
use slimmy_core::progress::{CancelToken, Progress, ProgressSink, Throttle};
use slimmy_core::{Error, Result};
use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};

/// More warnings than this are counted but not listed.
const MAX_WARNINGS: usize = 500;

pub fn io_code(e: &std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => "permission-denied",
        std::io::ErrorKind::NotFound => "vanished",
        _ => "unreadable",
    }
}

pub struct Shared<'a> {
    pub cancel: &'a CancelToken,
    throttle: Throttle<'a>,
    phase: Mutex<(String, Option<u64>)>,
    pub files: AtomicU64,
    pub bytes: AtomicU64,
    pub done: AtomicU64,
    warning_count: AtomicU64,
    warnings: Mutex<Vec<ScanWarning>>,
}

impl<'a> Shared<'a> {
    pub fn new(sink: &'a dyn ProgressSink, cancel: &'a CancelToken) -> Shared<'a> {
        Shared {
            cancel,
            throttle: Throttle::new(sink),
            phase: Mutex::new((String::new(), None)),
            files: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            done: AtomicU64::new(0),
            warning_count: AtomicU64::new(0),
            warnings: Mutex::new(Vec::new()),
        }
    }

    /// Enter a phase. `total` is the amount of work in bytes when it is really known.
    pub fn phase(&self, name: &str, total: Option<u64>) {
        *self.phase.lock().unwrap_or_else(|e| e.into_inner()) = (name.to_string(), total);
        self.done.store(0, Ordering::Relaxed);
        self.report(None, true);
    }

    pub fn warn(&self, code: &str, path: &Path) {
        self.warning_count.fetch_add(1, Ordering::Relaxed);
        let mut warnings = self.warnings.lock().unwrap_or_else(|e| e.into_inner());
        if warnings.len() < MAX_WARNINGS {
            warnings.push(ScanWarning { code: code.to_string(), path: path.to_path_buf() });
        }
    }

    pub fn dir_seen(&self, path: &Path) {
        self.report(Some(path), false);
    }

    pub fn report(&self, current: Option<&Path>, force: bool) {
        let (phase, total) = self.phase.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut progress = Progress {
            phase,
            files_scanned: self.files.load(Ordering::Relaxed),
            bytes_processed: if total.is_some() { self.done.load(Ordering::Relaxed) } else { self.bytes.load(Ordering::Relaxed) },
            bytes_total: total,
            current: current.map(|p| p.display().to_string()),
            warnings: self.warning_count.load(Ordering::Relaxed),
            ..Default::default()
        };
        if force { self.throttle.force(&mut progress) } else { self.throttle.tick(&mut progress) }
    }

    pub fn take_warnings(&self) -> Vec<ScanWarning> {
        let mut warnings = std::mem::take(&mut *self.warnings.lock().unwrap_or_else(|e| e.into_inner()));
        warnings.sort_by(|a, b| a.path.cmp(&b.path).then(a.code.cmp(&b.code)));
        warnings.dedup();
        let listed = warnings.len() as u64;
        let total = self.warning_count.load(Ordering::Relaxed);
        if total > listed && listed as usize >= MAX_WARNINGS {
            warnings.push(ScanWarning { code: "more-warnings".into(), path: (total - listed).to_string().into() });
        }
        warnings
    }
}

/// A queue whose jobs may enqueue more jobs. Workers stop when it is empty and nobody is busy.
pub struct WorkQueue<T> {
    state: Mutex<(VecDeque<T>, usize)>,
    wake: Condvar,
}

impl<T: Send> WorkQueue<T> {
    pub fn new() -> WorkQueue<T> {
        WorkQueue { state: Mutex::new((VecDeque::new(), 0)), wake: Condvar::new() }
    }

    pub fn push(&self, job: T) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).0.push_back(job);
        self.wake.notify_one();
    }

    /// Take the next job, marking this worker busy; `None` once everything is finished.
    fn next(&self) -> Option<T> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            // Newest first: depth-first order keeps the queue short on wide trees.
            if let Some(job) = state.0.pop_back() {
                state.1 += 1;
                return Some(job);
            }
            if state.1 == 0 {
                self.wake.notify_all();
                return None;
            }
            state = self.wake.wait(state).unwrap_or_else(|e| e.into_inner());
        }
    }

    fn finished(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.1 -= 1;
        if state.1 == 0 && state.0.is_empty() {
            self.wake.notify_all();
        }
    }

    fn abandon(&self) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).0.clear();
        self.wake.notify_all();
    }

    /// Process every job on `workers` threads. Returns `Cancelled` if the token fired; jobs
    /// still queued at that point are dropped.
    pub fn run<F>(&self, workers: usize, cancel: &CancelToken, work: F) -> Result<()>
    where
        F: Fn(T, &WorkQueue<T>) + Sync,
    {
        let cancelled = Mutex::new(false);
        std::thread::scope(|scope| {
            for _ in 0..workers.clamp(1, 64) {
                scope.spawn(|| {
                    while let Some(job) = self.next() {
                        if cancel.checkpoint().is_err() {
                            *cancelled.lock().unwrap_or_else(|e| e.into_inner()) = true;
                            self.abandon();
                        } else {
                            work(job, self);
                        }
                        self.finished();
                    }
                });
            }
        });
        if *cancelled.lock().unwrap_or_else(|e| e.into_inner()) { Err(Error::Cancelled) } else { Ok(()) }
    }
}

impl<T: Send> Default for WorkQueue<T> {
    fn default() -> Self {
        WorkQueue::new()
    }
}
