use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Sizable, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use super::components::gallery_id;
use crate::folio::{parted, slip};
use crate::key_caps::caps;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, press, sheet, space, width};
use crate::words::Words as _;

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
                    "Orchestrator",
                    "Plans and delegates; subagents write the code",
                    switch("on", true),
                    cx,
                ),
                page::setting("Search the sessions", "", caps("⇧⌘F", cx), cx),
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
            [page::setting(
                "Model",
                "Always the latest version of it",
                model,
                cx,
            )],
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
                .child(
                    div()
                        .type_title()
                        .child("Approve the commands of this project"),
                )
                .child(page::hint("Nothing runs them until you do.", cx))
                .child(div().flex().child(yes("ready", false))),
        )
        .child(parted(yes("idle", true), Some(no.into_any_element())))
        .into_any_element()
}
