//! Evidence checks: does this file exist, does it say that. Everything here looks at entries
//! without following symbolic links and with bounded work per check.

use crate::env::read_small;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Directories larger than this are not enumerated to satisfy a wildcard.
const MAX_ENUMERATED: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Dir,
    Symlink,
    Other,
}

/// The entries of one directory, read once and shared by every rule that looks at it.
#[derive(Debug, Clone, Default)]
pub struct Listing {
    entries: BTreeMap<String, EntryKind>,
}

impl Listing {
    pub fn read(dir: &Path) -> std::io::Result<Listing> {
        let mut listing = Listing::default();
        for entry in std::fs::read_dir(dir)? {
            let Ok(entry) = entry else { continue };
            let Ok(file_type) = entry.file_type() else { continue };
            if let Some(name) = entry.file_name().to_str() {
                listing.insert(name, kind_of(file_type));
            }
        }
        Ok(listing)
    }

    pub fn insert(&mut self, name: &str, kind: EntryKind) {
        self.entries.insert(name.to_string(), kind);
    }

    pub fn get(&self, name: &str) -> Option<EntryKind> {
        self.entries.get(name).copied()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, EntryKind)> {
        self.entries.iter().map(|(name, kind)| (name.as_str(), *kind))
    }

    /// Names matching a single-component pattern.
    pub fn matching<'a>(&'a self, pattern: &'a str) -> impl Iterator<Item = (&'a str, EntryKind)> + 'a {
        let literal = !pattern.contains('*');
        self.iter().filter(move |(name, _)| if literal { *name == pattern } else { glob(pattern, name) })
    }
}

fn kind_of(file_type: std::fs::FileType) -> EntryKind {
    if file_type.is_symlink() {
        EntryKind::Symlink
    } else if file_type.is_dir() {
        EntryKind::Dir
    } else if file_type.is_file() {
        EntryKind::File
    } else {
        EntryKind::Other
    }
}

/// Match a name against a pattern where `*` stands for any run of characters.
pub fn glob(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = name.strip_prefix(first) else { return false };
    let Some(last) = parts.next_back() else { return rest.is_empty() };
    for part in parts {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    rest.len() >= last.len() && rest.ends_with(last)
}

/// First entry under `dir` matching a relative pattern such as `Debug/*/*.dll`. Symbolic links
/// are matched as entries but never traversed.
pub fn find(dir: &Path, pattern: &str) -> Option<PathBuf> {
    let components: Vec<&str> = pattern.split('/').filter(|c| !c.is_empty()).collect();
    if components.is_empty() || components.iter().any(|c| *c == "." || *c == "..") {
        return None;
    }
    find_components(dir, &components)
}

fn find_components(dir: &Path, components: &[&str]) -> Option<PathBuf> {
    let (first, rest) = components.split_first()?;
    let descend = |path: PathBuf, is_dir: bool| {
        if rest.is_empty() {
            Some(path)
        } else if is_dir {
            find_components(&path, rest)
        } else {
            None
        }
    };
    if !first.contains('*') {
        let path = dir.join(first);
        let md = std::fs::symlink_metadata(&path).ok()?;
        return descend(path, md.is_dir());
    }
    let mut seen = 0usize;
    for entry in std::fs::read_dir(dir).ok()? {
        seen += 1;
        if seen > MAX_ENUMERATED {
            break;
        }
        let Ok(entry) = entry else { continue };
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !glob(first, name) {
            continue;
        }
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if let Some(found) = descend(entry.path(), is_dir) {
            return Some(found);
        }
    }
    None
}

/// A condition on a project directory: `file` (which may be a relative pattern) exists and,
/// for `file:text`, contains the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    pub file: String,
    pub text: Option<String>,
}

impl Condition {
    pub fn parse(spec: &str) -> Result<Condition, String> {
        let (file, text) = match spec.split_once(':') {
            Some((file, text)) => (file, Some(text)),
            None => (spec, None),
        };
        if file.is_empty() || file.starts_with(['/', '~']) || file.split('/').any(|c| c.is_empty() || c == "." || c == "..") {
            return Err(format!("`{spec}` must name a file relative to the project"));
        }
        if text == Some("") {
            return Err(format!("`{spec}` has an empty text to look for"));
        }
        Ok(Condition { file: file.to_string(), text: text.map(str::to_string) })
    }

    /// The file that satisfies the condition, if any.
    pub fn holds(&self, dir: &Path, listing: &Listing) -> Option<PathBuf> {
        let candidates: Vec<PathBuf> = if self.file.contains('/') {
            find(dir, &self.file).into_iter().collect()
        } else {
            listing.matching(&self.file).filter(|(_, kind)| *kind != EntryKind::Other).map(|(name, _)| dir.join(name)).collect()
        };
        match &self.text {
            None => candidates.into_iter().next(),
            Some(text) => candidates.into_iter().find(|path| read_small(path).is_some_and(|content| content.contains(text.as_str()))),
        }
    }
}

/// First condition of the list that holds. An empty list holds for nothing.
pub fn any_holds(conditions: &[Condition], dir: &Path, listing: &Listing) -> Option<PathBuf> {
    conditions.iter().find_map(|c| c.holds(dir, listing))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        assert!(glob("*.csproj", "App.csproj"));
        assert!(!glob("*.csproj", "App.csproj.user"));
        assert!(glob("requirements*.txt", "requirements-dev.txt"));
        assert!(glob("requirements*.txt", "requirements.txt"));
        assert!(glob("*", "anything"));
        assert!(glob("v*", "v3"));
        assert!(!glob("v*", "cache"));
        assert!(glob("*-*-*", "x86_64-unknown-linux-gnu"));
        assert!(!glob("*-*-*", "debug"));
        assert!(glob("a*b*c", "a1b2c"));
        assert!(!glob("a*b*c", "a1c2b"));
        assert!(glob("exact", "exact"));
        assert!(!glob("exact", "exactly"));
        assert!(!glob("ab*ba", "aba"), "prefix and suffix may not overlap");
    }

    #[test]
    fn find_walks_patterns_without_following_links() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("Debug/net8.0")).unwrap();
        std::fs::write(root.join("Debug/net8.0/App.dll"), b"x").unwrap();
        assert!(find(root, "Debug/*/*.dll").is_some());
        assert!(find(root, "Debug/net*").is_some());
        assert!(find(root, "Release/*/*.dll").is_none());
        assert!(find(root, "../escape").is_none());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("Debug"), root.join("Link")).unwrap();
            assert!(find(root, "Link").is_some(), "a link is an entry");
            assert!(find(root, "Link/net8.0").is_none(), "but it is not traversed");
        }
    }

    #[test]
    fn conditions_check_existence_and_content() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::write(root.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
        std::fs::create_dir_all(root.join("src/main")).unwrap();
        std::fs::write(root.join("src/main/AndroidManifest.xml"), "<manifest/>").unwrap();
        let listing = Listing::read(root).unwrap();
        let holds = |spec: &str| Condition::parse(spec).unwrap().holds(root, &listing).is_some();
        assert!(holds("Cargo.toml"));
        assert!(holds("Cargo.toml:[workspace]"));
        assert!(!holds("Cargo.toml:[package]"));
        assert!(holds("*.toml"));
        assert!(holds("src/main/AndroidManifest.xml"));
        assert!(!holds("package.json"));
        assert!(Condition::parse("/etc/passwd").is_err());
        assert!(Condition::parse("../x").is_err());
        assert!(Condition::parse("file:").is_err());
        assert_eq!(Condition::parse("pubspec.yaml:workspace:").unwrap().text.as_deref(), Some("workspace:"));
    }
}
