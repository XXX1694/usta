use std::path::Path;

use ade_git::{Apart, GitError};
use ade_project::gates;
use ade_project::{Check, Gates};
use ade_services::{Env, compose_file, env_of_a_copy};

const PROJECT_OF_COMPOSE: &str = "COMPOSE_PROJECT_NAME";
const CLEARS_WITHIN: u64 = 60;

pub(super) fn env_in(apart: &Apart, folder: &Path) -> Result<Env, GitError> {
    let given = env_of_a_copy(folder).map_err(std::io::Error::other)?;
    let mut env: Env = given
        .into_iter()
        .map(|(name, value)| (name, apart.lead_here(&value)))
        .collect();
    env.push((PROJECT_OF_COMPOSE.to_owned(), apart.name()));
    Ok(env)
}

pub(super) async fn clears_containers(shell: &str, apart: &Apart, env: &Env) {
    if compose_file(apart.folder()).is_none() {
        return;
    }
    let name = apart.name();
    let down =
        format!("docker compose -p {name} down --volumes --remove-orphans --rmi local --timeout 5");
    let plan = Gates {
        timeout_seconds: CLEARS_WITHIN,
        ..Gates::of([Check::new(name, down)])
    };
    gates::run(shell, apart.folder(), env, &plan, |_| {}).await;
}
