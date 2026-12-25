use ade_release::{Opens, Plan, Signer, Web};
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

pub(crate) fn hands_for(launch: &Launch) -> Option<Hands> {
    let arguments = launch.data.as_ref().map(|file| {
        let file = file.to_string_lossy().into_owned();
        vec!["--data".to_owned(), file]
    });
    let home = launch.bridge_home()?;
    Some(Hands::of(Grounds {
        web: offscreen::pretended_web().unwrap_or_else(Web::github),
        signer: signer(),
        room: launch.update_room()?,
        lock: instance::lock_of(&home),
        program: std::env::current_exe().ok()?,
        arguments: arguments.unwrap_or_default(),
    }))
}
