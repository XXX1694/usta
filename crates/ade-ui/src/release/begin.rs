use std::sync::{Mutex, PoisonError};

use ade_core::journal;
use ade_release::{Arrival, Opens, Plan, Pulse, Signer, Web};
use anyhow::{Context as _, Result};
use gpui_kit::{App, AppContext as _};

use super::door;
use super::hands::{Grounds, Hands};
use super::stays::{has_to_tidy_first, shows_that_it_lives};
use super::update::{unfolds, watch};
use crate::launch::Launch;
use crate::trouble::report::Versions;
use crate::{about, instance, offscreen};

static PULSE: Mutex<Option<Pulse>> = Mutex::new(None);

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
    let new = Arrival::of(&program, &room).filter(Arrival::is_new);
    let Some(new) = new else { return };
    *PULSE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Pulse::of(&new));
    if !new.has_nobody_to_look_after_it() {
        return;
    }
    let plan = Plan::looks_after(&new, &instance::lock_of(&home), arguments(launch));
    if let Err(error) = plan.begin(&program) {
        tracing::warn!(%error, "nobody looks after the new version");
    }
}

fn hands_for(launch: &Launch) -> Option<Hands> {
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

pub(crate) fn learns_the_version(launch: &Launch, cx: &mut App) {
    if let Some(room) = launch.update_room() {
        has_to_tidy_first(cx);
        unfolds(&room, cx);
    }
    let pulse = PULSE.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(pulse) = pulse {
        shows_that_it_lives(pulse, cx);
    }
    let read = cx.background_spawn(async { Versions::read(None) });
    let watched = door().zip(hands_for(launch));
    cx.spawn(async move |cx| {
        let versions = read.await;
        cx.update(|cx| {
            journal::tell(&versions.line());
            if let Some((door, hands)) = watched {
                watch(&versions.usta, versions.build.as_deref(), door, hands, cx);
            }
            about::stand(versions, cx);
        });
    })
    .detach();
}
