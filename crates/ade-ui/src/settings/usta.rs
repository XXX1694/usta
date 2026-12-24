use ade_core::{Prefs, journal};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, SharedString, Window, div};

use super::{history, switch};
use crate::cockpit::Cockpit;
use crate::page::{self, Aside, Leaf};
use crate::tokens::{press, space};
use crate::words::Words as _;
use crate::{about, ids, release};

const REPORT: &str = "Report a problem…";
const SHOW_LOG: &str = "Show log";
const HOLDS: &str = "What went wrong inside Usta. No messages, keys or folder names";
const ASKS: &str = "Asks GitHub once a day, sends nothing about you";

pub(super) fn usta(
    leaf: Leaf,
    cockpit: &Entity<Cockpit>,
    chosen: &Prefs,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let history = history::row(cockpit, window, cx);
    let quiet = cx.theme().muted_foreground;
    let target = cockpit.clone();
    let report = Button::new(ids::SETTINGS_VERSION)
        .label(REPORT)
        .word(quiet, cx)
        .on_click(move |_, window, cx| about::open(&target, window, cx));
    let version = h_flex()
        .gap(space::S3)
        .child(report)
        .child(div().child(SharedString::from(about::version(cx))));
    let newer = release::newer(cx).map(|there| {
        Button::new(ids::SETTINGS_RELEASE)
            .label(format!("Get {}", there.name()))
            .word(cx.theme().foreground, cx)
            .on_click(|_, _, cx| release::open_the_page(cx))
    });
    let looks = h_flex().gap(space::S2).children(newer).child(switch(
        ids::SETTINGS_RELEASES,
        "New versions",
        chosen.look_for_releases,
        |prefs, on| prefs.look_for_releases = on,
    ));
    let mut rows = vec![
        page::setting("Version", Aside::default(), version, cx),
        page::setting("Look for new versions", Aside::told(ASKS), looks, cx),
    ];
    rows.extend(history);
    rows.extend(journal::folder().map(|folder| {
        let show = Button::new(ids::SETTINGS_LOG)
            .label(SHOW_LOG)
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(move |_, _, cx| cx.reveal_path(&folder.join(journal::FILE)));
        page::setting("Log", Aside::told(HOLDS), show, cx)
    }));
    page::section(leaf, "Usta", rows, cx)
}
