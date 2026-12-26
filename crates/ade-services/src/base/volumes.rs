use std::path::Path;
use std::time::Duration;

use ade_core::Lack;
use serde_json::{Map, Value};

use super::Met;
use crate::docker::Docker;
use crate::place::compose_file;

const PATIENCE: Duration = Duration::from_secs(20);
const APART: &str = "usta-apart";
const ASKS: [&str; 8] = [
    "compose",
    "-p",
    APART,
    "--profile",
    "*",
    "config",
    "--format",
    "json",
];

impl Docker {
    pub fn volumes_met_in(&self, folder: &Path) -> Result<Vec<Met>, Lack> {
        if compose_file(folder).is_none() {
            return Ok(Vec::new());
        }
        let here = self.program().clone().in_folder(folder);
        let answer = here.asked(&ASKS, PATIENCE)?;
        Ok(met_in(&answer.printed))
    }
}

fn met_in(printed: &[u8]) -> Vec<Met> {
    let read: Value = serde_json::from_slice(printed).unwrap_or_default();
    let volumes = read.get("volumes").and_then(Value::as_object);
    let names = volumes.into_iter().flat_map(Map::values);
    let names = names.filter_map(|volume| volume.get("name")?.as_str());
    let shared = names.filter(|name| !name.contains(APART));
    let mut met: Vec<Met> = shared
        .map(|name| Met {
            name: name.to_owned(),
            is_here: true,
        })
        .collect();
    met.sort_unstable();
    met
}
