use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Sizable, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::components::gallery_id;
use crate::dialogs::told_text;
use crate::folio::{parted, slip};
use crate::key_caps::caps;
use crate::page::{self, Aside, Leaf};

use crate::tokens::{Type, leaf as paper, press, sheet, space, width};
use crate::words::Words as _;

const REPORT: &str = "Usta 0.2.0 (31)\nmacOS 26.3 on Apple M3 Pro\nClaude Code 2.1.357\nOpen sessions: 2 idle, 1 working";

pub fn rows(cx: &App) -> AnyElement {
    let switch =
        |name: &'static str, on: bool| Switch::new(gallery_id("switch", name)).checked(on).small();
    let model = Button::new(gallery_id("page", "model"))
        .label("Opus")
        .word(cx.theme().foreground, cx)
        .opens(cx)
        .mr(-press::PAD);
    let rows = |leaf: Leaf| {
        page::section(
            leaf,
            "New sessions",
            [
                page::setting(
                    || "Orchestrator",
                    Aside {
                        regret: Some(say::settings::orchestrates().into()),
                        told: None,
                    },
                    switch("on", true),
                    cx,
                ),
                page::setting(|| "Search sessions", Aside::default(), caps("⇧⌘F", cx), cx),
            ],
            cx,
        )
    };
    v_flex()
        .w_full()
        .max_w(paper::PAGE)
        .child(rows(Leaf::Annotated))
        .child(page::section(
            Leaf::Plain,
            "New sessions",
            [page::setting(|| "Model", Aside::default(), model, cx)],
            cx,
        ))
        .into_any_element()
}

pub fn answers(cx: &App) -> AnyElement {
    let yes = |name: &'static str, disabled: bool| {
        Button::new(gallery_id("answer", name))
            .label("Approve")
            .commit(disabled, cx)
    };
    let no = Button::new(gallery_id("answer", "cancel"))
        .label("Cancel")
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD);
    v_flex()
        .w(width::SAMPLE)
        .pl(sheet::SLIP)
        .gap(space::S6)
        .child(
            slip(cx)
                .child(div().type_title().child("Approve these commands"))
                .child(page::hint("Approval covers exactly this text.", cx))
                .child(div().flex().child(yes("ready", false))),
        )
        .child(parted(yes("idle", true), Some(no.into_any_element())))
        .child(told_text(REPORT.into(), cx))
        .into_any_element()
}
