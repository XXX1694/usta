mod atlas;
mod harbor;
mod harbor_fixes;
mod ledger;
mod runner;
mod script;

use std::path::PathBuf;
use std::time::Duration;

use tokio::task::JoinSet;

use crate::bus::EventBus;
use crate::project::Project;
use script::ProjectSpec;

const PROJECTS: [&ProjectSpec; 3] = [&harbor::PROJECT, &atlas::PROJECT, &ledger::PROJECT];

#[derive(Clone, Copy, Debug)]
pub struct DemoConfig {
    pub pace: Duration,
    pub review_hold: Duration,
}

impl Default for DemoConfig {
    fn default() -> Self {
        Self {
            pace: Duration::from_millis(1_150),
            review_hold: Duration::from_secs(14),
        }
    }
}

pub struct DemoFeed {
    bus: EventBus,
    config: DemoConfig,
    workspace: PathBuf,
}

impl DemoFeed {
    pub fn new(bus: EventBus) -> Self {
        Self {
            bus,
            config: DemoConfig::default(),
            workspace: PathBuf::from("~/demo"),
        }
    }

    pub fn with_config(mut self, config: DemoConfig) -> Self {
        self.config = config;
        self
    }

    pub async fn run(self) {
        let mut tracks = JoinSet::new();
        for spec in PROJECTS {
            let project = Project::new(spec.name, self.workspace.join(spec.name))
                .with_stack(spec.stack)
                .with_surfaces(spec.surfaces.iter().copied())
                .with_max_slots(spec.max_slots);
            self.bus.publish_project(project.clone());
            for track in spec.tracks {
                tracks.spawn(runner::run_track(
                    self.bus.clone(),
                    self.config,
                    project.clone(),
                    track,
                ));
            }
        }
        while tracks.join_next().await.is_some() {}
    }
}
