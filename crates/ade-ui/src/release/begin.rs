use ade_release::{Arrival, Opens, Plan, Signer, Web};
use anyhow::{Context as _, Result};

use super::hands::{Grounds, Hands};
use crate::launch::Launch;
use crate::{instance, offscreen};

fn signer() -> Signer {
    match offscreen::pretended_web() {
        Some(_) => Signer::on_trial(offscreen::pretended_team().as_deref()),
        None => Signer::usta(),
    }
}

pub(crate) fn finish(plan: &Plan) -> Result<()> {
    let opens = match offscreen::is_driven() {
        true => Opens::Plainly,
        false => Opens::AsAnApp,
    };
    ade_release::finish(plan, &signer(), opens)
        .map(drop)
        .context("putting the new version in its place")
}

fn arguments(launch: &Launch) -> Vec<String> {
    let file = launch.data.as_ref().map(|file| {
        let file = file.to_string_lossy().into_owned();
        vec!["--data".to_owned(), file]
    });
    file.unwrap_or_default()
}

pub(crate) fn looks_after_a_new_version(launch: &Launch) {
    let program = std::env::current_exe().ok();
    let (Some(program), Some(home), Some(room)) =
        (program, launch.bridge_home(), launch.update_room())
    else {
        return;
    };
    let new = Arrival::of(&program, &room).filter(Arrival::has_nobody_to_look_after_it);
    let Some(new) = new else { return };
    let plan = Plan::looks_after(&new, &instance::lock_of(&home), arguments(launch));
    if let Err(error) = plan.begin(&program) {
        tracing::warn!(%error, "nobody looks after the new version");
    }
}

pub(crate) fn hands_for(launch: &Launch) -> Option<Hands> {
    let home = launch.bridge_home()?;
    Some(Hands::of(Grounds {
        web: offscreen::pretended_web().unwrap_or_else(Web::github),
        signer: signer(),
        room: launch.update_room()?,
        lock: instance::lock_of(&home),
        program: std::env::current_exe().ok()?,
        arguments: arguments(launch),
    }))
}
