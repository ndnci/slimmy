//! History of what Slimmy did, with measured results, and a small key-value cache.
//!
//! This database is a convenience, not a source of truth: what is managed is recorded next to
//! the data itself (see `managed`). A missing or damaged database is set aside and recreated.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::path::{Path, PathBuf};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at INTEGER NOT NULL,
    kind TEXT NOT NULL,
    path TEXT NOT NULL,
    outcome TEXT NOT NULL,
    physical_before INTEGER NOT NULL,
    physical_after INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    detail TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS history_at ON history (at);
CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT NOT NULL);
";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    #[serde(default)]
    pub id: i64,
    /// Seconds since the Unix epoch.
    pub at: i64,
    /// `adopt-into-store`, `compress-native`, `dedup-files`, `clean-directory`, `restore`,
    /// `docker-remove`, `docker-build-cache-prune`, `repair`...
    pub kind: String,
    pub path: String,
    /// `done`, `failed`, `skipped`, `cancelled`.
    pub outcome: String,
    /// Allocated bytes before and after, measured.
    pub physical_before: u64,
    pub physical_after: u64,
    pub duration_ms: u64,
    /// Skip reason, or for a failure its error code followed by `: ` and the message (which
    /// names the file that stopped it); empty when everything went well. Entries written
    /// before the message was kept hold the code alone.
    pub detail: String,
}

/// The `detail` of a failure: its stable code, then what happened.
pub fn failure_detail(error: &slimmy_core::Error) -> String {
    format!("{}: {error}", error.code())
}

impl HistoryEntry {
    /// The error code or skip reason, without the message.
    pub fn code(&self) -> &str {
        self.detail.split_once(": ").map_or(self.detail.as_str(), |(code, _)| code)
    }

    /// What happened, in English, when the entry kept it.
    pub fn message(&self) -> Option<&str> {
        self.detail.split_once(": ").map(|(_, message)| message)
    }

    pub fn saved(&self) -> u64 {
        if self.outcome == "done" { self.physical_before.saturating_sub(self.physical_after) } else { 0 }
    }
}

/// Measured totals since the history began, by mechanism.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals {
    pub saved_compression: u64,
    pub saved_dedup: u64,
    pub freed_cleanup: u64,
    pub operations: u64,
    pub failures: u64,
}

pub struct State {
    db: Connection,
    /// Where a damaged database was moved, when that happened at open.
    pub set_aside: Option<PathBuf>,
}

fn db(e: rusqlite::Error) -> Error {
    Error::Db(e.to_string())
}

impl State {
    pub fn open(path: &Path) -> Result<State> {
        if let Some(parent) = path.parent() {
            slimmy_platform::safefs::create_private_dir(parent)?;
        }
        match Self::try_open(path) {
            Ok(db) => Ok(State { db, set_aside: None }),
            Err(first) => {
                // Unreadable or corrupt: keep it for inspection and start a fresh one.
                let aside = path.with_extension(format!("db.damaged-{}", slimmy_platform::now()));
                std::fs::rename(path, &aside).map_err(|_| first)?;
                for suffix in ["-wal", "-shm"] {
                    let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
                }
                Ok(State { db: Self::try_open(path)?, set_aside: Some(aside) })
            }
        }
    }

    fn try_open(path: &Path) -> Result<Connection> {
        let conn = Connection::open(path).map_err(db)?;
        conn.busy_timeout(std::time::Duration::from_secs(10)).map_err(db)?;
        conn.pragma_update(None, "journal_mode", "WAL").map_err(db)?;
        conn.pragma_update(None, "synchronous", "NORMAL").map_err(db)?;
        let check: String = conn.query_row("PRAGMA quick_check", [], |row| row.get(0)).map_err(db)?;
        if check != "ok" {
            return Err(Error::Db(format!("integrity check: {check}")));
        }
        conn.execute_batch(SCHEMA).map_err(db)?;
        Ok(conn)
    }

    pub fn record(&self, entry: &HistoryEntry) -> Result<i64> {
        self.db
            .execute(
                "INSERT INTO history (at, kind, path, outcome, physical_before, physical_after, duration_ms, detail) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![entry.at, entry.kind, entry.path, entry.outcome, entry.physical_before as i64, entry.physical_after as i64, entry.duration_ms as i64, entry.detail],
            )
            .map_err(db)?;
        Ok(self.db.last_insert_rowid())
    }

    /// The most recent entry of `kind` for `path`.
    pub fn last_entry(&self, kind: &str, path: &str) -> Result<Option<HistoryEntry>> {
        let mut statement = self
            .db
            .prepare("SELECT id, at, kind, path, outcome, physical_before, physical_after, duration_ms, detail FROM history WHERE kind = ?1 AND path = ?2 ORDER BY id DESC LIMIT 1")
            .map_err(db)?;
        let mut rows = statement
            .query_map(params![kind, path], |row| {
                Ok(HistoryEntry {
                    id: row.get(0)?,
                    at: row.get(1)?,
                    kind: row.get(2)?,
                    path: row.get(3)?,
                    outcome: row.get(4)?,
                    physical_before: row.get::<_, i64>(5)? as u64,
                    physical_after: row.get::<_, i64>(6)? as u64,
                    duration_ms: row.get::<_, i64>(7)? as u64,
                    detail: row.get(8)?,
                })
            })
            .map_err(db)?;
        rows.next().transpose().map_err(db)
    }

    /// Every path an action of `kind` ever failed on, most recent first, each once.
    pub fn failed_paths(&self, kind: &str) -> Result<Vec<String>> {
        let mut statement =
            self.db.prepare("SELECT path FROM history WHERE kind = ?1 AND outcome = 'failed' GROUP BY path ORDER BY MAX(id) DESC").map_err(db)?;
        let rows = statement.query_map(params![kind], |row| row.get::<_, String>(0)).map_err(db)?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(db)
    }

    /// Most recent first.
    pub fn history(&self, limit: u32, offset: u32) -> Result<Vec<HistoryEntry>> {
        let mut statement = self
            .db
            .prepare("SELECT id, at, kind, path, outcome, physical_before, physical_after, duration_ms, detail FROM history ORDER BY id DESC LIMIT ?1 OFFSET ?2")
            .map_err(db)?;
        let rows = statement
            .query_map(params![limit, offset], |row| {
                Ok(HistoryEntry {
                    id: row.get(0)?,
                    at: row.get(1)?,
                    kind: row.get(2)?,
                    path: row.get(3)?,
                    outcome: row.get(4)?,
                    physical_before: row.get::<_, i64>(5)? as u64,
                    physical_after: row.get::<_, i64>(6)? as u64,
                    duration_ms: row.get::<_, i64>(7)? as u64,
                    detail: row.get(8)?,
                })
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(db)
    }

    pub fn totals(&self) -> Result<Totals> {
        let mut totals = Totals::default();
        let mut statement = self.db.prepare("SELECT kind, outcome, physical_before, physical_after FROM history").map_err(db)?;
        let mut rows = statement.query([]).map_err(db)?;
        while let Some(row) = rows.next().map_err(db)? {
            let kind: String = row.get(0).map_err(db)?;
            let outcome: String = row.get(1).map_err(db)?;
            let saved = (row.get::<_, i64>(2).map_err(db)? as u64).saturating_sub(row.get::<_, i64>(3).map_err(db)? as u64);
            totals.operations += 1;
            match outcome.as_str() {
                "done" => match kind.as_str() {
                    "adopt-into-store" | "compress-native" => totals.saved_compression += saved,
                    "dedup-files" => totals.saved_dedup += saved,
                    "clean-directory" | "clean-variants" | "prune-cache" | "docker-remove" | "docker-build-cache-prune" => {
                        totals.freed_cleanup += saved
                    }
                    // A restore gives space back on purpose; it is neither a saving nor a loss.
                    _ => {}
                },
                "failed" => totals.failures += 1,
                _ => {}
            }
        }
        Ok(totals)
    }

    /// The whole history as JSON, oldest first.
    pub fn export_json(&self) -> Result<String> {
        let mut all = self.history(u32::MAX, 0)?;
        all.reverse();
        Ok(serde_json::to_string_pretty(&all)?)
    }

    /// The whole history as CSV (RFC 4180), oldest first.
    pub fn export_csv(&self) -> Result<String> {
        let quote = |text: &str| if text.contains([',', '"', '\n', '\r']) { format!("\"{}\"", text.replace('"', "\"\"")) } else { text.to_string() };
        let mut out = String::from("id,at,kind,path,outcome,physical_before,physical_after,saved,duration_ms,detail\r\n");
        let mut all = self.history(u32::MAX, 0)?;
        all.reverse();
        for e in all {
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{}\r\n",
                e.id,
                e.at,
                quote(&e.kind),
                quote(&e.path),
                quote(&e.outcome),
                e.physical_before,
                e.physical_after,
                e.saved(),
                e.duration_ms,
                quote(&e.detail)
            ));
        }
        Ok(out)
    }

    pub fn clear_history(&self) -> Result<u64> {
        self.db.execute("DELETE FROM history", []).map(|n| n as u64).map_err(db)
    }

    pub fn get(&self, key: &str) -> Result<Option<String>> {
        self.db.query_row("SELECT value FROM kv WHERE key = ?1", [key], |row| row.get(0)).optional().map_err(db)
    }

    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        self.db
            .execute("INSERT INTO kv (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value", [key, value])
            .map(|_| ())
            .map_err(db)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: &str, outcome: &str, before: u64, after: u64) -> HistoryEntry {
        HistoryEntry {
            id: 0,
            at: 1_800_000_000,
            kind: kind.into(),
            path: "/p/a, \"b\"".into(),
            outcome: outcome.into(),
            physical_before: before,
            physical_after: after,
            duration_ms: 12,
            detail: String::new(),
        }
    }

    #[test]
    fn history_totals_keep_mechanisms_apart_and_ignore_what_did_not_happen() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let state = State::open(&tmp.path().join("data/state.db")).expect("open");
        state.record(&entry("adopt-into-store", "done", 1000, 300)).expect("record");
        state.record(&entry("dedup-files", "done", 500, 100)).expect("record");
        state.record(&entry("clean-directory", "done", 200, 0)).expect("record");
        state.record(&entry("clean-directory", "failed", 9999, 0)).expect("record");
        state.record(&entry("restore", "done", 300, 1000)).expect("record");
        state.record(&entry("adopt-into-store", "cancelled", 5000, 0)).expect("record");
        let totals = state.totals().expect("totals");
        assert_eq!(totals, Totals { saved_compression: 700, saved_dedup: 400, freed_cleanup: 200, operations: 6, failures: 1 });
        let recent = state.history(2, 0).expect("history");
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].outcome, "cancelled", "most recent first");
        assert_eq!(recent[0].saved(), 0);
        assert_eq!(state.history(10, 4).expect("page").len(), 2);
    }

    #[test]
    fn exports_are_complete_and_well_formed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let state = State::open(&tmp.path().join("state.db")).expect("open");
        state.record(&entry("adopt-into-store", "done", 1000, 300)).expect("record");
        state.record(&entry("clean-directory", "done", 200, 0)).expect("record");
        let json: Vec<HistoryEntry> = serde_json::from_str(&state.export_json().expect("json")).expect("parse");
        assert_eq!(json.len(), 2);
        assert_eq!(json[0].kind, "adopt-into-store", "oldest first");
        let csv = state.export_csv().expect("csv");
        let lines: Vec<&str> = csv.split("\r\n").collect();
        assert_eq!(lines[0], "id,at,kind,path,outcome,physical_before,physical_after,saved,duration_ms,detail");
        assert_eq!(lines[1], "1,1800000000,adopt-into-store,\"/p/a, \"\"b\"\"\",done,1000,300,700,12,");
        assert_eq!(state.clear_history().expect("clear"), 2);
        assert!(state.history(10, 0).expect("history").is_empty());
    }

    #[test]
    fn a_damaged_database_is_set_aside_not_fatal() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("state.db");
        std::fs::write(&path, b"this is not an SQLite database, it is damage").expect("write");
        let state = State::open(&path).expect("open despite damage");
        let aside = state.set_aside.clone().expect("the damaged file is kept");
        assert!(aside.exists());
        state.set("k", "v").expect("usable");
        assert_eq!(state.get("k").expect("get"), Some("v".into()));
        assert_eq!(state.get("absent").expect("get"), None);
        drop(state);
        assert!(State::open(&path).expect("reopen").set_aside.is_none());
    }
}
