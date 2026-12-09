//! Which Docker daemons this user can talk to: the default socket, a rootless one, Docker
//! Desktop, and the contexts the `docker` CLI knows about. Remote daemons are listed, and
//! left alone unless the configuration names them.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    pub name: String,
    /// The endpoint as Docker writes it (`unix:///var/run/docker.sock`, `ssh://host`...).
    pub host: String,
    /// The socket, when the endpoint is a local Unix socket.
    pub socket: Option<PathBuf>,
    /// The daemon runs on another machine: its resources are not this machine's disk.
    pub remote: bool,
    /// The context the `docker` CLI uses by default.
    pub current: bool,
    /// `engine`, `rootless` or `desktop`, as far as the endpoint tells.
    pub flavor: String,
}

fn context(name: &str, host: &str, current: bool) -> Context {
    let socket = host.strip_prefix("unix://").map(PathBuf::from);
    let flavor = match &socket {
        Some(path) if path.to_string_lossy().contains("/.docker/desktop/") || path.to_string_lossy().contains("/.docker/run/") => "desktop",
        Some(path) if path.starts_with("/run/user") || path.to_string_lossy().contains("/.docker/") => "rootless",
        _ => "engine",
    };
    Context {
        name: name.to_string(),
        host: host.to_string(),
        remote: socket.is_none() && !host.starts_with("npipe://"),
        socket,
        current,
        flavor: flavor.to_string(),
    }
}

/// Contexts found from the environment and the CLI's own files under `home/.docker`.
pub fn contexts_in(home: &Path, docker_host: Option<&str>, docker_context: Option<&str>, runtime_dir: Option<&Path>) -> Vec<Context> {
    let config: serde_json::Value =
        std::fs::read_to_string(home.join(".docker/config.json")).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    // Precedence as in the CLI: DOCKER_HOST, then DOCKER_CONTEXT, then the configured one.
    let current = if docker_host.is_some() {
        "default"
    } else {
        docker_context.or_else(|| config.get("currentContext").and_then(|v| v.as_str())).unwrap_or("default")
    }
    .to_string();
    let mut found = vec![context("default", docker_host.unwrap_or("unix:///var/run/docker.sock"), current == "default")];
    if let Ok(entries) = std::fs::read_dir(home.join(".docker/contexts/meta")) {
        let mut metas: Vec<PathBuf> = entries.flatten().map(|entry| entry.path().join("meta.json")).collect();
        metas.sort();
        for meta in metas {
            let Some(meta) = std::fs::read_to_string(&meta).ok().and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok()) else {
                continue;
            };
            if let (Some(name), Some(host)) =
                (meta.get("Name").and_then(|v| v.as_str()), meta.pointer("/Endpoints/docker/Host").and_then(|v| v.as_str()))
                && !found.iter().any(|c| c.name == name)
            {
                found.push(context(name, host, current == name));
            }
        }
    }
    // Sockets that exist without a context of their own.
    let mut extra = vec![("desktop", home.join(".docker/desktop/docker.sock"))];
    if let Some(runtime) = runtime_dir {
        extra.push(("rootless", runtime.join("docker.sock")));
    }
    for (name, socket) in extra {
        if socket.exists() && !found.iter().any(|c| c.socket.as_deref() == Some(socket.as_path())) {
            found.push(context(name, &format!("unix://{}", socket.display()), false));
        }
    }
    found
}

/// The contexts of the current user.
pub fn contexts() -> Vec<Context> {
    let home = slimmy_core::paths::home_dir().unwrap_or_default();
    let var = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    contexts_in(&home, var("DOCKER_HOST").as_deref(), var("DOCKER_CONTEXT").as_deref(), var("XDG_RUNTIME_DIR").map(PathBuf::from).as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contexts_come_from_the_cli_files_and_remote_ones_are_marked() {
        let home = tempfile::tempdir().expect("tempdir");
        let meta = home.path().join(".docker/contexts/meta");
        for (hash, name, host) in [
            ("aa", "prod", "ssh://deploy@example.org"),
            ("bb", "desktop-linux", "unix:///home/u/.docker/desktop/docker.sock"),
            ("cc", "tcp", "tcp://10.0.0.5:2376"),
        ] {
            std::fs::create_dir_all(meta.join(hash)).expect("mkdir");
            std::fs::write(
                meta.join(hash).join("meta.json"),
                format!("{{\"Name\":\"{name}\",\"Endpoints\":{{\"docker\":{{\"Host\":\"{host}\"}}}}}}"),
            )
            .expect("write");
        }
        std::fs::write(home.path().join(".docker/config.json"), "{\"currentContext\":\"prod\"}").expect("write");
        let runtime = home.path().join("run");
        std::fs::create_dir_all(&runtime).expect("mkdir");
        std::fs::write(runtime.join("docker.sock"), "").expect("write");

        let found = contexts_in(home.path(), None, None, Some(&runtime));
        let by_name = |name: &str| found.iter().find(|c| c.name == name).unwrap_or_else(|| panic!("no {name} in {found:?}"));
        assert_eq!(found.len(), 5);
        assert!(
            !by_name("default").remote
                && !by_name("default").current
                && by_name("default").socket.as_deref() == Some(Path::new("/var/run/docker.sock"))
        );
        assert!(by_name("prod").remote && by_name("prod").current && by_name("prod").socket.is_none());
        assert!(by_name("tcp").remote);
        assert_eq!(by_name("desktop-linux").flavor, "desktop");
        assert!(!by_name("rootless").remote);
        // The environment wins over the file, as it does for the docker CLI.
        let found = contexts_in(home.path(), Some("unix:///run/user/1000/docker.sock"), Some("prod"), None);
        assert!(found[0].current && found[0].flavor == "rootless" && !found.iter().any(|c| c.name == "prod" && c.current));
        assert_eq!(
            contexts_in(home.path(), None, Some("tcp"), None).iter().filter(|c| c.current).map(|c| c.name.as_str()).collect::<Vec<_>>(),
            ["tcp"]
        );
    }
}
