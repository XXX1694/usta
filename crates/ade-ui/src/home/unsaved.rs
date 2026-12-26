use std::path::PathBuf;

use ade_core::timeline::file_name;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, SharedString, TestSupportExt, Window, div};

use super::keys::{Keys, Spot};
use super::line::{line_frame, sign, under_a_card};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::tokens::{Type, size};
use crate::widgets::inline_icon;

#[derive(Clone)]
pub(super) struct Unsaved {
    first: PathBuf,
    told: SharedString,
    pub(super) is_under_a_card: bool,
}

impl Unsaved {
    pub(super) fn of(cockpit: &Cockpit) -> Option<Self> {
        let files = cockpit.unsaved_files();
        let first = files.first()?.clone();
        let told = say::code::tab_unsaved(file_name(&first.to_string_lossy()));
        let told = match files.len() {
            1 => told,
            many => format!("{told} · {}", say::code::more_reasons(many - 1)),
        };
        Some(Self {
            first,
            told: told.into(),
            is_under_a_card: false,
        })
    }

    pub(super) fn room(&self) -> Pixels {
        size::ROW_LG.px() + under_a_card(self.is_under_a_card)
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (cockpit, first) = (cockpit.clone(), self.first.clone());
        let press = move |_: &mut Window, cx: &mut App| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.open_in_code(first.clone(), false, cx);
            });
        };
        let words = div()
            .min_w_0()
            .truncate()
            .child(self.told.clone())
            .test_text(self.told.clone());
        let row = h_flex().id(ids::HOME_UNSAVED).size_full();
        let row = keys
            .walkable(row, Spot::Unsaved, self.told.clone(), press, cx)
            .cursor_pointer()
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(sign(inline_icon(IconName::Pencil)))
            .child(words)
            .test_support()
            .map(|row| keys.stop(Spot::Unsaved, row, cx));
        let frame = ids::HOME_UNSAVED_LINE.into();
        let height = size::ROW_LG.px();
        let line = line_frame(frame, height, keys, Spot::Unsaved, window, cx).child(row);
        div()
            .pt(under_a_card(self.is_under_a_card))
            .child(line)
            .into_any_element()
    }
}
