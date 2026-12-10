//! The user's environment as adapters see it: home directory, variables, and the locations
//! tools were configured to use. Kept as a value (not read from the process on demand) so that
//! detection is deterministic and testable.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    Macos,
    Windows,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(target_os = "macos") {
            Os::Macos
        } else if cfg!(windows) {
            Os::Windows
        } else {
            Os::Linux
        }
    }
}

#[derive(Debug, Clone)]
pub struct Env {
    pub home: PathBuf,
    pub os: Os,
    vars: BTreeMap<String, String>,
}

impl Env {
    /// An empty environment: nothing but a home directory.
    pub fn new(home: impl Into<PathBuf>, os: Os) -> Env {
        Env { home: home.into(), os, vars: BTreeMap::new() }
    }

    /// The environment of the current process, completed with what the tools' own
    /// configuration files say (`~/.npmrc`, Go's `env` file, Maven's `settings.xml`, Cargo's
    /// `config.toml`). Returns `None` when the home directory is unknown.
    pub fn from_process() -> Option<Env> {
        let mut env = Env::new(slimmy_core::paths::home_dir()?, Os::current());
        for (key, value) in std::env::vars_os() {
            if let (Some(key), Some(value)) = (key.to_str(), value.to_str()) {
                env.vars.insert(key.to_string(), value.to_string());
            }
        }
        env.absorb_tool_configs();
        Some(env)
    }

    pub fn set(&mut self, key: &str, value: &str) -> &mut Env {
        self.vars.insert(key.to_string(), value.to_string());
        self
    }

    /// A variable's value; an empty value counts as unset, as it does for the tools themselves.
    pub fn var(&self, key: &str) -> Option<&str> {
        self.vars.get(key).map(String::as_str).filter(|v| !v.is_empty())
    }

    fn set_default(&mut self, key: &str, value: Option<String>) {
        if self.var(key).is_none()
            && let Some(value) = value.filter(|v| !v.is_empty())
        {
            self.vars.insert(key.to_string(), value);
        }
    }

    fn base(&self, name: &str) -> Option<PathBuf> {
        let xdg =
            |var: &str, fallback: &str| self.var(var).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| self.home.join(fallback));
        let local_app_data = || self.var("LOCALAPPDATA").map(PathBuf::from);
        match (name, self.os) {
            ("localappdata", Os::Windows) => local_app_data(),
            ("localappdata", _) => None,
            ("cache", Os::Linux) => Some(xdg("XDG_CACHE_HOME", ".cache")),
            ("cache", Os::Macos) => Some(self.home.join("Library/Caches")),
            ("data", Os::Linux) => Some(xdg("XDG_DATA_HOME", ".local/share")),
            ("data", Os::Macos) => Some(self.home.join("Library/Application Support")),
            ("config", Os::Linux) => Some(xdg("XDG_CONFIG_HOME", ".config")),
            ("config", Os::Macos) => Some(self.home.join("Library/Application Support")),
            ("cache" | "data", Os::Windows) => local_app_data(),
            ("config", Os::Windows) => self.var("APPDATA").map(PathBuf::from),
            _ => None,
        }
    }

    /// Expand a location template into an absolute path.
    ///
    /// * `~` at the start is the home directory;
    /// * `{cache}`, `{data}`, `{config}` are the platform's per-user directories and
    ///   `{localappdata}` exists on Windows only;
    /// * `${VAR}` is a variable and `${VAR:-fallback}` falls back to another template.
    ///
    /// Returns `None` when a variable without fallback is unset, when a placeholder does not
    /// exist on this platform, or when the result is not absolute: the location then simply
    /// does not apply here.
    pub fn expand(&self, template: &str) -> Option<PathBuf> {
        let text = self.expand_text(template)?;
        let path = match text.strip_prefix('~') {
            Some(rest) if rest.is_empty() || rest.starts_with(['/', '\\']) => self.home.join(rest.trim_start_matches(['/', '\\'])),
            _ => PathBuf::from(text),
        };
        path.is_absolute().then(|| slimmy_core::paths::normalize(&path))
    }

    fn expand_text(&self, template: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = template;
        while let Some(start) = rest.find(['$', '{']) {
            out.push_str(&rest[..start]);
            let tail = &rest[start..];
            if let Some(body) = tail.strip_prefix("${") {
                let end = matching_brace(body)?;
                let inner = &body[..end];
                let value = match inner.split_once(":-") {
                    Some((name, fallback)) => match self.var(name) {
                        Some(value) => value.to_string(),
                        None => self.expand_text(fallback)?,
                    },
                    None => self.var(inner)?.to_string(),
                };
                out.push_str(&value);
                rest = &body[end + 1..];
            } else if let Some(body) = tail.strip_prefix('{') {
                let end = body.find('}')?;
                out.push_str(self.base(&body[..end])?.to_str()?);
                rest = &body[end + 1..];
            } else {
                out.push('$');
                rest = &tail[1..];
            }
        }
        out.push_str(rest);
        Some(out)
    }

    /// Learn where tools were told to keep their data, from their own configuration files.
    /// Explicit environment variables always win, as they do for the tools.
    fn absorb_tool_configs(&mut self) {
        // npm reads its settings from variables in either case.
        for (upper, lower) in [("NPM_CONFIG_CACHE", "npm_config_cache"), ("NPM_CONFIG_STORE_DIR", "npm_config_store_dir")] {
            let value = self.var(upper).map(str::to_string);
            self.set_default(lower, value);
        }
        if let Some(npmrc) = read_small(&self.home.join(".npmrc")) {
            for (key, var) in [("cache", "npm_config_cache"), ("store-dir", "npm_config_store_dir")] {
                let value = key_value(&npmrc, key).and_then(|v| self.expand(&v)).and_then(|p| p.to_str().map(str::to_string));
                self.set_default(var, value);
            }
        }
        if let Some(go_env) = self.base("config").and_then(|c| read_small(&c.join("go/env"))) {
            for key in ["GOCACHE", "GOMODCACHE", "GOPATH"] {
                self.set_default(key, key_value(&go_env, key));
            }
        }
        if let Some(settings) = read_small(&self.home.join(".m2/settings.xml")) {
            let value = xml_element(&settings, "localRepository").map(|v| v.replace("${user.home}", &self.home.to_string_lossy()));
            self.set_default("SLIMMY_MAVEN_REPOSITORY", value);
        }
        let cargo_home = self.var("CARGO_HOME").map(PathBuf::from).unwrap_or_else(|| self.home.join(".cargo"));
        if let Some(dir) = cargo_target_dir(&cargo_home) {
            self.set_default("CARGO_TARGET_DIR", dir.to_str().map(str::to_string));
        }
    }
}

fn matching_brace(body: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in body.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => return Some(i),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// Read a configuration file, refusing anything implausibly large.
pub(crate) fn read_small(path: &Path) -> Option<String> {
    const LIMIT: u64 = 1 << 20;
    let md = std::fs::metadata(path).ok()?;
    if !md.is_file() || md.len() > LIMIT {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

/// `key=value` or `key = "value"` on a line of its own (`.npmrc`, Go's `env` file).
fn key_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches(['"', '\'']).to_string()).filter(|v| !v.is_empty())
    })
}

fn xml_element(text: &str, name: &str) -> Option<String> {
    // Comments may hold a commented-out example of the very element we look for.
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        clean.push_str(&rest[..start]);
        rest = rest[start..].find("-->").map(|end| &rest[start + end + 3..]).unwrap_or("");
    }
    clean.push_str(rest);
    let open = format!("<{name}>");
    let start = clean.find(&open)? + open.len();
    let end = clean[start..].find(&format!("</{name}>"))?;
    Some(clean[start..start + end].trim().to_string()).filter(|v| !v.is_empty())
}

/// `build.target-dir` of the Cargo configuration found in `dir` (a `.cargo` directory or
/// `CARGO_HOME`), resolved the way Cargo does: relative to the parent of that directory.
pub(crate) fn cargo_target_dir(dir: &Path) -> Option<PathBuf> {
    let text = read_small(&dir.join("config.toml")).or_else(|| read_small(&dir.join("config")))?;
    let table: toml::Table = text.parse().ok()?;
    let value = table.get("build")?.get("target-dir")?.as_str()?;
    let path = Path::new(value);
    let resolved = if path.is_absolute() { path.to_path_buf() } else { dir.parent()?.join(path) };
    Some(slimmy_core::paths::normalize(&resolved))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An absolute path on this platform from a Unix-style one: Windows needs a drive.
    fn abs(path: &str) -> PathBuf {
        PathBuf::from(text(path))
    }

    fn text(path: &str) -> String {
        if cfg!(windows) { format!("C:{path}") } else { path.to_string() }
    }

    fn env() -> Env {
        Env::new(abs("/home/dev"), Os::Linux)
    }

    #[test]
    fn templates_expand_home_variables_and_fallbacks() {
        let mut e = env();
        assert_eq!(e.expand("~/.npm/_cacache"), Some(abs("/home/dev/.npm/_cacache")));
        assert_eq!(e.expand("{cache}/pip"), Some(abs("/home/dev/.cache/pip")));
        assert_eq!(e.expand("${CARGO_HOME:-~/.cargo}/registry"), Some(abs("/home/dev/.cargo/registry")));
        assert_eq!(e.expand("${GOMODCACHE:-${GOPATH:-~/go}/pkg/mod}"), Some(abs("/home/dev/go/pkg/mod")));
        e.set("GOPATH", &text("/data/go")).set("CARGO_HOME", &text("/opt/cargo")).set("XDG_CACHE_HOME", &text("/var/cache/dev"));
        assert_eq!(e.expand("${GOMODCACHE:-${GOPATH:-~/go}/pkg/mod}"), Some(abs("/data/go/pkg/mod")));
        assert_eq!(e.expand("${CARGO_HOME:-~/.cargo}/registry"), Some(abs("/opt/cargo/registry")));
        assert_eq!(e.expand("{cache}/pip"), Some(abs("/var/cache/dev/pip")));
    }

    #[test]
    fn locations_that_do_not_apply_expand_to_nothing() {
        let mut e = env();
        assert_eq!(e.expand("${SCCACHE_DIR}"), None, "unset variable without fallback");
        assert_eq!(e.expand("{localappdata}/pip/Cache"), None, "Windows-only placeholder");
        assert_eq!(e.expand("relative/path"), None);
        assert_eq!(e.expand("${BROKEN"), None);
        e.set("SCCACHE_DIR", "");
        assert_eq!(e.expand("${SCCACHE_DIR}"), None, "empty means unset");
        e.set("SCCACHE_DIR", "relative");
        assert_eq!(e.expand("${SCCACHE_DIR}"), None, "a relative location is never trusted");
    }

    #[test]
    fn platform_directories_follow_the_platform() {
        let mac = Env::new(abs("/Users/dev"), Os::Macos);
        assert_eq!(mac.expand("{cache}/pip"), Some(abs("/Users/dev/Library/Caches/pip")));
        let mut win = Env::new(abs("/c/Users/dev"), Os::Windows);
        assert_eq!(win.expand("{localappdata}/pip/Cache"), None);
        win.set("LOCALAPPDATA", &text("/c/Users/dev/AppData/Local"));
        assert_eq!(win.expand("{localappdata}/pip/Cache"), Some(abs("/c/Users/dev/AppData/Local/pip/Cache")));
    }

    #[test]
    fn tool_configuration_files_are_understood() {
        assert_eq!(key_value("registry=https://r\ncache = /data/npm\n", "cache"), Some("/data/npm".into()));
        assert_eq!(key_value("GOMODCACHE=\"/data/mod\"\n", "GOMODCACHE"), Some("/data/mod".into()));
        assert_eq!(key_value("; cache=/x\n", "cache"), None);
        let xml = "<settings><!-- <localRepository>/nope</localRepository> -->\n<localRepository> /data/m2 </localRepository></settings>";
        assert_eq!(xml_element(xml, "localRepository"), Some("/data/m2".into()));
        assert_eq!(xml_element("<settings/>", "localRepository"), None);
    }

    #[test]
    fn cargo_target_dir_is_resolved_like_cargo_does() {
        let tmp = tempfile::tempdir().unwrap();
        let cargo = tmp.path().join("proj/.cargo");
        std::fs::create_dir_all(&cargo).unwrap();
        std::fs::write(cargo.join("config.toml"), "[build]\ntarget-dir = \"../shared-target\"\n").unwrap();
        assert_eq!(cargo_target_dir(&cargo), Some(tmp.path().join("shared-target")));
        std::fs::write(cargo.join("config.toml"), "[build]\njobs = 2\n").unwrap();
        assert_eq!(cargo_target_dir(&cargo), None);
    }
}
