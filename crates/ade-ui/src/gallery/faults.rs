use std::path::Path;

use ade_core::{ProjectId, SessionId, StoreTrouble};
use ade_devices::Lack;
use ade_project::Ground;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, div};

use crate::fault::{
    Around, Fault, Notice, about_an_app_that_never_ran, about_an_ended_app, about_ground,
    about_lack, about_outage,
};
use crate::tokens::{Type, space, width};

const PORT: &str = "Error: Port 5173 is already in use";

fn samples() -> [(&'static str, &'static str, Fault); 6] {
    let (project, session) = (ProjectId::new(), SessionId::new());
    let root = Path::new("/work/shop");
    let broken = Ground::BrokenSettings {
        line: 3,
        said: "expected value at line 3 column 14".to_owned(),
    };
    [
        (
            "gallery-ground",
            "A project that cannot be worked in: the repair, and one other way as a word",
            about_ground(&Ground::Gone, project, root),
        ),
        (
            "gallery-settings",
            "The exact words are in Details",
            about_ground(&broken, project, root),
        ),
        (
            "gallery-run",
            "What will run stands whole beside its button: the press approves exactly it",
            about_an_app_that_never_ran(session, "npm run dev"),
        ),
        (
            "gallery-port",
            "An app that ended says why",
            about_an_ended_app(session, PORT, None),
        ),
        (
            "gallery-lack",
            "Something this Mac lacks, told only where it is needed: a quiet sign",
            about_lack(Lack::Xcode, &Around::default()),
        ),
        (
            "gallery-disk",
            "The whole app is concerned: in the window it is one line at the bottom",
            about_outage(StoreTrouble::Full),
        ),
    ]
}

pub(super) fn faults(cx: &App) -> AnyElement {
    let rows = samples().into_iter().map(|(place, label, fault)| {
        v_flex()
            .w_full()
            .max_w(width::CARD_SAMPLE)
            .gap(space::S2)
            .child(
                div()
                    .type_caption()
                    .text_color(cx.theme().muted_foreground)
                    .child(label),
            )
            .child(Notice::only_drawn(place, fault))
    });
    v_flex()
        .w_full()
        .gap(space::S6)
        .children(rows)
        .into_any_element()
}
