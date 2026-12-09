//! Progress reporting and cooperative cancellation shared by every long-running operation.
//! Everything reported here is measured by the engine; nothing is interpolated for display.

use serde::{Deserialize, Serialize};
use std::sync::{
    Arc, Condvar, Mutex,
    atomic::{AtomicU8, Ordering},
};
use std::time::{Duration, Instant};

use crate::{Error, Result};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Progress {
    /// Stable phase identifier (`scan.walk`, `optimize.verify`, ...), translated by the UIs.
    pub phase: String,
    pub files_scanned: u64,
    pub files_processed: u64,
    pub bytes_processed: u64,
    /// Total work when it is known. `None` means the percentage cannot be computed honestly.
    pub bytes_total: Option<u64>,
    pub bytes_saved: u64,
    pub current: Option<String>,
    pub warnings: u64,
    pub errors: u64,
    pub elapsed_ms: u64,
}

impl Progress {
    pub fn percent(&self) -> Option<f64> {
        match self.bytes_total {
            Some(total) if total > 0 => Some((self.bytes_processed as f64 * 100.0 / total as f64).min(100.0)),
            _ => None,
        }
    }

    /// Bytes per second over the whole operation.
    pub fn rate(&self) -> Option<f64> {
        (self.elapsed_ms >= 500).then(|| self.bytes_processed as f64 * 1000.0 / self.elapsed_ms as f64)
    }

    /// Remaining time, only once enough has been observed for the figure to mean something.
    pub fn eta(&self) -> Option<Duration> {
        let total = self.bytes_total?;
        let rate = self.rate()?;
        if self.elapsed_ms < 3000 || rate <= 0.0 || self.bytes_processed * 20 < total {
            return None;
        }
        Some(Duration::from_secs_f64(total.saturating_sub(self.bytes_processed) as f64 / rate))
    }
}

pub trait ProgressSink: Send + Sync {
    fn update(&self, progress: &Progress);
}

/// Sink that drops every update.
pub struct NoProgress;
impl ProgressSink for NoProgress {
    fn update(&self, _: &Progress) {}
}

impl<F: Fn(&Progress) + Send + Sync> ProgressSink for F {
    fn update(&self, progress: &Progress) {
        self(progress)
    }
}

/// Rate-limits updates so a tight loop does not flood a terminal or an IPC stream.
pub struct Throttle<'a> {
    sink: &'a dyn ProgressSink,
    started: Instant,
    last: Mutex<Instant>,
    every: Duration,
}

impl<'a> Throttle<'a> {
    pub fn new(sink: &'a dyn ProgressSink) -> Self {
        let now = Instant::now();
        Throttle { sink, started: now, last: Mutex::new(now - Duration::from_secs(1)), every: Duration::from_millis(100) }
    }

    pub fn tick(&self, progress: &mut Progress) {
        let now = Instant::now();
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if now.duration_since(*last) >= self.every {
            *last = now;
            drop(last);
            self.force(progress);
        }
    }

    pub fn force(&self, progress: &mut Progress) {
        progress.elapsed_ms = self.started.elapsed().as_millis() as u64;
        self.sink.update(progress);
    }
}

const RUN: u8 = 0;
const PAUSED: u8 = 1;
const CANCELLED: u8 = 2;

/// Cooperative pause/cancel. Workers call [`CancelToken::checkpoint`] at safe points only, so an
/// operation is never abandoned halfway through a write.
#[derive(Clone, Default)]
pub struct CancelToken {
    inner: Arc<(AtomicU8, Mutex<()>, Condvar)>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.set(CANCELLED);
    }

    pub fn pause(&self) {
        let _ = self.inner.0.compare_exchange(RUN, PAUSED, Ordering::SeqCst, Ordering::SeqCst);
    }

    pub fn resume(&self) {
        if self.inner.0.compare_exchange(PAUSED, RUN, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            self.inner.2.notify_all();
        }
    }

    fn set(&self, state: u8) {
        self.inner.0.store(state, Ordering::SeqCst);
        self.inner.2.notify_all();
    }

    pub fn is_cancelled(&self) -> bool {
        self.inner.0.load(Ordering::SeqCst) == CANCELLED
    }

    pub fn is_paused(&self) -> bool {
        self.inner.0.load(Ordering::SeqCst) == PAUSED
    }

    /// Returns `Err(Cancelled)` once cancelled; blocks while paused.
    pub fn checkpoint(&self) -> Result<()> {
        loop {
            match self.inner.0.load(Ordering::SeqCst) {
                RUN => return Ok(()),
                CANCELLED => return Err(Error::Cancelled),
                _ => {
                    let guard = self.inner.1.lock().unwrap_or_else(|e| e.into_inner());
                    let _ = self.inner.2.wait_timeout(guard, Duration::from_millis(200));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_needs_a_total() {
        let mut p = Progress { bytes_processed: 50, ..Default::default() };
        assert_eq!(p.percent(), None);
        p.bytes_total = Some(200);
        assert_eq!(p.percent(), Some(25.0));
    }

    #[test]
    fn eta_is_withheld_early() {
        let p = Progress { bytes_processed: 10, bytes_total: Some(1000), elapsed_ms: 5000, ..Default::default() };
        assert!(p.eta().is_none(), "less than 5% done is too little to extrapolate");
        let p = Progress { bytes_processed: 500, bytes_total: Some(1000), elapsed_ms: 5000, ..Default::default() };
        assert_eq!(p.eta().map(|d| d.as_secs()), Some(5));
    }

    #[test]
    fn cancel_and_pause() {
        let token = CancelToken::new();
        assert!(token.checkpoint().is_ok());
        token.pause();
        assert!(token.is_paused());
        let t2 = token.clone();
        let handle = std::thread::spawn(move || t2.checkpoint());
        std::thread::sleep(Duration::from_millis(50));
        token.resume();
        assert!(handle.join().expect("thread").is_ok());
        token.cancel();
        assert!(matches!(token.checkpoint(), Err(Error::Cancelled)));
        token.resume();
        assert!(token.is_cancelled(), "a cancelled token cannot be resumed");
    }
}
