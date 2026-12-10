//! One application per user: starting Slimmy again while it runs (from the applications menu,
//! or after its window was closed) shows the running one instead of starting a second.
//!
//! The running application listens on a socket in the user's runtime directory, which only
//! the user can reach. A new start connects, says what it was asked (`open` or `onboarding`)
//! and exits.

/// What a later start asks the running application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Open,
    Onboarding,
}

#[cfg(unix)]
fn socket() -> std::path::PathBuf {
    slimmy_engine::Layout::user().runtime_dir.join("desktop.sock")
}

/// Hand `request` to a running application. True when one took it: this start ends there.
#[cfg(unix)]
pub fn forward(request: Request) -> bool {
    use std::io::Write;
    let Ok(mut stream) = std::os::unix::net::UnixStream::connect(socket()) else { return false };
    let line: &[u8] = if request == Request::Onboarding { b"onboarding\n" } else { b"open\n" };
    stream.write_all(line).is_ok()
}

#[cfg(not(unix))]
pub fn forward(_: Request) -> bool {
    false
}

/// Whether an application is running, without asking it anything.
#[cfg(unix)]
pub fn running() -> bool {
    std::os::unix::net::UnixStream::connect(socket()).is_ok()
}

#[cfg(not(unix))]
pub fn running() -> bool {
    false
}

/// Let the next start run on its own: used to restart on a new version, whose start must not
/// hand over to this one.
#[cfg(unix)]
pub fn release() {
    let _ = std::fs::remove_file(socket());
}

#[cfg(not(unix))]
pub fn release() {}

/// Listen for later starts; each request is passed to `deliver`, from a background thread.
/// Without a socket (another listener won a race, no runtime directory) Slimmy simply runs
/// on its own.
#[cfg(unix)]
pub fn listen(deliver: impl Fn(Request) + Send + 'static) {
    use std::io::{BufRead, Read};
    let path = socket();
    if let Some(dir) = path.parent()
        && slimmy_platform::safefs::create_private_dir(dir).is_err()
    {
        return;
    }
    // Nobody answered on it: what is left is a socket of an application that ended.
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = std::os::unix::net::UnixListener::bind(&path) else { return };
    let _ = std::thread::Builder::new().name("slimmy-instance".into()).spawn(move || {
        for stream in listener.incoming().flatten() {
            // A peer that says nothing does not hold the next one up.
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(1)));
            let mut line = String::new();
            let _ = std::io::BufReader::new(stream.take(64)).read_line(&mut line);
            match line.trim() {
                "open" => deliver(Request::Open),
                "onboarding" => deliver(Request::Onboarding),
                // Someone checking that Slimmy runs.
                _ => {}
            }
        }
    });
}

#[cfg(not(unix))]
pub fn listen(_: impl Fn(Request) + Send + 'static) {}
