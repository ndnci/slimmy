//! Tool settings that keep space from being used in the first place (`[[adapter.tuning]]`).
//!
//! A setting is written to the user's own configuration file of the tool, one key, the rest of
//! the file kept as it is. What the key held before is recorded, so that undoing puts exactly
//! that back; a key the user changed since is theirs, and is left alone.

use crate::Engine;
use crate::managed::{read_json, write_json};
use serde::{Deserialize, Serialize};
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use slimmy_ecosystems::{TuningDef, TuningFormat, TuningValue};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

/// One setting, as the interfaces show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tuning {
    /// `<adapter>.<id>`, e.g. `rust.dev-line-tables-only`.
    pub id: String,
    pub ecosystem: String,
    pub file: PathBuf,
    pub key: String,
    pub value: String,
    /// `available`, `applied` (by Slimmy, can be undone) or `already` (set by the user).
    pub state: String,
}

/// What a key held before Slimmy set it: its text, or nothing when it was absent.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Record {
    file: PathBuf,
    previous: Option<String>,
}

const RECORDS: &str = "tunings.json";

fn text_of(value: &TuningValue, format: TuningFormat) -> String {
    match (value, format) {
        (TuningValue::Bool(b), _) => b.to_string(),
        (TuningValue::Integer(n), _) => n.to_string(),
        (TuningValue::Text(t), TuningFormat::Toml) => format!("\"{t}\""),
        (TuningValue::Text(t), TuningFormat::Yaml) => t.clone(),
    }
}

/// The current text of `key` in `text`, if it is set.
fn read_key(text: &str, format: TuningFormat, key: &str) -> Result<Option<String>> {
    match format {
        TuningFormat::Toml => {
            let doc: toml_edit::DocumentMut = text.parse().map_err(|e| Error::Invalid(format!("{e}")))?;
            let mut item = doc.as_item();
            for part in key.split('.') {
                match item.get(part) {
                    Some(next) => item = next,
                    None => return Ok(None),
                }
            }
            Ok(item.as_value().map(|v| v.clone().decorated("", "").to_string()))
        }
        TuningFormat::Yaml => Ok(yaml_line(text, key).map(|(_, value)| value)),
    }
}

/// The index and value of a top-level `key:` line.
fn yaml_line(text: &str, key: &str) -> Option<(usize, String)> {
    text.lines().enumerate().find_map(|(i, line)| {
        let rest = line.strip_prefix(key)?.trim_start().strip_prefix(':')?;
        // A comment after the value is not part of it.
        let value = rest.split(" #").next().unwrap_or(rest);
        Some((i, value.trim().to_string()))
    })
}

/// `text` with `key` set to `value` (a value's text), or removed when `value` is `None`.
fn write_key(text: &str, format: TuningFormat, key: &str, value: Option<&str>) -> Result<String> {
    match format {
        TuningFormat::Toml => {
            let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e| Error::Invalid(format!("{e}")))?;
            let parts: Vec<&str> = key.split('.').collect();
            let (last, tables) = parts.split_last().ok_or_else(|| Error::Invalid("empty key".into()))?;
            match value {
                Some(value) => {
                    let parsed: toml_edit::Value = value.parse().map_err(|e| Error::Invalid(format!("{e}")))?;
                    let mut table = doc.as_table_mut();
                    for part in tables {
                        let entry = table.entry(part).or_insert_with(|| {
                            let mut new = toml_edit::Table::new();
                            new.set_implicit(true);
                            toml_edit::Item::Table(new)
                        });
                        table = entry.as_table_mut().ok_or_else(|| Error::Invalid(format!("`{part}` is not a table in this file")))?;
                    }
                    table.insert(last, toml_edit::value(parsed));
                }
                None => {
                    fn remove(table: &mut toml_edit::Table, path: &[&str], last: &str) {
                        match path.split_first() {
                            None => {
                                table.remove(last);
                            }
                            Some((first, rest)) => {
                                if let Some(inner) = table.get_mut(first).and_then(|i| i.as_table_mut()) {
                                    remove(inner, rest, last);
                                    // A table left empty was made for the key: it goes too.
                                    if inner.is_empty() {
                                        table.remove(first);
                                    }
                                }
                            }
                        }
                    }
                    remove(doc.as_table_mut(), tables, last);
                }
            }
            Ok(doc.to_string())
        }
        TuningFormat::Yaml => {
            let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
            match (yaml_line(text, key), value) {
                (Some((i, _)), Some(value)) => lines[i] = format!("{key}: {value}"),
                (Some((i, _)), None) => {
                    lines.remove(i);
                }
                (None, Some(value)) => lines.push(format!("{key}: {value}")),
                (None, None) => {}
            }
            let mut out = lines.join("\n");
            if !out.is_empty() {
                out.push('\n');
            }
            Ok(out)
        }
    }
}

/// Replace `path` with `text` whole: a temporary file, synced, renamed over it.
fn replace_file(path: &Path, text: &str) -> Result<()> {
    let dir = path.parent().ok_or_else(|| Error::Invalid(format!("{} has no parent", path.display())))?;
    std::fs::create_dir_all(dir).at(dir)?;
    let tmp = dir.join(format!(".{}.slimmy-tmp", path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()));
    let mut file = std::fs::File::create(&tmp).at(&tmp)?;
    file.write_all(text.as_bytes()).at(&tmp)?;
    file.sync_all().at(&tmp)?;
    if let Ok(md) = std::fs::metadata(path) {
        std::fs::set_permissions(&tmp, md.permissions()).at(&tmp)?;
    }
    std::fs::rename(&tmp, path).at(path)?;
    slimmy_platform::safefs::fsync_dir(dir)
}

impl Engine {
    fn tuning_records(&self) -> BTreeMap<String, Record> {
        read_json(&self.layout.data_dir.join(RECORDS)).unwrap_or_default()
    }

    fn find_tuning(&self, id: &str) -> Result<(TuningDef, PathBuf)> {
        let (_, _, def) =
            self.registry.tunings().into_iter().find(|(known, _, _)| known == id).ok_or_else(|| Error::NotFound(format!("tuning {id}")))?;
        let file = self.env.expand(&def.file).ok_or_else(|| Error::Unsupported(format!("{id}: no location for {}", def.file)))?;
        Ok((def.clone(), file))
    }

    /// Every setting the rules offer, with its state now.
    pub fn tunings(&self) -> Vec<Tuning> {
        let records = self.tuning_records();
        self.registry
            .tunings()
            .into_iter()
            .filter_map(|(id, ecosystem, def)| {
                let file = self.env.expand(&def.file)?;
                let wanted = text_of(&def.value, def.format);
                let text = std::fs::read_to_string(&file).unwrap_or_default();
                let current = read_key(&text, def.format, &def.key).ok()?;
                let state = match (current.as_deref() == Some(wanted.as_str()), records.contains_key(&id)) {
                    (true, true) => "applied",
                    (true, false) => "already",
                    (false, _) => "available",
                };
                Some(Tuning { id, ecosystem: ecosystem.id().to_string(), file, key: def.key.clone(), value: wanted, state: state.into() })
            })
            .collect()
    }

    /// Set the key `id` describes in its file, remembering what it held.
    pub fn apply_tuning(&self, id: &str) -> Result<Tuning> {
        let (def, file) = self.find_tuning(id)?;
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(Error::io(file.display().to_string(), e)),
        };
        let wanted = text_of(&def.value, def.format);
        let previous = read_key(&text, def.format, &def.key).map_err(|e| Error::Invalid(format!("{}: {e}", file.display())))?;
        if previous.as_deref() != Some(wanted.as_str()) {
            let mut records = self.tuning_records();
            // Recorded before the file changes: an interruption never loses what was there.
            records.insert(id.to_string(), Record { file: file.clone(), previous });
            write_json(&self.layout.data_dir.join(RECORDS), &records)?;
            replace_file(&file, &write_key(&text, def.format, &def.key, Some(&wanted))?)?;
        }
        self.tunings().into_iter().find(|t| t.id == id).ok_or_else(|| Error::NotFound(format!("tuning {id}")))
    }

    /// Put back what the key held before Slimmy set it, if it still holds Slimmy's value.
    pub fn undo_tuning(&self, id: &str) -> Result<Tuning> {
        let (def, file) = self.find_tuning(id)?;
        let mut records = self.tuning_records();
        let record = records.get(id).cloned().ok_or_else(|| Error::Refused(format!("{id} was not set by Slimmy")))?;
        let text = std::fs::read_to_string(&record.file).unwrap_or_default();
        let current = read_key(&text, def.format, &def.key).map_err(|e| Error::Invalid(format!("{}: {e}", record.file.display())))?;
        if current.as_deref() == Some(text_of(&def.value, def.format).as_str()) {
            replace_file(&record.file, &write_key(&text, def.format, &def.key, record.previous.as_deref())?)?;
        }
        // Changed by the user since: theirs now; only the record goes.
        records.remove(id);
        write_json(&self.layout.data_dir.join(RECORDS), &records)?;
        let _ = file;
        self.tunings().into_iter().find(|t| t.id == id).ok_or_else(|| Error::NotFound(format!("tuning {id}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_keys_are_set_and_put_back_with_the_rest_of_the_file_untouched() {
        let original = "# my settings\n[build]\njobs = 4 # keep\n";
        let set = write_key(original, TuningFormat::Toml, "profile.dev.debug", Some("\"line-tables-only\"")).unwrap();
        assert!(set.starts_with(original), "{set}");
        assert!(set.contains("[profile.dev]\ndebug = \"line-tables-only\""), "{set}");
        assert_eq!(read_key(&set, TuningFormat::Toml, "profile.dev.debug").unwrap().as_deref(), Some("\"line-tables-only\""));
        assert_eq!(write_key(&set, TuningFormat::Toml, "profile.dev.debug", None).unwrap(), original);

        let before = "[profile.dev]\ndebug = 2\nopt-level = 1\n";
        let set = write_key(before, TuningFormat::Toml, "profile.dev.debug", Some("\"line-tables-only\"")).unwrap();
        let previous = read_key(before, TuningFormat::Toml, "profile.dev.debug").unwrap();
        assert_eq!(previous.as_deref(), Some("2"));
        assert_eq!(write_key(&set, TuningFormat::Toml, "profile.dev.debug", previous.as_deref()).unwrap(), before);
    }

    #[test]
    fn yaml_keys_are_top_level_lines() {
        let original = "nodeLinker: node-modules\n";
        let set = write_key(original, TuningFormat::Yaml, "enableGlobalCache", Some("true")).unwrap();
        assert_eq!(set, "nodeLinker: node-modules\nenableGlobalCache: true\n");
        assert_eq!(write_key(&set, TuningFormat::Yaml, "enableGlobalCache", None).unwrap(), original);
        let off = "enableGlobalCache: false\nnodeLinker: pnp\n";
        assert_eq!(read_key(off, TuningFormat::Yaml, "enableGlobalCache").unwrap().as_deref(), Some("false"));
        assert_eq!(write_key(off, TuningFormat::Yaml, "enableGlobalCache", Some("true")).unwrap(), "enableGlobalCache: true\nnodeLinker: pnp\n");
        assert_eq!(write_key("", TuningFormat::Yaml, "enableGlobalCache", Some("true")).unwrap(), "enableGlobalCache: true\n");
        assert_eq!(read_key("enableGlobalCache: true # shared\n", TuningFormat::Yaml, "enableGlobalCache").unwrap().as_deref(), Some("true"));
    }
}
