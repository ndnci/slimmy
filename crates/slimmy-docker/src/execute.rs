//! Carrying out a cleanup. Nothing is trusted from the plan: the daemon is read again and
//! each resource must still be unused and unprotected. Removals are never forced, so Docker
//! itself refuses anything that became used in between.

use crate::analyze::analyze_api;
use crate::client::{Api, encode};
use crate::contexts::{Context, contexts};
use crate::model::DockerReport;
use slimmy_core::config::Docker as DockerConfig;
use slimmy_core::plan::{Action, ActionKind, DockerRef};
use slimmy_core::progress::CancelToken;
use slimmy_core::{Error, Result};

/// What became of one resource of a removal.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Outcome {
    pub resource: DockerRef,
    /// `removed`, `gone`, `protected`, `in-use`, `refused` or `failed`.
    pub status: String,
    pub detail: String,
}

pub struct Executor {
    config: DockerConfig,
    /// A daemon given directly instead of being looked up by context name.
    fixed: Option<(Context, Api)>,
}

impl Executor {
    pub fn new(config: DockerConfig) -> Executor {
        Executor { config, fixed: None }
    }

    pub fn with_api(config: DockerConfig, context: Context, api: Api) -> Executor {
        Executor { config, fixed: Some((context, api)) }
    }

    fn daemon(&self, name: &str) -> Result<(Context, Api)> {
        if !self.config.enabled {
            return Err(Error::Refused("Docker support is turned off (docker.enabled)".into()));
        }
        let context = match &self.fixed {
            Some((context, api)) if context.name == name => return Ok((context.clone(), api.clone())),
            Some(_) => None,
            None => contexts().into_iter().find(|c| c.name == name),
        }
        .ok_or_else(|| Error::NotFound(format!("Docker context {name}")))?;
        if context.remote && !self.config.allowed_remote_contexts.contains(&context.name) {
            return Err(Error::Refused(format!("{name} is a remote Docker context that docker.allowed_remote_contexts does not list")));
        }
        let socket =
            context.socket.clone().ok_or_else(|| Error::Unsupported(format!("context {name} ({}) is not a local Unix socket", context.host)))?;
        Ok((context, Api::unix(&socket)))
    }

    fn read(&self, context: &Context, api: &Api) -> Result<DockerReport> {
        analyze_api(api, context, &self.config, false)
    }

    fn footprint(report: &DockerReport) -> u64 {
        report.totals.images_bytes + report.totals.containers_rw_bytes + report.totals.build_cache_bytes
    }

    /// Why `resource` may not be removed now, judged on fresh data.
    fn objection(report: &DockerReport, resource: &DockerRef) -> Option<(&'static str, String)> {
        let verdict = |protection: &Option<crate::model::Protection>| {
            protection.as_ref().map(|p| (if p.reason == "in-use" { "in-use" } else { "protected" }, format!("{}: {}", p.reason, p.detail)))
        };
        match resource.kind.as_str() {
            "image" => match report.images.iter().find(|i| i.id == resource.id) {
                Some(image) => verdict(&image.protection),
                None => Some(("gone", String::new())),
            },
            "container" => match report.containers.iter().find(|c| c.id == resource.id) {
                Some(container) => verdict(&container.protection),
                None => Some(("gone", String::new())),
            },
            "network" => match report.networks.iter().find(|n| n.id == resource.id) {
                Some(network) => verdict(&network.protection),
                None => Some(("gone", String::new())),
            },
            // Volumes hold data nothing can rebuild; they have their own, explicit, entry point.
            "volume" => Some(("refused", "volumes are never removed by a cleanup".into())),
            other => Some(("refused", format!("unknown resource kind {other}"))),
        }
    }

    fn delete(api: &Api, path: &str) -> (&'static str, String) {
        match api.request("DELETE", path) {
            Ok(reply) if (200..300).contains(&reply.status) => ("removed", String::new()),
            Ok(reply) if reply.status == 404 => ("gone", String::new()),
            Ok(reply) if reply.status == 409 => ("in-use", reply.message()),
            Ok(reply) => ("failed", format!("{} ({})", reply.message(), reply.status)),
            Err(error) => ("failed", error.to_string()),
        }
    }

    /// Remove the listed resources that are still unused and unprotected. Returns what
    /// happened to each and the daemon's disk footprint before and after.
    pub fn remove(&self, context: &str, resources: &[DockerRef], cancel: &CancelToken) -> Result<(Vec<Outcome>, u64, u64)> {
        let (context, api) = self.daemon(context)?;
        let before = self.read(&context, &api)?;
        let mut outcomes = Vec::with_capacity(resources.len());
        // Containers first: an image is only free once its stopped containers are gone.
        let order = |r: &&DockerRef| match r.kind.as_str() {
            "container" => 0,
            "image" => 1,
            _ => 2,
        };
        let mut ordered: Vec<&DockerRef> = resources.iter().collect();
        ordered.sort_by_key(order);
        for resource in ordered {
            cancel.checkpoint()?;
            let (status, detail) = match Self::objection(&before, resource) {
                Some(objection) => objection,
                None => match resource.kind.as_str() {
                    "image" => Self::delete(&api, &format!("/images/{}?force=false&noprune=false", encode(&resource.id))),
                    // `v=false`: the container's anonymous volumes stay.
                    "container" => Self::delete(&api, &format!("/containers/{}?v=false&force=false&link=false", encode(&resource.id))),
                    _ => Self::delete(&api, &format!("/networks/{}", encode(&resource.id))),
                },
            };
            if status != "removed" {
                tracing::info!(kind = %resource.kind, name = %resource.name, status, detail = %detail, "docker resource left in place");
            }
            outcomes.push(Outcome { resource: resource.clone(), status: status.to_string(), detail });
        }
        let before_bytes = Self::footprint(&before);
        let after_bytes = if outcomes.iter().any(|o| o.status == "removed") {
            Self::footprint(&self.read(&context, &api)?).min(before_bytes)
        } else {
            before_bytes
        };
        Ok((outcomes, before_bytes, after_bytes))
    }

    /// Ask the daemon's own BuildKit to prune its cache. Returns the cache size before and after.
    pub fn prune_build_cache(
        &self,
        context: &str,
        builder: Option<&str>,
        keep_bytes: Option<u64>,
        older_than_hours: Option<u64>,
    ) -> Result<(u64, u64)> {
        if let Some(builder) = builder.filter(|name| *name != "default") {
            return Err(Error::Unsupported(format!(
                "builder {builder} keeps its cache outside the Docker daemon; prune it with docker buildx prune --builder {builder}"
            )));
        }
        let (context, api) = self.daemon(context)?;
        let before = self.read(&context, &api)?.totals.build_cache_bytes;
        let mut query = Vec::new();
        if let Some(keep) = keep_bytes {
            // With a budget, every unused record is a candidate, oldest first, until it fits.
            query.push(format!("keep-storage={keep}"));
            query.push("all=true".to_string());
        }
        if let Some(hours) = older_than_hours.filter(|h| *h > 0) {
            query.push(format!("filters={}", encode(&format!("{{\"until\":[\"{hours}h\"]}}"))));
        }
        let path = if query.is_empty() { "/build/prune".to_string() } else { format!("/build/prune?{}", query.join("&")) };
        let reply = api.request("POST", &path)?;
        if reply.status != 200 {
            return Err(Error::Docker(format!("build cache prune: {} ({})", reply.message(), reply.status)));
        }
        let reclaimed = reply.json()?.get("SpaceReclaimed").and_then(serde_json::Value::as_u64).unwrap_or(0);
        Ok((before, before.saturating_sub(reclaimed)))
    }

    /// Remove volumes the user named one by one. This is never part of a plan: a volume is
    /// refused while anything uses or protects it, and Docker is not asked to force.
    pub fn remove_volumes(&self, context: &str, names: &[String]) -> Result<Vec<Outcome>> {
        let (context, api) = self.daemon(context)?;
        let report = self.read(&context, &api)?;
        let mut outcomes = Vec::new();
        for name in names {
            let volume = report.volumes.iter().find(|v| &v.name == name);
            let resource = DockerRef { kind: "volume".into(), id: name.clone(), name: name.clone(), size: volume.and_then(|v| v.size).unwrap_or(0) };
            let (status, detail) = match volume {
                None => ("gone", String::new()),
                Some(volume) => match &volume.protection {
                    Some(p) => (if p.reason == "in-use" { "in-use" } else { "protected" }, format!("{}: {}", p.reason, p.detail)),
                    None => Self::delete(&api, &format!("/volumes/{}?force=false", encode(name))),
                },
            };
            outcomes.push(Outcome { resource, status: status.to_string(), detail });
        }
        Ok(outcomes)
    }
}

impl slimmy_engine::External for Executor {
    fn execute(&self, action: &Action, cancel: &CancelToken) -> Option<Result<(u64, u64)>> {
        match &action.kind {
            ActionKind::DockerRemove { context, resources } => Some(self.remove(context, resources, cancel).and_then(|(outcomes, before, after)| {
                let failed: Vec<String> =
                    outcomes.iter().filter(|o| o.status == "failed").map(|o| format!("{}: {}", o.resource.name, o.detail)).collect();
                if !failed.is_empty() && !outcomes.iter().any(|o| o.status == "removed") {
                    Err(Error::Docker(failed.join("; ")))
                } else {
                    Ok((before, after))
                }
            })),
            ActionKind::DockerBuildCachePrune { context, builder, keep_bytes, older_than_hours } => {
                Some(self.prune_build_cache(context, builder.as_deref(), *keep_bytes, *older_than_hours))
            }
            _ => None,
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::client::fake::FakeDocker;
    use crate::policy;
    use slimmy_engine::External;

    const OLD: i64 = 1_000_000_000;

    fn daemon() -> (FakeDocker, Executor) {
        let fake = FakeDocker::start();
        fake.answer("GET /version", 200, r#"{"Version":"28.3.3","ApiVersion":"1.51"}"#);
        fake.answer("GET /info", 200, r#"{"Name":"box","Driver":"overlay2","DriverStatus":[["Backing Filesystem","extfs"]],"DockerRootDir":"/var/lib/docker","OperatingSystem":"Ubuntu","SecurityOptions":["name=seccomp"],"LoggingDriver":"json-file"}"#);
        fake.answer(
            "GET /containers/json",
            200,
            &format!(
                r#"[{{"Id":"c1","Names":["/web"],"Image":"app:2","ImageID":"sha256:used","State":"running","Created":{OLD},"Labels":{{}},"Mounts":[{{"Type":"volume","Name":"data"}}],"NetworkSettings":{{"Networks":{{"front":{{}}}}}}}},
                    {{"Id":"c2","Names":["/job"],"Image":"app:1","ImageID":"sha256:old","State":"exited","Created":{OLD},"Labels":{{}},"Mounts":[],"NetworkSettings":{{"Networks":{{}}}}}}]"#
            ),
        );
        fake.answer(
            "GET /system/df",
            200,
            &format!(
                r#"{{"LayersSize":1000,
                    "Images":[{{"Id":"sha256:used","RepoTags":["app:2"],"Created":{OLD},"Size":600,"SharedSize":100,"Labels":null}},
                              {{"Id":"sha256:old","RepoTags":["app:1"],"Created":{OLD},"Size":500,"SharedSize":100,"Labels":null}},
                              {{"Id":"sha256:kept","RepoTags":["db:1"],"Created":{OLD},"Size":300,"SharedSize":0,"Labels":{{"slimmy.protect":"1"}}}}],
                    "Containers":[{{"Id":"c1","SizeRw":5}},{{"Id":"c2","SizeRw":7}}],
                    "Volumes":[{{"Name":"data","Driver":"local","Labels":null,"UsageData":{{"Size":900,"RefCount":1}}}},
                               {{"Name":"orphan","Driver":"local","Labels":null,"UsageData":{{"Size":50,"RefCount":0}}}}],
                    "BuildCache":[{{"ID":"r1","Type":"regular","InUse":false,"Shared":false,"Size":400,"CreatedAt":"2020-01-01T00:00:00Z","LastUsedAt":"2020-01-02T00:00:00Z","UsageCount":3}}]}}"#
            ),
        );
        fake.answer("GET /networks", 200, r#"[{"Id":"n0","Name":"bridge","Driver":"bridge","Labels":{}},{"Id":"n1","Name":"front","Driver":"bridge","Labels":{}},{"Id":"n2","Name":"stale","Driver":"bridge","Labels":{}}]"#);
        let config = DockerConfig { keep_versions_per_repository: 0, ..DockerConfig::default() };
        let context = Context {
            name: "default".into(),
            host: format!("unix://{}", fake.socket.display()),
            socket: Some(fake.socket.clone()),
            remote: false,
            current: true,
            flavor: "engine".into(),
        };
        let executor = Executor::with_api(config, context, Api::unix(&fake.socket));
        (fake, executor)
    }

    fn reference(kind: &str, id: &str) -> DockerRef {
        DockerRef { kind: kind.into(), id: id.into(), name: id.into(), size: 0 }
    }

    fn changes(fake: &FakeDocker) -> Vec<String> {
        fake.asked().into_iter().filter(|request| !request.starts_with("GET ")).collect()
    }

    #[test]
    fn only_what_is_still_unused_and_unprotected_is_deleted_and_never_by_force() {
        let (fake, executor) = daemon();
        fake.answer("DELETE /containers/c2", 204, "");
        fake.answer("DELETE /images/sha256:old", 409, r#"{"message":"conflict: image has dependent child images"}"#);
        fake.answer("DELETE /networks/n2", 204, "");
        let asked = [
            reference("image", "sha256:used"),
            reference("image", "sha256:old"),
            reference("image", "sha256:kept"),
            reference("image", "sha256:vanished"),
            reference("container", "c1"),
            reference("container", "c2"),
            reference("network", "n0"),
            reference("network", "n1"),
            reference("network", "n2"),
            reference("volume", "orphan"),
        ];
        let (outcomes, before, after) = executor.remove("default", &asked, &CancelToken::new()).unwrap();
        let status = |id: &str| outcomes.iter().find(|o| o.resource.id == id).map(|o| o.status.as_str()).unwrap();
        assert_eq!(status("sha256:used"), "in-use");
        // The exited container c2 still references it at the time of the check.
        assert_eq!(status("sha256:old"), "in-use");
        assert_eq!(status("sha256:kept"), "protected");
        assert_eq!(status("sha256:vanished"), "gone");
        assert_eq!(status("c1"), "in-use");
        assert_eq!(status("c2"), "removed");
        assert_eq!(status("n0"), "protected");
        assert_eq!(status("n1"), "in-use");
        assert_eq!(status("n2"), "removed");
        assert_eq!(status("orphan"), "refused");
        assert_eq!(changes(&fake), ["DELETE /containers/c2?v=false&force=false&link=false", "DELETE /networks/n2"]);
        assert_eq!((before, after), (1000 + 12 + 400, 1000 + 12 + 400));
    }

    #[test]
    fn docker_refusing_a_removal_is_reported_not_forced() {
        let (fake, executor) = daemon();
        fake.answer("DELETE /containers/c2", 409, r#"{"message":"container is restarting"}"#);
        let (outcomes, ..) = executor.remove("default", &[reference("container", "c2")], &CancelToken::new()).unwrap();
        assert_eq!((outcomes[0].status.as_str(), outcomes[0].detail.as_str()), ("in-use", "container is restarting"));
        assert_eq!(changes(&fake).len(), 1);
    }

    #[test]
    fn the_build_cache_is_pruned_through_buildkit_with_the_budget_and_the_age() {
        let (fake, executor) = daemon();
        fake.answer("POST /build/prune", 200, r#"{"CachesDeleted":["r1"],"SpaceReclaimed":400}"#);
        let action = Action {
            id: 1,
            kind: ActionKind::DockerBuildCachePrune {
                context: "default".into(),
                builder: None,
                keep_bytes: Some(1 << 30),
                older_than_hours: Some(72),
            },
            reason: "docker-build-cache".into(),
            ecosystem: None,
            estimated_savings: 400,
            risk: slimmy_core::plan::Risk::Low,
            reversibility: slimmy_core::plan::Reversibility::Irreversible,
            selected: true,
        };
        assert_eq!(executor.execute(&action, &CancelToken::new()).unwrap().unwrap(), (400, 0));
        assert_eq!(changes(&fake), ["POST /build/prune?keep-storage=1073741824&all=true&filters=%7B%22until%22%3A%5B%2272h%22%5D%7D"]);
        assert!(matches!(executor.prune_build_cache("default", Some("cloud"), None, None), Err(Error::Unsupported(_))));
    }

    #[test]
    fn a_volume_goes_only_when_named_and_unused() {
        let (fake, executor) = daemon();
        fake.answer("DELETE /volumes/orphan", 204, "");
        let outcomes = executor.remove_volumes("default", &["data".into(), "orphan".into(), "nope".into()]).unwrap();
        let statuses: Vec<&str> = outcomes.iter().map(|o| o.status.as_str()).collect();
        assert_eq!(statuses, ["in-use", "removed", "gone"]);
        assert_eq!(changes(&fake), ["DELETE /volumes/orphan?force=false"]);
    }

    #[test]
    fn nothing_is_touched_when_docker_support_is_off_or_the_context_is_unknown() {
        let (fake, executor) = daemon();
        assert!(matches!(executor.remove("elsewhere", &[reference("container", "c2")], &CancelToken::new()), Err(Error::NotFound(_))));
        let off = Executor::with_api(
            DockerConfig { enabled: false, ..DockerConfig::default() },
            executor.fixed.as_ref().unwrap().0.clone(),
            Api::unix(&fake.socket),
        );
        assert!(matches!(off.remove("default", &[reference("container", "c2")], &CancelToken::new()), Err(Error::Refused(_))));
        assert!(fake.asked().is_empty());
    }

    #[test]
    fn the_analysis_reads_usage_protection_and_advice() {
        let (fake, executor) = daemon();
        let (context, api) = executor.fixed.clone().unwrap();
        let report = analyze_api(&api, &context, &executor.config, false).unwrap();
        assert_eq!(report.engine.version, "28.3.3");
        assert_eq!(report.engine.backing_filesystem.as_deref(), Some("extfs"));
        assert_eq!(report.images.iter().map(|i| i.used_by.len()).collect::<Vec<_>>(), [1, 1, 0]);
        assert_eq!(report.totals.unused_volumes_bytes, 50);
        assert_eq!(report.totals.build_cache_bytes, 400);
        let advice: Vec<&str> = report.advice.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(advice, ["log-rotation", "unused-volumes-review"]);
        let plan = policy::plan_cleanup(
            &report,
            &executor.config,
            policy::CleanupOptions { images: true, stopped_containers: true, unused_networks: true, build_cache: true },
        );
        assert_eq!(plan.remove.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["job", "stale"]);
        assert_eq!(plan.build_cache.as_ref().map(|c| c.estimated_bytes), Some(400));
        assert!(fake.asked().iter().all(|request| request.starts_with("GET ")), "analysis only reads");
    }
}
