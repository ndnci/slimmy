//! `slimmyd`: the background service. Started by the user's service manager (systemd user
//! unit, launchd agent) or by `slimmy daemon start`.

use slimmy_daemon::Daemon;
use slimmy_engine::{Engine, Layout};
use std::process::ExitCode;

/// Route termination signals to one thread that asks the daemon to stop. Must run before
/// any other thread exists, so that they all inherit the blocked mask.
#[cfg(unix)]
fn on_termination(stop: impl Fn() + Send + 'static) {
    // SAFETY: the signal set is initialized before use and outlives the calls.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            libc::sigaddset(&mut set, signal);
        }
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
        let _ = std::thread::Builder::new().name("signals".into()).spawn(move || {
            let mut signal = 0;
            libc::sigwait(&set, &mut signal);
            stop();
        });
    }
}

#[cfg(not(unix))]
fn on_termination(_stop: impl Fn() + Send + 'static) {}

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    match arguments.next().as_deref() {
        None | Some("run") => {}
        Some("--version" | "-V") => {
            println!("slimmyd {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some(_) => {
            eprintln!("usage: slimmyd [run | --version]\n\nThe Slimmy background service. Use `slimmy daemon` to control it.");
            return ExitCode::from(2);
        }
    }
    let filter = std::env::var("SLIMMY_LOG").unwrap_or_else(|_| "info".into());
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(filter))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .try_init();

    let layout = Layout::user();
    let socket = slimmy_core::paths::socket_path();
    let daemon = match Daemon::new(Box::new(move || Engine::open(layout.clone())), &socket) {
        Ok(daemon) => daemon,
        Err(error) => {
            eprintln!("slimmyd: {error}");
            return ExitCode::from(error.exit_code() as u8);
        }
    };
    on_termination(daemon.stopper());
    match daemon.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("slimmyd: {error}");
            ExitCode::from(error.exit_code() as u8)
        }
    }
}
