use ade_core::{StoreSize, time};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, Stateful, Task, TestSupportExt, Window, div};

use crate::cockpit::Cockpit;
use crate::format::disk;
use crate::ids;
use crate::page::{self, Aside};
use crate::tokens::space;

const NOTHING_IS_LOST: &str = "Details older than 30 days are packed, nothing is deleted.";

struct Weighed {
    size: Option<StoreSize>,
    _asked: Task<()>,
}

impl Weighed {
    fn of(cockpit: &Entity<Cockpit>, cx: &mut Context<Self>) -> Self {
        let store = cockpit.read(cx).store();
        let read = store.map(|store| cx.background_spawn(async move { store.size(time::now()) }));
        Self {
            size: None,
            _asked: cx.spawn(async move |this, cx| {
                let Some(read) = read else {
                    return;
                };
                match read.await {
                    Ok(size) => {
                        this.update(cx, |this, cx| {
                            this.size = Some(size);
                            cx.notify();
                        })
                        .ok();
                    }
                    Err(error) => tracing::warn!(%error, "the size of the history is not known"),
                }
            }),
        }
    }
}

pub(super) fn row(
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Stateful<Div>> {
    let weighed =
        window.use_keyed_state(ids::SETTINGS_HISTORY, cx, |_, cx| Weighed::of(cockpit, cx));
    let size = weighed.read(cx).size?;
    let old = (size.old_details > 0).then(|| {
        div()
            .text_color(cx.theme().muted_foreground)
            .child(format!("{} older than 30 days", disk(size.old_details)))
    });
    let weight = h_flex()
        .id(ids::SETTINGS_HISTORY)
        .gap(space::S3)
        .children(old)
        .child(disk(size.history))
        .test_support();
    let copies = match size.copies {
        0 => String::new(),
        copies => format!(" Copies from before updates take {} more.", disk(copies)),
    };
    let told = Aside::told(format!("{NOTHING_IS_LOST}{copies}"));
    Some(page::setting("Session history", told, weight, cx))
}
