//! The socket itself: where it lives, who may connect, and line framing.

use crate::protocol::MAX_LINE_BYTES;
use serde::Serialize;
use serde::de::DeserializeOwned;
use slimmy_core::{Error, Result};
use std::io::{BufRead, BufReader, Read, Write};

#[cfg(unix)]
pub use std::os::unix::net::{UnixListener as Listener, UnixStream as Stream};
#[cfg(not(unix))]
pub use unsupported::{Listener, Stream};

/// The protocol has no transport on Windows yet (named pipes are planned): no connection can
/// be made and no daemon can listen, so values of these types never exist. Programs still
/// build, and report that the daemon is unavailable.
#[cfg(not(unix))]
mod unsupported {
    use std::io;
    use std::path::Path;

    pub enum Stream {}

    impl Stream {
        pub fn connect(_: &Path) -> io::Result<Stream> {
            Err(io::Error::new(io::ErrorKind::Unsupported, "the daemon's protocol is not available on this system yet"))
        }

        pub fn try_clone(&self) -> io::Result<Stream> {
            match *self {}
        }
    }

    impl io::Read for Stream {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            match *self {}
        }
    }

    impl io::Write for Stream {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            match *self {}
        }

        fn flush(&mut self) -> io::Result<()> {
            match *self {}
        }
    }

    pub enum Listener {}

    impl Listener {
        pub fn incoming(&self) -> std::iter::Empty<io::Result<Stream>> {
            match *self {}
        }
    }
}

fn io(context: &str) -> impl Fn(std::io::Error) -> Error + '_ {
    move |e| Error::io(context.to_string(), e)
}

/// Write one message as one line.
pub fn send<T: Serialize>(stream: &mut impl Write, message: &T) -> Result<()> {
    let mut line = serde_json::to_vec(message).map_err(|e| Error::Protocol(e.to_string()))?;
    line.push(b'\n');
    stream.write_all(&line).and_then(|()| stream.flush()).map_err(io("socket write"))
}

/// Read one line and decode it. `Ok(None)` is an orderly end of the connection.
pub fn receive<T: DeserializeOwned>(reader: &mut BufReader<impl Read>) -> Result<Option<T>> {
    let mut line = Vec::new();
    let read = reader.by_ref().take(MAX_LINE_BYTES as u64 + 1).read_until(b'\n', &mut line).map_err(io("socket read"))?;
    if read == 0 {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') {
        return Err(Error::Protocol(if line.len() > MAX_LINE_BYTES {
            "message too long".into()
        } else {
            "connection closed in the middle of a message".into()
        }));
    }
    serde_json::from_slice(&line).map(Some).map_err(|e| Error::Protocol(format!("unreadable message: {e}")))
}

/// The user on the other end of a connection, as the kernel knows it.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn peer_uid(stream: &Stream) -> Result<u32> {
    use std::os::fd::AsRawFd;
    // SAFETY: `credentials` and `length` are valid for the call and sized as declared.
    unsafe {
        let mut credentials: libc::ucred = std::mem::zeroed();
        let mut length = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        if libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut credentials).cast(), &mut length) != 0 {
            return Err(Error::io("peer credentials", std::io::Error::last_os_error()));
        }
        Ok(credentials.uid)
    }
}

#[cfg(not(unix))]
pub fn peer_uid(stream: &Stream) -> Result<u32> {
    match *stream {}
}

#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
pub fn peer_uid(stream: &Stream) -> Result<u32> {
    use std::os::fd::AsRawFd;
    let (mut uid, mut gid) = (0, 0);
    // SAFETY: both pointers are valid for writes.
    if unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) } != 0 {
        return Err(Error::io("peer credentials", std::io::Error::last_os_error()));
    }
    Ok(uid)
}

/// Create the listening socket, private to the user. A socket file left by a daemon that is
/// gone is replaced; one that still answers means a daemon is already running.
#[cfg(unix)]
pub fn bind(path: &std::path::Path) -> Result<Listener> {
    use std::os::unix::fs::PermissionsExt;
    let display = path.display().to_string();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io(&display))?;
        std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700)).map_err(io(&display))?;
    }
    if path.exists() {
        if Stream::connect(path).is_ok() {
            return Err(Error::Busy("a Slimmy daemon is already running".into()));
        }
        std::fs::remove_file(path).map_err(io(&display))?;
    }
    let listener = Listener::bind(path).map_err(io(&display))?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(io(&display))?;
    Ok(listener)
}

#[cfg(unix)]
pub fn connect(path: &std::path::Path) -> Result<Stream> {
    Stream::connect(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused => Error::DaemonUnavailable,
        _ => Error::io(path.display().to_string(), e),
    })
}

#[cfg(not(unix))]
pub fn bind(_: &std::path::Path) -> Result<Listener> {
    Err(Error::Unsupported("the daemon's protocol is not available on this system yet".into()))
}

#[cfg(not(unix))]
pub fn connect(_: &std::path::Path) -> Result<Stream> {
    Err(Error::DaemonUnavailable)
}
