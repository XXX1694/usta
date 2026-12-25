mod details;
mod page;
mod versions;
mod wing;

use gpui_kit::prelude::*;
use gpui_kit::{App, ClipboardItem, Entity, Global, SharedString, Window};

use self::details::Facts;
pub(crate) use self::page::show;
use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, tell_with_another_way};
use crate::toasts::{self, Toast};
use crate::trouble::report::Versions;

const ISSUES: &str = "https://github.com/XXX1694/usta/issues/new";
const LEFT_OUT: &str = "Never in it: paths, names, code and keys.";
const REPORT: &str = "Copy and open GitHub";
const COPY: &str = "Copy details";
const COPIED: &str = "Details copied";
const COPIED_KEY: &str = "about-copied";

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

fn copy(text: &SharedString, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    toasts::push(Toast::info(COPIED).key(COPIED_KEY), window, cx);
}

fn details(
    cockpit: &Entity<Cockpit>,
    window: &Window,
    cx: &App,
) -> impl FnOnce(&Versions) -> String + Send + 'static {
    let facts = Facts::of(cockpit.read(cx), window.viewport_size(), cx);
    move |versions| facts.told(versions)
}

pub fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let claude = cockpit
        .read(cx)
        .terminals()
        .read(cx)
        .claude_version()
        .map(|version| version.to_string());
    let told = details(cockpit, window, cx);
    let read = cx.background_spawn(async move {
        let versions = Versions::read(claude);
        (versions.usta(), told(&versions))
    });
    window
        .spawn(cx, async move |cx| {
            let (usta, told) = read.await;
            cx.update(|window, cx| report(&usta, told.into(), window, cx))
                .ok();
        })
        .detach();
}

fn report(usta: &str, told: SharedString, window: &mut Window, cx: &mut App) {
    let question = Question {
        title: format!("Usta {usta}").into(),
        note: LEFT_OUT.into(),
        answer: REPORT,
        weight: Weight::Usual,
    };
    let (reported, copied) = (told.clone(), told.clone());
    tell_with_another_way(
        question,
        told,
        COPY,
        window,
        cx,
        move |window, cx| {
            copy(&reported, window, cx);
            cx.open_url(ISSUES);
        },
        move |window, cx| copy(&copied, window, cx),
    );
}
