use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity};

use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::format::counted;
use crate::ids;
use crate::page::{self, Aside, Leaf};
use crate::tokens::press;
use crate::widgets::Idle as _;
use crate::words::Words as _;

const REMOVE: &str = "Remove…";
const NOWHERE: &str = "None";
const CHATS_NEED_THEM: &str = "Without them the chats stay empty";
const LEAVES: &str = "Usta's lines leave .claude/settings.local.json, everything of yours stays. A chat offers to put them back.";

pub(super) fn projects(leaf: Leaf, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
    let count = cockpit.read(cx).projects_with_hooks();
    let target = cockpit.clone();
    let leave = Button::new(ids::SETTINGS_LEAVE)
        .label(if count == 0 { NOWHERE } else { REMOVE })
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .idle(cx, count == 0)
        .on_click(move |_, window, cx| {
            let cockpit = target.clone();
            let question = Question {
                title: format!("Take Usta out of {}?", counted(count, "project")).into(),
                note: LEAVES.into(),
                answer: "Take it out",
                weight: Weight::Usual,
            };
            ask(question, window, cx, move |_, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.leave_the_projects(cx));
            });
        });
    page::section(
        leaf,
        "Projects",
        [page::setting(
            "Usta's lines in Claude settings",
            Aside {
                regret: Some(CHATS_NEED_THEM),
                told: None,
            },
            leave,
            cx,
        )],
        cx,
    )
}
