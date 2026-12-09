//! The daemon's side: accept, authenticate, and run each request on its own thread so that
//! a long one can stream events and be cancelled while it runs.

use crate::protocol::{ClientMessage, Event, Hello, Request, Response, ServerMessage, Welcome, negotiate};
use crate::protocol::{MIN_PROTOCOL_VERSION, PROTOCOL_VERSION};
use crate::transport::{self, Listener, Stream};
use slimmy_core::error::ErrorInfo;
use slimmy_core::progress::{CancelToken, Progress, ProgressSink};
use slimmy_core::{Error, Result};
use std::collections::HashMap;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Where a request's events and final answer go.
#[derive(Clone)]
pub struct Responder {
    id: u64,
    writer: Arc<Mutex<Stream>>,
    /// Who connected (`cli`, `desktop`), as it said in its greeting.
    pub client: Arc<str>,
}

impl Responder {
    /// Send an event. `false` once the client is gone.
    pub fn event(&self, event: Event) -> bool {
        let mut writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        transport::send(&mut *writer, &ServerMessage::Event { id: self.id, event }).is_ok()
    }

    fn finish(&self, result: Result<Response>) {
        let message = match result {
            Ok(response) => ServerMessage::Result { id: self.id, ok: Some(response), error: None },
            Err(error) => ServerMessage::Result { id: self.id, ok: None, error: Some(ErrorInfo::from(&error)) },
        };
        let mut writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        let _ = transport::send(&mut *writer, &message);
    }
}

impl ProgressSink for Responder {
    fn update(&self, progress: &Progress) {
        self.event(Event::Progress(progress.clone()));
    }
}

/// What the daemon does with a request. Called on a thread of its own.
pub trait Handler: Send + Sync + 'static {
    fn handle(&self, request: Request, responder: &Responder, cancel: &CancelToken) -> Result<Response>;
}

pub struct Server {
    listener: Listener,
    path: PathBuf,
    uid: u32,
    stop: Arc<AtomicBool>,
}

impl Server {
    /// Listen on `path`, accepting only connections from user `uid`.
    pub fn bind(path: &Path, uid: u32) -> Result<Server> {
        Ok(Server { listener: transport::bind(path)?, path: path.to_path_buf(), uid, stop: Arc::new(AtomicBool::new(false)) })
    }

    /// A handle that makes [`Server::run`] return.
    pub fn stopper(&self) -> impl Fn() + Send + Sync + 'static + use<> {
        let (stop, path) = (self.stop.clone(), self.path.clone());
        move || {
            stop.store(true, Ordering::SeqCst);
            // Wake the accept loop.
            let _ = Stream::connect(&path);
        }
    }

    /// Serve until stopped.
    pub fn run(&self, handler: Arc<dyn Handler>) {
        for stream in self.listener.incoming() {
            if self.stop.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = stream else { continue };
            // The check that matters: the kernel says who this is.
            match transport::peer_uid(&stream) {
                Ok(uid) if uid == self.uid => {}
                Ok(uid) => {
                    tracing::warn!(uid, "refused a connection from another user");
                    continue;
                }
                Err(error) => {
                    tracing::warn!(%error, "refused a connection whose peer could not be identified");
                    continue;
                }
            }
            let handler = handler.clone();
            let spawned = std::thread::Builder::new().name("ipc-connection".into()).spawn(move || {
                if let Err(error) = connection(stream, handler) {
                    tracing::debug!(%error, "connection ended");
                }
            });
            if let Err(error) = spawned {
                tracing::error!(%error, "could not start a connection thread");
            }
        }
        let _ = std::fs::remove_file(&self.path);
    }
}

fn connection(stream: Stream, handler: Arc<dyn Handler>) -> Result<()> {
    let writer = Arc::new(Mutex::new(stream.try_clone().map_err(|e| Error::io("socket", e))?));
    let mut reader = BufReader::new(stream);
    let Some(hello) = transport::receive::<Hello>(&mut reader)? else { return Ok(()) };
    let protocol = negotiate(hello.protocol);
    {
        let mut writer = writer.lock().unwrap_or_else(|e| e.into_inner());
        transport::send(
            &mut *writer,
            &Welcome {
                protocol,
                min_protocol: MIN_PROTOCOL_VERSION,
                max_protocol: PROTOCOL_VERSION,
                daemon_version: env!("CARGO_PKG_VERSION").into(),
                pid: std::process::id(),
            },
        )?;
    }
    if protocol.is_none() {
        return Err(Error::Protocol(format!(
            "client {} {} speaks protocol {}, which this daemon does not",
            hello.client, hello.version, hello.protocol
        )));
    }
    let client: Arc<str> = hello.client.into();
    let running: Arc<Mutex<HashMap<u64, CancelToken>>> = Arc::default();
    while let Some(message) = transport::receive::<ClientMessage>(&mut reader)? {
        let responder = Responder { id: message.id, writer: writer.clone(), client: client.clone() };
        if let Request::Cancel { request } = message.request {
            let found = running.lock().unwrap_or_else(|e| e.into_inner()).get(&request).map(CancelToken::cancel).is_some();
            responder.finish(if found { Ok(Response::Done) } else { Err(Error::NotFound(format!("request {request}"))) });
            continue;
        }
        let cancel = CancelToken::new();
        running.lock().unwrap_or_else(|e| e.into_inner()).insert(message.id, cancel.clone());
        let (handler, running, name) = (handler.clone(), running.clone(), message.request.name());
        let spawned = std::thread::Builder::new().name(format!("ipc-{name}")).spawn({
            let responder = responder.clone();
            move || {
                let result = handler.handle(message.request, &responder, &cancel);
                running.lock().unwrap_or_else(|e| e.into_inner()).remove(&message.id);
                responder.finish(result);
            }
        });
        if let Err(error) = spawned {
            responder.finish(Err(Error::io("request thread", error)));
        }
    }
    // The client went away. Its jobs belong to the daemon and run to their end; only
    // subscriptions stop, by failing to write.
    Ok(())
}
