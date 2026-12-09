//! What Slimmy knows about one Docker daemon, in a form that serializes for `--json` and
//! the desktop app. Sizes are Docker's own figures.

use crate::contexts::Context;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Labels = BTreeMap<String, String>;

/// Why a resource is never proposed for removal. `reason` is a stable identifier:
/// `in-use`, `builtin`, `label`, `pinned`, `compose-project`, `coolify`, `recent`, `rollback`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Protection {
    pub reason: String,
    pub detail: String,
}

impl Protection {
    pub fn new(reason: &str, detail: impl Into<String>) -> Protection {
        Protection { reason: reason.to_string(), detail: detail.into() }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineInfo {
    pub name: String,
    pub version: String,
    pub api_version: String,
    pub operating_system: String,
    pub storage_driver: String,
    /// The filesystem under the storage driver, when Docker reports it.
    pub backing_filesystem: Option<String>,
    /// Images are kept by containerd snapshotters rather than the classic graph driver.
    pub containerd_image_store: bool,
    /// Where the daemon keeps its data. Reported for information; Slimmy never opens it.
    pub root_dir: String,
    pub rootless: bool,
    pub desktop: bool,
    pub logging_driver: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageInfo {
    pub id: String,
    pub tags: Vec<String>,
    pub digests: Vec<String>,
    /// Seconds since the Unix epoch.
    pub created: i64,
    pub size: u64,
    /// Bytes shared with other images; `None` when Docker did not compute it.
    pub shared_size: Option<u64>,
    pub labels: Labels,
    /// Names of the containers (running or not) created from this image.
    pub used_by: Vec<String>,
    pub protection: Option<Protection>,
}

impl ImageInfo {
    /// Bytes only this image holds: what removing it could give back at most.
    pub fn exclusive_size(&self) -> u64 {
        self.size.saturating_sub(self.shared_size.unwrap_or(0))
    }

    /// `repository` of the first tag, `<none>` for a dangling image.
    pub fn repository(&self) -> &str {
        self.tags.first().map_or("<none>", |tag| {
            tag.rsplit_once(':').filter(|(_, version)| !version.contains('/')).map_or(tag.as_str(), |(repository, _)| repository)
        })
    }

    pub fn display_name(&self) -> String {
        self.tags.first().cloned().unwrap_or_else(|| short_id(&self.id))
    }
}

pub fn short_id(id: &str) -> String {
    id.trim_start_matches("sha256:").chars().take(12).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub image_id: String,
    /// `running`, `exited`, `created`, `paused`, `restarting`, `dead`.
    pub state: String,
    pub created: i64,
    /// Bytes written in the container's own layer.
    pub size_rw: Option<u64>,
    pub labels: Labels,
    pub compose_project: Option<String>,
    pub volumes: Vec<String>,
    pub networks: Vec<String>,
    pub protection: Option<Protection>,
}

impl ContainerInfo {
    pub fn is_stopped(&self) -> bool {
        matches!(self.state.as_str(), "exited" | "dead" | "created")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VolumeInfo {
    pub name: String,
    pub driver: String,
    pub created_at: String,
    pub size: Option<u64>,
    /// Created without a name (for a `VOLUME` instruction or an unnamed mount).
    pub anonymous: bool,
    pub labels: Labels,
    pub compose_project: Option<String>,
    pub used_by: Vec<String>,
    pub protection: Option<Protection>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub labels: Labels,
    pub used_by: Vec<String>,
    pub protection: Option<Protection>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheRecord {
    pub id: String,
    /// `regular`, `source.local`, `exec.cachemount`, `source.git.checkout`...
    pub kind: String,
    pub description: String,
    pub in_use: bool,
    pub shared: bool,
    pub size: u64,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub usage_count: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Builder {
    pub name: String,
    pub driver: String,
    pub current: bool,
    pub nodes: Vec<String>,
    /// The builder has garbage-collection rules of its own.
    pub has_gc_policy: bool,
    pub last_activity: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coolify {
    pub detected: bool,
    /// What gave it away (container names, labels), for the user to check.
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals {
    /// All image layers, shared ones counted once.
    pub images_bytes: u64,
    /// Sum over unused images of the bytes only they hold.
    pub unused_images_exclusive_bytes: u64,
    pub containers_rw_bytes: u64,
    pub stopped_containers_rw_bytes: u64,
    pub volumes_bytes: u64,
    pub unused_volumes_bytes: u64,
    pub build_cache_bytes: u64,
    pub build_cache_in_use_bytes: u64,
}

/// A recommendation. `id` is stable; interfaces translate it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Advice {
    pub id: String,
    pub subject: Option<String>,
    pub bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockerReport {
    pub context: Context,
    pub scanned_at: i64,
    pub engine: EngineInfo,
    pub images: Vec<ImageInfo>,
    pub containers: Vec<ContainerInfo>,
    pub volumes: Vec<VolumeInfo>,
    pub networks: Vec<NetworkInfo>,
    pub build_cache: Vec<CacheRecord>,
    pub builders: Vec<Builder>,
    pub compose_available: bool,
    pub buildx_available: bool,
    pub coolify: Coolify,
    pub totals: Totals,
    pub advice: Vec<Advice>,
}
