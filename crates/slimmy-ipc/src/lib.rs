//! The local protocol between the daemon and its clients (CLI, desktop).
//!
//! * Transport: a Unix domain socket in the user's runtime directory, mode 0600 in a 0700
//!   directory. No TCP port is ever opened.
//! * Authentication: the kernel reports who connected; anyone but the daemon's own user is
//!   refused before a single request is read.
//! * Framing: one JSON document per line, in both directions.
//! * Versioning: the client says which protocol it speaks; the daemon answers with its own
//!   range, and both sides refuse a version they do not know rather than guess.
//! * Each request carries an id. The daemon answers with any number of events, then exactly
//!   one final message for that id. A request can be cancelled by id from the same connection.

pub mod client;
pub mod protocol;
pub mod server;
mod transport;

pub use client::{Canceller, Client};
pub use protocol::{DaemonStatus, Event, Hello, JobInfo, PROTOCOL_VERSION, Request, Response, Welcome};
pub use server::{Handler, Responder, Server};
