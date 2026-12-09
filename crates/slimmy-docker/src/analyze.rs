//! Reading a daemon's state through the Engine API (and `docker buildx` for builders),
//! without changing anything.

use crate::client::Api;
use crate::contexts::Context;
use crate::model::*;
use crate::policy;
use serde_json::Value;
use slimmy_core::config::Docker as DockerConfig;
use slimmy_core::{Error, Result};
use std::process::{Command, Stdio};

const COMPOSE_PROJECT: &str = "com.docker.compose.project";

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn size(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_i64).filter(|n| *n >= 0).map(|n| n as u64)
}

fn labels(value: &Value) -> Labels {
    value
        .get("Labels")
        .and_then(Value::as_object)
        .map(|map| map.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string())).collect())
        .unwrap_or_default()
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|v| v.as_str()).filter(|s| !s.contains("<none>")).map(str::to_string).collect())
        .unwrap_or_default()
}

fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value.get(key).and_then(Value::as_array).into_iter().flatten()
}

pub(crate) fn engine_info(version: &Value, info: &Value, context: &Context) -> EngineInfo {
    let driver_status: Vec<(String, String)> =
        list(info, "DriverStatus").filter_map(|pair| Some((pair.get(0)?.as_str()?.to_string(), pair.get(1)?.as_str()?.to_string()))).collect();
    let operating_system = text(info, "OperatingSystem");
    EngineInfo {
        name: text(info, "Name"),
        version: text(version, "Version"),
        api_version: text(version, "ApiVersion"),
        storage_driver: text(info, "Driver"),
        backing_filesystem: driver_status.iter().find(|(key, _)| key == "Backing Filesystem").map(|(_, value)| value.clone()),
        containerd_image_store: driver_status.iter().any(|(key, value)| key == "driver-type" && value.contains("containerd")),
        root_dir: text(info, "DockerRootDir"),
        rootless: list(info, "SecurityOptions").any(|option| option.as_str().is_some_and(|o| o.contains("rootless"))) || context.flavor == "rootless",
        desktop: operating_system.contains("Docker Desktop") || context.flavor == "desktop",
        logging_driver: text(info, "LoggingDriver"),
        operating_system,
    }
}

pub(crate) fn containers(listing: &Value, usage: &Value) -> Vec<ContainerInfo> {
    let sizes: std::collections::HashMap<String, Option<u64>> = list(usage, "Containers").map(|c| (text(c, "Id"), size(c, "SizeRw"))).collect();
    listing
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            let labels = labels(c);
            let id = text(c, "Id");
            ContainerInfo {
                name: c.get("Names").and_then(|names| names.get(0)).and_then(Value::as_str).unwrap_or_default().trim_start_matches('/').to_string(),
                image: text(c, "Image"),
                image_id: text(c, "ImageID"),
                state: text(c, "State"),
                created: c.get("Created").and_then(Value::as_i64).unwrap_or(0),
                size_rw: sizes.get(&id).copied().flatten(),
                compose_project: labels.get(COMPOSE_PROJECT).cloned(),
                volumes: list(c, "Mounts")
                    .filter(|m| m.get("Type").and_then(Value::as_str) == Some("volume"))
                    .map(|m| text(m, "Name"))
                    .filter(|n| !n.is_empty())
                    .collect(),
                networks: c
                    .pointer("/NetworkSettings/Networks")
                    .and_then(Value::as_object)
                    .map(|nets| nets.keys().cloned().collect())
                    .unwrap_or_default(),
                labels,
                id,
                protection: None,
            }
        })
        .collect()
}

pub(crate) fn images(usage: &Value, containers: &[ContainerInfo]) -> Vec<ImageInfo> {
    list(usage, "Images")
        .map(|i| {
            let id = text(i, "Id");
            ImageInfo {
                used_by: containers.iter().filter(|c| c.image_id == id).map(|c| c.name.clone()).collect(),
                tags: strings(i, "RepoTags"),
                digests: strings(i, "RepoDigests"),
                created: i.get("Created").and_then(Value::as_i64).unwrap_or(0),
                size: size(i, "Size").unwrap_or(0),
                shared_size: size(i, "SharedSize"),
                labels: labels(i),
                id,
                protection: None,
            }
        })
        .collect()
}

pub(crate) fn volumes(usage: &Value, containers: &[ContainerInfo]) -> Vec<VolumeInfo> {
    list(usage, "Volumes")
        .map(|v| {
            let name = text(v, "Name");
            let labels = labels(v);
            VolumeInfo {
                used_by: containers.iter().filter(|c| c.volumes.contains(&name)).map(|c| c.name.clone()).collect(),
                driver: text(v, "Driver"),
                created_at: text(v, "CreatedAt"),
                size: v.get("UsageData").and_then(|u| size(u, "Size")),
                anonymous: labels.contains_key("com.docker.volume.anonymous") || (name.len() == 64 && name.bytes().all(|b| b.is_ascii_hexdigit())),
                compose_project: labels.get(COMPOSE_PROJECT).cloned(),
                labels,
                name,
                protection: None,
            }
        })
        .collect()
}

pub(crate) fn networks(listing: &Value, containers: &[ContainerInfo]) -> Vec<NetworkInfo> {
    listing
        .as_array()
        .into_iter()
        .flatten()
        .map(|n| {
            let name = text(n, "Name");
            NetworkInfo {
                used_by: containers.iter().filter(|c| c.networks.contains(&name)).map(|c| c.name.clone()).collect(),
                id: text(n, "Id"),
                driver: text(n, "Driver"),
                labels: labels(n),
                name,
                protection: None,
            }
        })
        .collect()
}

pub(crate) fn build_cache(usage: &Value) -> Vec<CacheRecord> {
    list(usage, "BuildCache")
        .map(|r| CacheRecord {
            id: text(r, "ID"),
            kind: text(r, "Type"),
            description: text(r, "Description"),
            in_use: r.get("InUse").and_then(Value::as_bool).unwrap_or(false),
            shared: r.get("Shared").and_then(Value::as_bool).unwrap_or(false),
            size: size(r, "Size").unwrap_or(0),
            created_at: text(r, "CreatedAt"),
            last_used_at: r.get("LastUsedAt").and_then(Value::as_str).map(str::to_string),
            usage_count: r.get("UsageCount").and_then(Value::as_u64).unwrap_or(0),
        })
        .collect()
}

/// Coolify, from what only Coolify creates: its own containers and its `coolify.*` labels.
pub(crate) fn coolify(containers: &[ContainerInfo]) -> Coolify {
    let mut evidence = Vec::new();
    for container in containers {
        if policy::is_coolify_infrastructure(container) {
            evidence.push(format!("container {}", container.name));
        }
    }
    let managed = containers.iter().filter(|c| c.labels.keys().any(|key| key.starts_with("coolify."))).count();
    if managed > 0 {
        evidence.push(format!("{managed} container(s) with coolify.* labels"));
    }
    Coolify { detected: !evidence.is_empty(), evidence }
}

pub(crate) fn totals(
    usage: &Value,
    report_images: &[ImageInfo],
    containers: &[ContainerInfo],
    volumes: &[VolumeInfo],
    cache: &[CacheRecord],
) -> Totals {
    Totals {
        images_bytes: size(usage, "LayersSize").unwrap_or(0),
        unused_images_exclusive_bytes: report_images.iter().filter(|i| i.used_by.is_empty()).map(ImageInfo::exclusive_size).sum(),
        containers_rw_bytes: containers.iter().filter_map(|c| c.size_rw).sum(),
        stopped_containers_rw_bytes: containers.iter().filter(|c| c.is_stopped()).filter_map(|c| c.size_rw).sum(),
        volumes_bytes: volumes.iter().filter_map(|v| v.size).sum(),
        unused_volumes_bytes: volumes.iter().filter(|v| v.used_by.is_empty()).filter_map(|v| v.size).sum(),
        // Shared records are counted by the images that hold them.
        build_cache_bytes: cache.iter().filter(|r| !r.shared).map(|r| r.size).sum(),
        build_cache_in_use_bytes: cache.iter().filter(|r| !r.shared && r.in_use).map(|r| r.size).sum(),
    }
}

/// Recommendations that need no change from Slimmy to be useful.
pub(crate) fn advise(report: &DockerReport, config: &DockerConfig) -> Vec<Advice> {
    let mut advice = Vec::new();
    let mut push = |id: &str, subject: Option<String>, bytes: Option<u64>| advice.push(Advice { id: id.to_string(), subject, bytes });
    if report.coolify.detected {
        push("coolify-manages-cleanup", None, None);
    }
    if report.engine.logging_driver == "json-file" {
        // json-file keeps every line for ever unless max-size is set.
        push("log-rotation", Some(report.engine.logging_driver.clone()), None);
    }
    let budget = config.build_cache_budget_bytes;
    if budget > 0 && report.totals.build_cache_bytes > budget {
        push("build-cache-over-budget", None, Some(report.totals.build_cache_bytes - budget));
    } else if budget == 0 && report.totals.build_cache_bytes > 10 << 30 {
        push("build-cache-large", None, Some(report.totals.build_cache_bytes));
    }
    if !report.builders.is_empty() && report.builders.iter().any(|b| !b.has_gc_policy) {
        push("builder-without-gc", report.builders.iter().find(|b| !b.has_gc_policy).map(|b| b.name.clone()), None);
    }
    for image in report.images.iter().filter(|i| i.size > 2 << 30) {
        push("large-image", Some(image.display_name()), Some(image.size));
    }
    if report.totals.stopped_containers_rw_bytes > 1 << 30 {
        push("stopped-containers", None, Some(report.totals.stopped_containers_rw_bytes));
    }
    if report.totals.unused_volumes_bytes > 0 {
        // Listed, never cleaned automatically: an unused volume may be someone's database.
        push("unused-volumes-review", None, Some(report.totals.unused_volumes_bytes));
    }
    match report.engine.backing_filesystem.as_deref() {
        Some("btrfs" | "zfs") => push("native-compression-possible", report.engine.backing_filesystem.clone(), None),
        _ if matches!(report.engine.storage_driver.as_str(), "btrfs" | "zfs") => {
            push("native-compression-possible", Some(report.engine.storage_driver.clone()), None)
        }
        _ => {}
    }
    if report.context.remote {
        push("remote-context", Some(report.context.name.clone()), None);
    }
    advice
}

fn docker_cli(context: &Context, arguments: &[&str]) -> Option<String> {
    let docker = slimmy_platform::which("docker")?;
    let output = Command::new(docker).args(["--context", &context.name]).args(arguments).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Read everything about the daemon behind `context`. Refuses remote daemons that the
/// configuration does not list.
pub fn analyze(context: &Context, config: &DockerConfig) -> Result<DockerReport> {
    if context.remote && !config.allowed_remote_contexts.contains(&context.name) {
        return Err(Error::Refused(format!("{} is a remote Docker context; add it to docker.allowed_remote_contexts to work with it", context.name)));
    }
    let socket = context.socket.as_ref().ok_or_else(|| {
        Error::Unsupported(format!(
            "context {} ({}) is not a local Unix socket; this version only talks to local daemons",
            context.name, context.host
        ))
    })?;
    analyze_api(&Api::unix(socket), context, config, true)
}

/// As [`analyze`], with the API handle given (and the `docker` CLI optional).
pub fn analyze_api(api: &Api, context: &Context, config: &DockerConfig, use_cli: bool) -> Result<DockerReport> {
    let (version, info) = (api.get("/version")?, api.get("/info")?);
    let usage = api.get("/system/df")?;
    let containers = containers(&api.get("/containers/json?all=true")?, &usage);
    let images = images(&usage, &containers);
    let volumes = volumes(&usage, &containers);
    let networks = networks(&api.get("/networks")?, &containers);
    let build_cache = build_cache(&usage);
    let builders = if use_cli { docker_cli(context, &["buildx", "ls", "--format", "{{json .}}"]).map(|out| parse_builders(&out)) } else { None };
    let mut report = DockerReport {
        context: context.clone(),
        scanned_at: slimmy_platform::now(),
        engine: engine_info(&version, &info, context),
        totals: totals(&usage, &images, &containers, &volumes, &build_cache),
        coolify: coolify(&containers),
        compose_available: use_cli && docker_cli(context, &["compose", "version", "--short"]).is_some(),
        buildx_available: builders.is_some(),
        builders: builders.unwrap_or_default(),
        images,
        containers,
        volumes,
        networks,
        build_cache,
        advice: Vec::new(),
    };
    policy::protect(&mut report, config);
    report.advice = advise(&report, config);
    Ok(report)
}

/// `docker buildx ls --format json` prints one line per node; a builder is listed once.
pub(crate) fn parse_builders(lines: &str) -> Vec<Builder> {
    let mut builders: Vec<Builder> = Vec::new();
    for b in lines.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
        let name = text(&b, "Name");
        if name.is_empty() || builders.iter().any(|known| known.name == name) {
            continue;
        }
        builders.push(Builder {
            name,
            driver: text(&b, "Driver"),
            current: b.get("Current").and_then(Value::as_bool).unwrap_or(false),
            nodes: list(&b, "Nodes").map(|n| text(n, "Name")).filter(|n| !n.is_empty()).collect(),
            has_gc_policy: list(&b, "Nodes").any(|n| n.get("GCPolicy").and_then(Value::as_array).is_some_and(|rules| !rules.is_empty())),
            last_activity: b.get("LastActivity").and_then(Value::as_str).map(str::to_string),
        });
    }
    builders
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_builder_printed_once_per_node_is_listed_once() {
        let lines = concat!(
            r#"{"Current":true,"Driver":"docker","Name":"default","LastActivity":"2026-12-09T21:42:46Z","Nodes":[{"Name":"default","GCPolicy":[{"all":true,"maxUsedSpace":6000000000}]}]}"#,
            "\n",
            r#"{"Current":true,"Driver":"docker","Name":"default","Nodes":[{"Name":"default","GCPolicy":[{"all":true}]}]}"#,
            "\n",
            r#"{"Current":false,"Driver":"docker-container","Name":"ci","Nodes":[{"Name":"ci0","GCPolicy":null}]}"#,
            "\nnot json\n"
        );
        let builders = parse_builders(lines);
        assert_eq!(builders.iter().map(|b| (b.name.as_str(), b.has_gc_policy)).collect::<Vec<_>>(), [("default", true), ("ci", false)]);
        assert_eq!(builders[1].nodes, ["ci0"]);
    }
}
