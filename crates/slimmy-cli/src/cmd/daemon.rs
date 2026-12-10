//! `slimmy daemon`, `slimmy pause` and `slimmy resume`.

use super::scan::{daemon_lines, service_id};
use super::{daemon as connect, socket};
use crate::args::{DaemonCommand, PauseArgs};
use crate::out::{Ctx, Exit, parse_minutes};
use serde::Serialize;
use slimmy_core::{Error, Result};
use slimmy_engine::Engine;
use slimmy_ipc::{Client, DaemonStatus, Request, Response};
use slimmy_platform::service::{self, ServiceState};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The `slimmyd` executable: next to this one, or in `PATH`.
pub fn daemon_executable() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("SLIMMYD_BIN") {
        return Some(PathBuf::from(explicit));
    }
    let name = if cfg!(windows) { "slimmyd.exe" } else { "slimmyd" };
    let sibling = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join(name)));
    match sibling {
        Some(path) if path.is_file() => Some(path),
        _ => slimmy_platform::which("slimmyd"),
    }
}

fn status_of(engine: &Engine) -> Option<DaemonStatus> {
    let mut client = connect(engine)?;
    match client.ask(&Request::Status) {
        Ok(Response::Status(status)) => Some(*status),
        _ => None,
    }
}

fn wait_for(engine: &Engine, running: bool, patience: Duration) -> bool {
    let deadline = Instant::now() + patience;
    loop {
        if Client::connect(&socket(engine), "cli").is_ok() == running {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn service_manager(arguments: &[&str]) -> bool {
    let (program, prefix): (&str, &[&str]) = if cfg!(target_os = "macos") { ("launchctl", &[]) } else { ("systemctl", &["--user"]) };
    Command::new(program)
        .args(prefix)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn start(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    if let Some(status) = status_of(engine) {
        ctx.emit(&status)?;
        ctx.say(ctx.t("daemon-already-running"));
        return Ok(Exit::Ok);
    }
    let through_service = match service::state() {
        ServiceState::Installed | ServiceState::Running if cfg!(target_os = "linux") => service_manager(&["start", service::SYSTEMD_UNIT]),
        ServiceState::Installed | ServiceState::Running if cfg!(target_os = "macos") => {
            service_manager(&["kickstart", &format!("gui/{}/{}", slimmy_platform::current_uid(), service::LAUNCHD_LABEL)])
        }
        _ => false,
    };
    if !through_service {
        let executable = daemon_executable().ok_or_else(|| Error::NotFound(ctx.t("daemon-executable-missing")))?;
        let log_dir = engine.layout.log_dir();
        std::fs::create_dir_all(&log_dir).map_err(|e| Error::io(log_dir.display().to_string(), e))?;
        let log_path = log_dir.join("daemon.log");
        let log = std::fs::OpenOptions::new().create(true).append(true).open(&log_path).map_err(|e| Error::io(log_path.display().to_string(), e))?;
        let errors = log.try_clone().map_err(|e| Error::io(log_path.display().to_string(), e))?;
        let mut command = Command::new(&executable);
        command.arg("run").stdin(Stdio::null()).stdout(log).stderr(errors);
        #[cfg(unix)]
        {
            // Its own process group: closing this terminal or pressing Ctrl-C does not stop it.
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        command.spawn().map_err(|e| Error::io(executable.display().to_string(), e))?;
    }
    if !wait_for(engine, true, Duration::from_secs(10)) {
        return Err(Error::DaemonUnavailable);
    }
    let status = status_of(engine).ok_or(Error::DaemonUnavailable)?;
    ctx.emit(&status)?;
    ctx.say(ctx.t("daemon-started"));
    Ok(Exit::Ok)
}

fn stop(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    #[derive(Serialize)]
    struct Stopped {
        was_running: bool,
        still_mounted: usize,
    }
    let mounted = engine.managed().iter().filter(|m| m.state == "mounted").count();
    let Some(mut client) = connect(engine) else {
        ctx.emit(&Stopped { was_running: false, still_mounted: mounted })?;
        ctx.say(ctx.t("daemon-not-running"));
        return Ok(Exit::Ok);
    };
    // Under a service manager, stop through it so that it does not start the daemon again.
    let through_service = service::state() == ServiceState::Running
        && if cfg!(target_os = "linux") {
            service_manager(&["stop", service::SYSTEMD_UNIT])
        } else if cfg!(target_os = "macos") {
            service_manager(&["kill", "SIGTERM", &format!("gui/{}/{}", slimmy_platform::current_uid(), service::LAUNCHD_LABEL)])
        } else {
            false
        };
    if !through_service {
        match client.ask(&Request::Shutdown) {
            Ok(_) | Err(Error::Protocol(_)) | Err(Error::Io { .. }) => {}
            Err(error) => return Err(error),
        }
    }
    if !wait_for(engine, false, Duration::from_secs(15)) {
        return Err(Error::Busy(ctx.t("daemon-stop-timeout")));
    }
    ctx.emit(&Stopped { was_running: true, still_mounted: mounted })?;
    ctx.say(ctx.t("daemon-stopped"));
    if mounted > 0 {
        // Mount helpers are separate processes: the files stay readable and writable.
        ctx.say(ctx.f("daemon-stopped-mounts", &[("count", mounted.into())]));
    }
    Ok(Exit::Ok)
}

pub fn daemon(ctx: &Ctx, engine: &Engine, command: DaemonCommand) -> Result<Exit> {
    match command {
        DaemonCommand::Start => start(ctx, engine),
        DaemonCommand::Stop => stop(ctx, engine),
        DaemonCommand::Status => {
            #[derive(Serialize)]
            struct Document {
                running: bool,
                service: ServiceState,
                status: Option<DaemonStatus>,
            }
            let document = Document { status: status_of(engine), running: false, service: service::state() };
            let document = Document { running: document.status.is_some(), ..document };
            ctx.emit(&document)?;
            match &document.status {
                Some(status) => daemon_lines(ctx, status),
                None => ctx.say(ctx.t("daemon-not-running")),
            }
            ctx.say(ctx.i18n.id("service", service_id(document.service)));
            Ok(if document.running { Exit::Ok } else { Exit::Problems })
        }
        DaemonCommand::Install => {
            let executable = daemon_executable().ok_or_else(|| Error::NotFound(ctx.t("daemon-executable-missing")))?;
            // A daemon started by hand would hold the socket the service needs.
            if service::state() != ServiceState::Running
                && let Some(mut client) = connect(engine)
            {
                let _ = client.ask(&Request::Shutdown);
                wait_for(engine, false, Duration::from_secs(15));
            }
            service::install(&executable)?;
            ctx.emit(&serde_json::json!({ "installed": true, "executable": executable }))?;
            ctx.say(ctx.t("daemon-installed"));
            Ok(Exit::Ok)
        }
        DaemonCommand::Uninstall => {
            let stores = engine.managed_brief().into_iter().filter(|m| m.is_store()).count();
            if stores > 0 {
                // Without the service nothing brings the mounts back after a restart.
                ctx.note(ctx.f("daemon-uninstall-warning", &[("count", stores.into())]));
                if !ctx.confirm(&ctx.t("daemon-uninstall-confirm"))? {
                    return Err(Error::Cancelled);
                }
            }
            service::uninstall()?;
            ctx.emit(&serde_json::json!({ "installed": false, "managed_directories": stores }))?;
            ctx.say(ctx.t("daemon-uninstalled"));
            Ok(Exit::Ok)
        }
    }
}

pub fn pause(ctx: &Ctx, engine: &Engine, args: &PauseArgs) -> Result<Exit> {
    let minutes = args.duration.as_deref().map(parse_minutes).transpose()?;
    let until = minutes.map(|m| slimmy_platform::now() + m as i64 * 60);
    match connect(engine) {
        Some(mut client) => {
            client.ask(&Request::Pause { minutes })?;
        }
        // Not running: leave the instruction where the daemon reads it when it starts.
        None => engine.set_setting("daemon.paused", &until.map_or("forever".to_string(), |t| t.to_string()))?,
    }
    ctx.emit(&serde_json::json!({ "paused": true, "until": until }))?;
    match until {
        Some(until) => ctx.say(ctx.f("daemon-paused-until", &[("time", (&ctx.i18n.date_time(until)).into())])),
        None => ctx.say(ctx.t("daemon-paused")),
    }
    ctx.say(ctx.t("pause-mounts-note"));
    Ok(Exit::Ok)
}

pub fn resume(ctx: &Ctx, engine: &Engine) -> Result<Exit> {
    match connect(engine) {
        Some(mut client) => {
            client.ask(&Request::Resume)?;
        }
        None => engine.set_setting("daemon.paused", "")?,
    }
    ctx.emit(&serde_json::json!({ "paused": false }))?;
    ctx.say(ctx.t("daemon-resumed"));
    Ok(Exit::Ok)
}
