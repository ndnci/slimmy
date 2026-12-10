//! A small client for the Docker Engine API over its Unix socket: HTTP/1.1, JSON bodies,
//! one request per connection. Enough for the endpoints Slimmy uses, and nothing else to
//! audit.

// Without a Unix socket (Windows) the request path is a stub, so its helpers go unused there.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use serde_json::Value;
use slimmy_core::{Error, Result};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The API version requested. Supported by every Engine since 20.10 (2020).
pub const API_VERSION: &str = "v1.41";
const MAX_BODY: u64 = 256 << 20;

#[derive(Debug, Clone)]
pub struct Api {
    socket: PathBuf,
    timeout: Duration,
}

#[derive(Debug)]
pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn json(&self) -> Result<Value> {
        if self.body.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&self.body).map_err(|e| Error::Docker(format!("unreadable answer from Docker: {e}")))
    }

    /// The `message` field Docker puts in error bodies.
    pub fn message(&self) -> String {
        self.json()
            .ok()
            .and_then(|v| v.get("message").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(|| String::from_utf8_lossy(&self.body).trim().to_string())
    }
}

/// Percent-encode a query value or a path segment.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn read_body(reader: &mut BufReader<impl Read>, length: Option<u64>, chunked: bool) -> std::io::Result<Vec<u8>> {
    let mut body = Vec::new();
    let too_big = || std::io::Error::new(std::io::ErrorKind::InvalidData, "answer too large");
    if chunked {
        loop {
            let mut line = String::new();
            reader.read_line(&mut line)?;
            let size = u64::from_str_radix(line.trim().split(';').next().unwrap_or(""), 16)
                .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "bad chunk size"))?;
            if size == 0 {
                break;
            }
            if body.len() as u64 + size > MAX_BODY {
                return Err(too_big());
            }
            let start = body.len();
            body.resize(start + size as usize, 0);
            reader.read_exact(&mut body[start..])?;
            let mut crlf = [0u8; 2];
            reader.read_exact(&mut crlf)?;
        }
    } else if let Some(length) = length {
        if length > MAX_BODY {
            return Err(too_big());
        }
        body.resize(length as usize, 0);
        reader.read_exact(&mut body)?;
    } else {
        reader.take(MAX_BODY).read_to_end(&mut body)?;
    }
    Ok(body)
}

impl Api {
    /// An API handle for the socket at `socket`. Nothing is contacted yet.
    pub fn unix(socket: &Path) -> Api {
        Api { socket: socket.to_path_buf(), timeout: Duration::from_secs(120) }
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    #[cfg(unix)]
    pub fn request(&self, method: &str, path_and_query: &str) -> Result<Reply> {
        use std::os::unix::net::UnixStream;
        let unavailable = |e: std::io::Error| Error::Docker(format!("cannot reach Docker at {}: {e}", self.socket.display()));
        let mut stream = UnixStream::connect(&self.socket).map_err(unavailable)?;
        stream.set_read_timeout(Some(self.timeout)).and_then(|()| stream.set_write_timeout(Some(self.timeout))).map_err(unavailable)?;
        let request = format!(
            "{method} /{API_VERSION}{path_and_query} HTTP/1.1\r\nHost: docker\r\nUser-Agent: slimmy\r\nAccept: application/json\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).map_err(unavailable)?;
        let mut reader = BufReader::new(stream);
        let mut status_line = String::new();
        reader.read_line(&mut status_line).map_err(unavailable)?;
        let status: u16 = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|code| code.parse().ok())
            .ok_or_else(|| Error::Docker(format!("not an HTTP answer: {:?}", status_line.trim())))?;
        let (mut length, mut chunked) = (None, false);
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).map_err(unavailable)?;
            let header = header.trim();
            if header.is_empty() {
                break;
            }
            if let Some((name, value)) = header.split_once(':') {
                match name.trim().to_ascii_lowercase().as_str() {
                    "content-length" => length = value.trim().parse().ok(),
                    "transfer-encoding" => chunked = value.to_ascii_lowercase().contains("chunked"),
                    _ => {}
                }
            }
        }
        let body = if status == 204 || status == 304 { Vec::new() } else { read_body(&mut reader, length, chunked).map_err(unavailable)? };
        Ok(Reply { status, body })
    }

    #[cfg(not(unix))]
    pub fn request(&self, _method: &str, _path_and_query: &str) -> Result<Reply> {
        Err(Error::Unsupported("the Docker named-pipe transport is not implemented on this platform".into()))
    }

    /// `GET` returning JSON; any status but 200 is an error carrying Docker's message.
    pub fn get(&self, path_and_query: &str) -> Result<Value> {
        let reply = self.request("GET", path_and_query)?;
        if reply.status != 200 {
            return Err(Error::Docker(format!("GET {path_and_query}: {} ({})", reply.message(), reply.status)));
        }
        reply.json()
    }
}

#[cfg(all(test, unix))]
pub mod fake {
    //! A stand-in Docker daemon for tests: canned answers, and a record of what was asked.
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    pub struct FakeDocker {
        pub socket: PathBuf,
        pub requests: Arc<Mutex<Vec<String>>>,
        /// `"GET /images/json"` (path without version or query) to (status, body).
        pub answers: Arc<Mutex<HashMap<String, (u16, String)>>>,
        _dir: tempfile::TempDir,
    }

    impl FakeDocker {
        pub fn start() -> FakeDocker {
            let dir = tempfile::tempdir().expect("tempdir");
            let socket = dir.path().join("docker.sock");
            let listener = UnixListener::bind(&socket).expect("bind");
            let requests: Arc<Mutex<Vec<String>>> = Arc::default();
            let answers: Arc<Mutex<HashMap<String, (u16, String)>>> = Arc::default();
            let (seen, canned) = (requests.clone(), answers.clone());
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { break };
                    let mut reader = BufReader::new(stream.try_clone().expect("clone"));
                    let mut first = String::new();
                    if reader.read_line(&mut first).is_err() {
                        continue;
                    }
                    loop {
                        let mut header = String::new();
                        if reader.read_line(&mut header).is_err() || header.trim().is_empty() {
                            break;
                        }
                    }
                    let mut parts = first.split_whitespace();
                    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
                    let target = target.strip_prefix(&format!("/{}", super::API_VERSION)).unwrap_or(target);
                    seen.lock().expect("lock").push(format!("{method} {target}"));
                    let key = format!("{method} {}", target.split('?').next().unwrap_or(""));
                    let (status, body) = canned.lock().expect("lock").get(&key).cloned().unwrap_or((404, "{\"message\":\"no such thing\"}".into()));
                    // Alternate between the two framings a real daemon uses.
                    let answer = if body.len() % 2 == 0 {
                        format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len())
                    } else {
                        format!("HTTP/1.1 {status} X\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{body}\r\n0\r\n\r\n", body.len())
                    };
                    let _ = stream.write_all(answer.as_bytes());
                }
            });
            FakeDocker { socket, requests, answers, _dir: dir }
        }

        pub fn answer(&self, key: &str, status: u16, body: &str) {
            self.answers.lock().expect("lock").insert(key.to_string(), (status, body.to_string()));
        }

        pub fn asked(&self) -> Vec<String> {
            self.requests.lock().expect("lock").clone()
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn answers_are_read_in_both_framings_and_errors_carry_dockers_message() {
        let docker = fake::FakeDocker::start();
        docker.answer("GET /version", 200, "{\"Version\":\"28.3.3\"}");
        docker.answer("GET /info", 200, "{\"Driver\":\"overlay2\"}");
        docker.answer("DELETE /images/abc", 409, "{\"message\":\"image is being used by running container\"}");
        let api = Api::unix(&docker.socket);
        assert_eq!(api.get("/version").expect("version")["Version"], "28.3.3");
        assert_eq!(api.get("/info").expect("info")["Driver"], "overlay2");
        let reply = api.request("DELETE", "/images/abc?force=false").expect("request");
        assert_eq!((reply.status, reply.message().as_str()), (409, "image is being used by running container"));
        assert!(matches!(api.get("/nothing"), Err(Error::Docker(message)) if message.contains("no such thing") && message.contains("404")));
        assert_eq!(docker.asked(), ["GET /version", "GET /info", "DELETE /images/abc?force=false", "GET /nothing"]);
        assert!(matches!(Api::unix(Path::new("/nonexistent/docker.sock")).get("/version"), Err(Error::Docker(_))));
        assert_eq!(encode("{\"until\":[\"72h\"]}"), "%7B%22until%22%3A%5B%2272h%22%5D%7D");
    }
}
