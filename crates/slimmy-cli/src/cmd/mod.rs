pub mod daemon;
pub mod disk;
pub mod docker;
pub mod misc;
pub mod optimize;
pub mod projects;
pub mod scan;
pub mod tune;
pub mod update;

use crate::out::Ctx;
use slimmy_core::model::ScanMode;
use slimmy_core::{Error, Result};
use slimmy_engine::Engine;
use slimmy_ipc::{Client, Request, Response};
use std::path::{Path, PathBuf};

/// An existing directory, as an absolute path without symbolic links.
pub fn directory(path: &Path) -> Result<PathBuf> {
    let absolute = slimmy_core::paths::canonical(path).map_err(|e| Error::io(path.display().to_string(), e))?;
    if !absolute.is_dir() {
        return Err(Error::Invalid(format!("{} is not a directory", absolute.display())));
    }
    Ok(absolute)
}

pub fn mode_and_roots(full: bool, paths: &[PathBuf]) -> Result<(ScanMode, Vec<PathBuf>)> {
    if full {
        Ok((ScanMode::Full, Vec::new()))
    } else if paths.is_empty() {
        Ok((ScanMode::Quick, Vec::new()))
    } else {
        Ok((ScanMode::Custom, paths.iter().map(|p| directory(p)).collect::<Result<_>>()?))
    }
}

pub fn socket(engine: &Engine) -> PathBuf {
    engine.layout.runtime_dir.join("daemon.sock")
}

/// A connection to the daemon, if one is running.
pub fn daemon(engine: &Engine) -> Option<Client> {
    Client::connect(&socket(engine), "cli").ok()
}

/// Tell a running daemon that the configuration changed. Nothing to do when it is not running.
pub fn reload_daemon(ctx: &Ctx, engine: &Engine) {
    if let Some(mut client) = daemon(engine)
        && !matches!(client.ask(&Request::Reload), Ok(Response::Done))
    {
        ctx.warn(ctx.t("config-reload-failed"));
    }
}

/// A path for people: the home directory is shown as `~`.
pub fn show(engine: &Engine, path: &Path) -> String {
    match path.strip_prefix(&engine.env.home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}
