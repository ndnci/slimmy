//! The client's side: connect, agree on a version, call, and optionally cancel.

use crate::protocol::{ClientMessage, Event, Hello, PROTOCOL_VERSION, Request, Response, ServerMessage, Welcome};
use crate::transport::{self, Stream};
use slimmy_core::{Error, Result};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct Client {
    path: PathBuf,
    name: String,
    reader: BufReader<Stream>,
    writer: Arc<Mutex<Stream>>,
    next_id: Arc<AtomicU64>,
    pub welcome: Welcome,
}

/// Cancels one request from another thread while [`Client::call`] is waiting for it.
#[derive(Clone)]
pub struct Canceller {
    writer: Arc<Mutex<Stream>>,
    next_id: Arc<AtomicU64>,
    target: u64,
}

impl Canceller {
    pub fn cancel(&self) {
        let message = ClientMessage { id: self.next_id.fetch_add(1, Ordering::SeqCst), request: Request::Cancel { request: self.target } };
        let mut writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        let _ = transport::send(&mut *writer, &message);
    }
}

fn open(path: &Path, name: &str) -> Result<(BufReader<Stream>, Arc<Mutex<Stream>>, Welcome)> {
    let stream = transport::connect(path)?;
    let mut writer = stream.try_clone().map_err(|e| Error::io("socket", e))?;
    let mut reader = BufReader::new(stream);
    transport::send(&mut writer, &Hello { protocol: PROTOCOL_VERSION, client: name.to_string(), version: env!("CARGO_PKG_VERSION").into() })?;
    let welcome: Welcome = transport::receive(&mut reader)?.ok_or(Error::DaemonUnavailable)?;
    if welcome.protocol.is_none() {
        return Err(Error::Protocol(format!(
            "the running daemon ({}) speaks protocol {} to {}, this program speaks {}; restart the daemon after an upgrade",
            welcome.daemon_version, welcome.min_protocol, welcome.max_protocol, PROTOCOL_VERSION
        )));
    }
    Ok((reader, Arc::new(Mutex::new(writer)), welcome))
}

impl Client {
    /// Connect to the daemon listening on `path`. [`Error::DaemonUnavailable`] when none is.
    pub fn connect(path: &Path, name: &str) -> Result<Client> {
        let (reader, writer, welcome) = open(path, name)?;
        Ok(Client { path: path.to_path_buf(), name: name.to_string(), reader, writer, next_id: Arc::new(AtomicU64::new(1)), welcome })
    }

    /// Connect again after the connection was lost, waiting a little longer each time.
    pub fn reconnect(&mut self, attempts: u32) -> Result<()> {
        let mut last = Error::DaemonUnavailable;
        for attempt in 0..attempts.max(1) {
            match open(&self.path, &self.name) {
                Ok((reader, writer, welcome)) => {
                    (self.reader, self.writer, self.welcome) = (reader, writer, welcome);
                    return Ok(());
                }
                // A version mismatch will not heal by waiting.
                Err(error @ Error::Protocol(_)) => return Err(error),
                Err(error) => last = error,
            }
            std::thread::sleep(Duration::from_millis(100 << attempt.min(5)));
        }
        Err(last)
    }

    fn send(&mut self, request: &Request) -> Result<u64> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let mut writer = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        transport::send(&mut *writer, &ClientMessage { id, request: request.clone() })?;
        Ok(id)
    }

    /// Send a request and return a handle that can cancel it; follow with [`Client::wait`].
    pub fn start(&mut self, request: &Request) -> Result<(u64, Canceller)> {
        let id = match self.send(request) {
            Ok(id) => id,
            // Nothing was accepted yet, so sending again cannot run the request twice.
            Err(Error::Io { .. }) => {
                self.reconnect(3)?;
                self.send(request)?
            }
            Err(error) => return Err(error),
        };
        Ok((id, Canceller { writer: self.writer.clone(), next_id: self.next_id.clone(), target: id }))
    }

    /// Read until the final answer of request `id`, handing its events to `on_event`.
    pub fn wait(&mut self, id: u64, on_event: &mut dyn FnMut(Event)) -> Result<Response> {
        loop {
            match transport::receive::<ServerMessage>(&mut self.reader)? {
                None => return Err(Error::DaemonUnavailable),
                Some(ServerMessage::Event { id: of, event }) if of == id => on_event(event),
                Some(ServerMessage::Result { id: of, ok, error }) if of == id => {
                    return match (ok, error) {
                        (Some(response), _) => Ok(response),
                        (None, Some(error)) => Err(error.into_error()),
                        (None, None) => Err(Error::Protocol("an answer with neither result nor error".into())),
                    };
                }
                // Answers to cancel messages and events of finished requests.
                Some(_) => {}
            }
        }
    }

    /// Send a request and wait for its answer.
    pub fn call(&mut self, request: &Request, on_event: &mut dyn FnMut(Event)) -> Result<Response> {
        let (id, _) = self.start(request)?;
        self.wait(id, on_event)
    }

    /// A request without events.
    pub fn ask(&mut self, request: &Request) -> Result<Response> {
        self.call(request, &mut |_| {})
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::server::{Handler, Responder, Server};
    use slimmy_core::progress::{CancelToken, Progress};
    use std::io::Write;

    struct Echo;

    impl Handler for Echo {
        fn handle(&self, request: Request, responder: &Responder, cancel: &CancelToken) -> Result<Response> {
            match request {
                Request::Status => Ok(Response::Status(Box::default())),
                Request::Resume => Err(Error::Busy(format!("asked by {}", responder.client))),
                // A long job: reports progress until it is cancelled.
                Request::RunNow => {
                    for step in 0..2000u64 {
                        cancel.checkpoint()?;
                        responder.event(Event::Progress(Progress { phase: "test".into(), files_processed: step, ..Default::default() }));
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Ok(Response::Done)
                }
                _ => Ok(Response::Done),
            }
        }
    }

    fn serve(dir: &Path) -> (PathBuf, impl Fn() + Send + Sync + 'static, std::thread::JoinHandle<()>) {
        let path = dir.join("run/slimmyd.sock");
        let server = Server::bind(&path, slimmy_platform_uid()).expect("bind");
        let stop = server.stopper();
        let thread = std::thread::spawn(move || server.run(Arc::new(Echo)));
        (path, stop, thread)
    }

    fn slimmy_platform_uid() -> u32 {
        // SAFETY: getuid has no failure mode.
        unsafe { libc::getuid() }
    }

    #[test]
    fn requests_events_errors_and_cancellation_travel_both_ways() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (path, stop, thread) = serve(dir.path());
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&path).expect("socket").permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::metadata(path.parent().expect("parent")).expect("dir").permissions().mode() & 0o777, 0o700);
        // A second daemon on the same socket is refused while the first one answers.
        assert!(matches!(Server::bind(&path, slimmy_platform_uid()), Err(Error::Busy(_))));

        let mut client = Client::connect(&path, "test").expect("connect");
        assert_eq!(client.welcome.protocol, Some(PROTOCOL_VERSION));
        assert!(matches!(client.ask(&Request::Status), Ok(Response::Status(_))));
        // Errors keep their machine code across the wire.
        match client.ask(&Request::Resume) {
            Err(Error::Busy(message)) => assert!(message.contains("asked by test"), "{message}"),
            other => panic!("{other:?}"),
        }

        // A running request streams events and stops when cancelled.
        let (id, canceller) = client.start(&Request::RunNow).expect("start");
        let mut seen = 0;
        let result = client.wait(id, &mut |event| {
            assert!(matches!(event, Event::Progress(_)));
            seen += 1;
            if seen == 3 {
                canceller.cancel();
            }
        });
        assert!(matches!(result, Err(Error::Cancelled)), "{result:?}");
        assert!((3..2000).contains(&seen));
        // The connection is still good afterwards.
        assert!(matches!(client.ask(&Request::Pause { minutes: None }), Ok(Response::Done)));

        stop();
        thread.join().expect("server thread");
        assert!(!path.exists(), "the socket file is removed on shutdown");
        assert!(matches!(Client::connect(&path, "test"), Err(Error::DaemonUnavailable)));
    }

    #[test]
    fn an_unknown_protocol_version_is_refused_with_the_supported_range() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (path, stop, thread) = serve(dir.path());
        let mut stream = Stream::connect(&path).expect("connect");
        let hello = Hello { protocol: PROTOCOL_VERSION + 41, client: "future".into(), version: "9.9.9".into() };
        stream.write_all(format!("{}\n", serde_json::to_string(&hello).expect("encode")).as_bytes()).expect("write");
        let mut reader = BufReader::new(stream.try_clone().expect("clone"));
        let welcome: Welcome = transport::receive(&mut reader).expect("read").expect("a welcome");
        assert_eq!((welcome.protocol, welcome.max_protocol), (None, PROTOCOL_VERSION));
        // The daemon hangs up; nothing else is ever answered.
        assert!(transport::receive::<ServerMessage>(&mut reader).expect("read").is_none());

        // Garbage instead of a greeting just ends that connection; the daemon lives on.
        let mut junk = Stream::connect(&path).expect("connect");
        junk.write_all(b"GET / HTTP/1.1\r\n\r\n").expect("write");
        drop(junk);
        assert!(Client::connect(&path, "test").is_ok());
        stop();
        thread.join().expect("server thread");
    }

    #[test]
    fn a_client_reconnects_to_a_restarted_daemon() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (path, stop, thread) = serve(dir.path());
        let mut client = Client::connect(&path, "test").expect("connect");
        stop();
        thread.join().expect("server thread");
        let (_, stop, thread) = serve(dir.path());
        // The old connection is dead; the call notices, reconnects and goes through.
        assert!(client.reconnect(5).is_ok());
        assert!(matches!(client.ask(&Request::Status), Ok(Response::Status(_))));
        stop();
        thread.join().expect("server thread");
    }
}
