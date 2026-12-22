mod atlas;
mod harbor;
mod harbor_fixes;
mod ledger;
mod pulse;
mod runner;
mod scene;
mod script;

use std::path::PathBuf;
use std::time::Duration;

use chrono::TimeDelta;
use tokio::task::JoinSet;

use crate::bus::EventBus;
use crate::project::Project;
use crate::session::{DiffStat, TaskSession};
use crate::time;
pub use scene::{Call, Called, Played, Player, Scene, Staged};
use script::{PastSession, ProjectSpec};

const PROJECTS: [&ProjectSpec; 4] = [
    &harbor::PROJECT,
    &atlas::PROJECT,
    &ledger::PROJECT,
    &pulse::PROJECT,
];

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
            if let Some(past) = &spec.past {
                self.bus.publish_session(past_session(&project, past));
            }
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

fn past_session(project: &Project, past: &PastSession) -> TaskSession {
    let ended_at = time::now() - TimeDelta::minutes(past.minutes_ago);
    let (added, removed, files) = past.diff;
    TaskSession::new(past.title, past.prompt, project.root.clone())
        .with_project(project.id)
        .with_model(past.model)
        .with_effort(past.effort)
        .with_branch(past.branch)
        .with_agent_status(past.ended)
        .with_diff(DiffStat {
            added,
            removed,
            files,
        })
        .with_timestamps(ended_at - TimeDelta::minutes(18), ended_at)
}
