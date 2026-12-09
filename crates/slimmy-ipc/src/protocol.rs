//! Messages. Everything here is part of the protocol: change it and bump the version.

use serde::{Deserialize, Serialize};
use slimmy_core::error::ErrorInfo;
use slimmy_core::model::{ScanMode, ScanReport};
use slimmy_core::plan::{ApplyReport, Plan};
use slimmy_core::progress::Progress;
use slimmy_engine::{HistoryEntry, ManagedStatus, MigrationReport, PlanOptions, Totals};
use std::path::PathBuf;

/// The version this build speaks.
pub const PROTOCOL_VERSION: u32 = 1;
/// The oldest version this build still understands.
pub const MIN_PROTOCOL_VERSION: u32 = 1;
/// A line longer than this is a protocol violation, not a message.
pub const MAX_LINE_BYTES: usize = 64 << 20;

/// First line sent by a client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: u32,
    /// `cli`, `desktop`...
    pub client: String,
    pub version: String,
}

/// The daemon's answer to [`Hello`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Welcome {
    /// The version the conversation will use, or `None` when the client's is not supported.
    pub protocol: Option<u32>,
    pub min_protocol: u32,
    pub max_protocol: u32,
    pub daemon_version: String,
    pub pid: u32,
}

/// The version to use with a client that speaks `client`, if there is one.
pub fn negotiate(client: u32) -> Option<u32> {
    (MIN_PROTOCOL_VERSION..=PROTOCOL_VERSION).contains(&client).then_some(client)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Request {
    Status,
    /// Scan now. Streams progress; answers with the report.
    Scan {
        mode: ScanMode,
        roots: Vec<PathBuf>,
    },
    /// The report of the last completed scan, if any.
    LastScan,
    /// Build a plan from the last scan.
    Plan {
        options: PlanOptions,
    },
    /// Carry out a plan. Streams progress; answers with what was measured.
    Apply {
        plan: Plan,
    },
    Managed,
    /// Turn a managed directory back into a plain one.
    Restore {
        path: PathBuf,
        assume_idle: bool,
    },
    History {
        limit: u32,
        offset: u32,
    },
    Totals,
    /// Stop automatic work, for `minutes` or until resumed. Managed directories stay served.
    Pause {
        minutes: Option<u64>,
    },
    Resume,
    /// Run the automatic cycle now instead of waiting for the schedule.
    RunNow,
    /// Read the configuration file again.
    Reload,
    /// Cancel the request with this id, sent earlier on the same connection.
    Cancel {
        request: u64,
    },
    /// Receive every event until the connection closes.
    Subscribe,
    /// Stop the daemon. Mounts are served by their own processes and stay up.
    Shutdown,
}

impl Request {
    /// Stable name, for logs.
    pub fn name(&self) -> &'static str {
        match self {
            Request::Status => "status",
            Request::Scan { .. } => "scan",
            Request::LastScan => "last-scan",
            Request::Plan { .. } => "plan",
            Request::Apply { .. } => "apply",
            Request::Managed => "managed",
            Request::Restore { .. } => "restore",
            Request::History { .. } => "history",
            Request::Totals => "totals",
            Request::Pause { .. } => "pause",
            Request::Resume => "resume",
            Request::RunNow => "run-now",
            Request::Reload => "reload",
            Request::Cancel { .. } => "cancel",
            Request::Subscribe => "subscribe",
            Request::Shutdown => "shutdown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "kebab-case")]
pub enum Response {
    Done,
    Status(Box<DaemonStatus>),
    Scan(Box<ScanReport>),
    LastScan(Option<Box<ScanReport>>),
    Plan(Box<Plan>),
    Apply(Box<ApplyReport>),
    Managed(Vec<ManagedStatus>),
    Restore(MigrationReport),
    History(Vec<HistoryEntry>),
    Totals(Totals),
}

/// What the daemon is doing right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobInfo {
    /// `scan`, `apply`, `restore` or `automatic`.
    pub kind: String,
    /// Seconds since the Unix epoch.
    pub started_at: i64,
    /// Who asked: `schedule`, `cli`, `desktop`.
    pub origin: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub version: String,
    pub pid: u32,
    pub started_at: i64,
    /// Automatic work is enabled in the configuration.
    pub automation: bool,
    pub paused: bool,
    /// When a timed pause ends; `None` with `paused` means until resumed.
    pub paused_until: Option<i64>,
    /// Why automatic work is being held back right now, if it is: `paused`, `on-battery`,
    /// `busy`, `low-memory`. Stable identifiers.
    pub holding: Option<String>,
    pub job: Option<JobInfo>,
    pub last_cycle_at: Option<i64>,
    pub next_cycle_at: Option<i64>,
    /// Managed directories, and how many of them are being served.
    pub managed: u32,
    pub mounted: u32,
    /// Volumes whose free space is below the configured threshold (mount points).
    pub disk_pressure: Vec<PathBuf>,
    pub totals: Totals,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "kebab-case")]
pub enum Event {
    Progress(Progress),
    /// The daemon's state changed (job started or ended, paused, resumed...).
    Status(Box<DaemonStatus>),
    /// Something the user should hear about; `key` is a message identifier.
    Notice {
        key: String,
        path: Option<PathBuf>,
        bytes: Option<u64>,
    },
}

/// Client to daemon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClientMessage {
    pub id: u64,
    pub request: Request,
}

/// Daemon to client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ServerMessage {
    Event {
        id: u64,
        event: Event,
    },
    /// The final message for a request.
    Result {
        id: u64,
        ok: Option<Response>,
        error: Option<ErrorInfo>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_keep_their_wire_form() {
        let line = serde_json::to_string(&ClientMessage { id: 7, request: Request::Pause { minutes: Some(30) } }).expect("encode");
        assert_eq!(line, r#"{"id":7,"request":{"type":"pause","minutes":30}}"#);
        let back: ClientMessage = serde_json::from_str(&line).expect("decode");
        assert_eq!(back.request.name(), "pause");
        let line = serde_json::to_string(&ServerMessage::Result { id: 7, ok: Some(Response::Done), error: None }).expect("encode");
        assert_eq!(line, r#"{"kind":"result","id":7,"ok":{"type":"done"},"error":null}"#);
        let event = ServerMessage::Event { id: 1, event: Event::Notice { key: "notice-done".into(), path: None, bytes: Some(5) } };
        let back: ServerMessage = serde_json::from_str(&serde_json::to_string(&event).expect("encode")).expect("decode");
        assert_eq!(back, event);
        // Unknown requests are an error to the receiver, never silently something else.
        assert!(serde_json::from_str::<ClientMessage>(r#"{"id":1,"request":{"type":"format-disk"}}"#).is_err());
    }

    #[test]
    fn only_known_versions_are_negotiated() {
        assert_eq!(negotiate(PROTOCOL_VERSION), Some(PROTOCOL_VERSION));
        assert_eq!(negotiate(0), None);
        assert_eq!(negotiate(PROTOCOL_VERSION + 1), None);
    }
}
