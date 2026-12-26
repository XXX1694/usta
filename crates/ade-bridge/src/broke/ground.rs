use std::path::Path;

use ade_git::Apart;
use ade_project::gates;
use ade_project::{Check, Gates};
use ade_services::{Docker, Env, Met, compose_file};

use super::Quest;

const PROJECT_OF_COMPOSE: &str = "COMPOSE_PROJECT_NAME";
const CLEARS_WITHIN: u64 = 60;
const CLEARS: &str = include_str!("ground/clears.sh");

pub(super) fn env_in(apart: &Apart, given: Env) -> Env {
    let mut env: Env = given
        .into_iter()
        .map(|(name, value)| (name, apart.lead_here(&value)))
        .collect();
    env.push((PROJECT_OF_COMPOSE.to_owned(), apart.name()));
    env
}

pub(super) fn volumes_met(docker: &Docker, shell: &str, folder: &Path) -> Vec<Met> {
    let met = docker.volumes_met_in(folder).or_else(|_| {
        let docker = docker.clone();
        let docker = docker.as_in_the_terminal(Path::new(shell), folder)?;
        docker.volumes_met_in(folder)
    });
    met.unwrap_or_else(|lack| {
        tracing::info!(?lack, "which volumes a check will meet is not known");
        Vec::new()
    })
}

pub(super) async fn clears_containers(quest: &Quest, apart: &Apart, env: &Env) {
    let mut folders = [apart.folder(), quest.folder.as_path()].into_iter();
    if folders.all(|folder| compose_file(folder).is_none()) {
        return;
    }
    let name = apart.name();
    let clears = format!("name={name}\n{CLEARS}");
    let plan = Gates {
        timeout_seconds: CLEARS_WITHIN,
        ..Gates::of([Check::new(name, clears)])
    };
    gates::run(&quest.shell, apart.folder(), env, &plan, |_| {}).await;
}
