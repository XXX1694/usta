mod details;
mod draft;
mod form;
mod page;
mod report;
mod versions;
mod wing;

use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Global, Window};

use self::details::{Facts, Group};
pub(crate) use self::page::{sample, show};
use crate::cockpit::Cockpit;
use crate::trouble::report::Versions;

#[derive(Default)]
struct Here(Versions);

impl Global for Here {}

pub(crate) fn stand(versions: Versions, cx: &mut App) {
    cx.set_global(Here(versions));
    cx.refresh_windows();
}

pub(crate) fn version(cx: &App) -> String {
    match cx.try_global::<Here>() {
        Some(here) => here.0.usta(),
        None => env!("CARGO_PKG_VERSION").to_owned(),
    }
}

pub(crate) fn number(cx: &App) -> String {
    let here = cx.try_global::<Here>();
    here.map_or_else(
        || env!("CARGO_PKG_VERSION").to_owned(),
        |it| it.0.usta.clone(),
    )
}

fn details(
    cockpit: &Entity<Cockpit>,
    window: &Window,
    cx: &App,
) -> impl FnOnce(&Versions) -> Vec<Group> + Send + 'static {
    let facts = Facts::of(cockpit.read(cx), window.viewport_size(), cx);
    move |versions| facts.groups(versions)
}

pub fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let claude = cockpit
        .read(cx)
        .terminals()
        .read(cx)
        .claude_version()
        .map(|version| version.to_string());
    let told = details(cockpit, window, cx);
    let read = cx.background_spawn(async move { told(&Versions::read(claude)) });
    let shown = report::show(window, cx).downgrade();
    cx.spawn(async move |cx| {
        let groups = read.await;
        shown
            .update(cx, |report, cx| report.has_read(groups, cx))
            .ok();
    })
    .detach();
}
