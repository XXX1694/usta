use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::danger::{Danger, Shared};
use crate::port::{MOST_IN_A_RANGE, Port, is_seen_from_outside, merge, range};

const EVERYWHERE: &str = "0.0.0.0";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub name: String,
    pub print: String,
    pub ports: Vec<Port>,
    pub needs: Vec<String>,
    pub dangers: Vec<Danger>,
    pub is_on_demand: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blueprint {
    pub project: String,
    pub print: String,
    pub plans: Vec<Plan>,
    pub are_env_files_known: bool,
}

impl Blueprint {
    pub(crate) fn read(
        root: &Path,
        whole: &[u8],
        unresolved: Option<&[u8]>,
        prints: &str,
    ) -> Option<Self> {
        let read: Value = serde_json::from_slice(whole).ok()?;
        let prints: BTreeMap<&str, &str> = prints
            .lines()
            .filter_map(|line| line.trim().rsplit_once(' '))
            .collect();
        let shared = Shared::of(root, &read);
        let unresolved = unresolved.and_then(|told| serde_json::from_slice::<Value>(told).ok());
        let files = |name: &str| unresolved.as_ref()?.get("services")?.get(name);
        let services = read.get("services")?.as_object()?;
        let plans = services.iter().map(|(name, service)| Plan {
            name: name.clone(),
            print: prints
                .get(name.as_str())
                .copied()
                .unwrap_or_default()
                .to_owned(),
            ports: ports_of(service),
            needs: needs_of(service),
            dangers: shared.dangers_of(service, files(name)),
            is_on_demand: has_a_profile(service),
        });
        let project = read.get("name").and_then(Value::as_str);
        Some(Self {
            project: project.unwrap_or_default().to_owned(),
            print: print_of(whole),
            plans: plans.collect(),
            are_env_files_known: unresolved.is_some(),
        })
    }

    pub fn plan(&self, name: &str) -> Option<&Plan> {
        self.plans.iter().find(|plan| plan.name == name)
    }

    pub fn all_that_start_with(&self, service: Option<&str>) -> Vec<&Plan> {
        let mut wanted: Vec<&Plan> = match service {
            Some(name) => self.plan(name).into_iter().collect(),
            None => {
                let plans = self.plans.iter();
                plans.filter(|plan| !plan.is_on_demand).collect()
            }
        };
        let mut at = 0;
        while let Some(plan) = wanted.get(at).copied() {
            for name in &plan.needs {
                let is_known = wanted.iter().any(|known| known.name == *name);
                wanted.extend(self.plan(name).filter(|_| !is_known));
            }
            at += 1;
        }
        wanted
    }
}

fn print_of(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn needs_of(service: &Value) -> Vec<String> {
    let needs = service.get("depends_on").and_then(Value::as_object);
    needs.map_or(Vec::new(), |needs| needs.keys().cloned().collect())
}

fn has_a_profile(service: &Value) -> bool {
    let profiles = service.get("profiles").and_then(Value::as_array);
    profiles.is_some_and(|profiles| !profiles.is_empty())
}

fn ports_of(service: &Value) -> Vec<Port> {
    let mut ports = Vec::new();
    let told = service.get("ports").and_then(Value::as_array);
    for port in told.into_iter().flatten() {
        let text = |name: &str| port.get(name).and_then(Value::as_str);
        let address = text("host_ip").unwrap_or(EVERYWHERE);
        let target = port.get("target").and_then(Value::as_u64);
        let target = target.and_then(|target| u16::try_from(target).ok());
        let published = text("published").and_then(range);
        let (Some((first, last)), Some(target)) = (published, target) else {
            continue;
        };
        for published in (first..=last).take(usize::from(MOST_IN_A_RANGE)) {
            merge(
                &mut ports,
                Port {
                    published,
                    target,
                    is_open_to_the_network: is_seen_from_outside(address),
                },
            );
        }
    }
    ports
}
