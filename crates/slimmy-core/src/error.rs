//! Errors carry a stable machine-readable `code`. The English text is for logs; user interfaces
//! translate the code through the i18n layer (`error-<code>` messages).

use std::{io, path::Path};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{context}: {source}")]
    Io {
        context: String,
        #[source]
        source: io::Error,
    },
    #[error("invalid configuration: {0}")]
    Config(String),
    #[error("invalid argument: {0}")]
    Invalid(String),
    #[error("not supported here: {0}")]
    Unsupported(String),
    #[error("resource is in use: {0}")]
    Busy(String),
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("integrity check failed: {0}")]
    Integrity(String),
    #[error("not enough free space: {needed} bytes needed, {available} available")]
    NoSpace { needed: u64, available: u64 },
    #[error("operation cancelled")]
    Cancelled,
    #[error("refused by a safety rule: {0}")]
    Refused(String),
    #[error("protocol error: {0}")]
    Protocol(String),
    #[error("docker: {0}")]
    Docker(String),
    #[error("state database: {0}")]
    Db(String),
    #[error("daemon is not running")]
    DaemonUnavailable,
    #[error("network: {0}")]
    Network(String),
}

impl Error {
    /// Stable identifier used in JSON output, IPC and translations. Never rename a released code.
    pub fn code(&self) -> &'static str {
        match self {
            Error::Io { source, .. } => match source.kind() {
                io::ErrorKind::PermissionDenied => "permission-denied",
                io::ErrorKind::NotFound => "not-found",
                io::ErrorKind::StorageFull => "no-space",
                _ => "io",
            },
            Error::Config(_) => "config",
            Error::Invalid(_) => "invalid",
            Error::Unsupported(_) => "unsupported",
            Error::Busy(_) => "busy",
            Error::PermissionDenied(_) => "permission-denied",
            Error::NotFound(_) => "not-found",
            Error::Integrity(_) => "integrity",
            Error::NoSpace { .. } => "no-space",
            Error::Cancelled => "cancelled",
            Error::Refused(_) => "refused",
            Error::Protocol(_) => "protocol",
            Error::Docker(_) => "docker",
            Error::Db(_) => "db",
            Error::DaemonUnavailable => "daemon-unavailable",
            Error::Network(_) => "network",
        }
    }

    /// Process exit code used by the CLI. Documented in the CLI reference.
    pub fn exit_code(&self) -> i32 {
        match self.code() {
            "invalid" | "config" => 2,
            "not-found" => 3,
            "permission-denied" => 4,
            "busy" => 5,
            "unsupported" => 6,
            "integrity" => 7,
            "no-space" => 8,
            "cancelled" => 9,
            "refused" => 10,
            "daemon-unavailable" => 11,
            "network" => 13,
            _ => 1,
        }
    }

    pub fn io(context: impl Into<String>, source: io::Error) -> Self {
        Error::Io { context: context.into(), source }
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self, Error::Cancelled)
    }
}

/// Attach a path to an I/O error without repeating boilerplate at each call site.
pub trait IoContext<T> {
    fn at(self, path: &Path) -> Result<T>;
    fn ctx(self, context: &str) -> Result<T>;
}

impl<T> IoContext<T> for io::Result<T> {
    fn at(self, path: &Path) -> Result<T> {
        self.map_err(|e| Error::io(path.display().to_string(), e))
    }
    fn ctx(self, context: &str) -> Result<T> {
        self.map_err(|e| Error::io(context, e))
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Protocol(e.to_string())
    }
}

/// Serializable form of an error, used over IPC and in `--json` output.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ErrorInfo {
    pub code: String,
    pub message: String,
}

impl From<&Error> for ErrorInfo {
    fn from(e: &Error) -> Self {
        ErrorInfo { code: e.code().to_string(), message: e.to_string() }
    }
}

impl ErrorInfo {
    /// Rebuild a typed error on the receiving side of an IPC call.
    pub fn into_error(self) -> Error {
        // The message was produced by `Display`, which starts with the variant's own words;
        // they are taken off again so that a round trip does not repeat them.
        let message = self.message;
        let rebuild = |make: fn(String) -> Error| {
            let prefix = make(String::new()).to_string();
            make(message.strip_prefix(&prefix).unwrap_or(&message).to_string())
        };
        match self.code.as_str() {
            "config" => rebuild(Error::Config),
            "invalid" => rebuild(Error::Invalid),
            "unsupported" => rebuild(Error::Unsupported),
            "busy" => rebuild(Error::Busy),
            "permission-denied" => rebuild(Error::PermissionDenied),
            "not-found" => rebuild(Error::NotFound),
            "integrity" => rebuild(Error::Integrity),
            "cancelled" => Error::Cancelled,
            "refused" => rebuild(Error::Refused),
            "docker" => rebuild(Error::Docker),
            "db" => rebuild(Error::Db),
            "daemon-unavailable" => Error::DaemonUnavailable,
            _ => Error::Protocol(message),
        }
    }
}
