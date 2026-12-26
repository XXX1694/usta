use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, SharedString, TestSupportExt, Window, div};

use super::keys::{Keys, Spot};
use super::line::{line_frame, sign, under_a_card};
use crate::cockpit::Cockpit;
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

#[derive(Clone)]
pub(super) struct NowhereLine {
    pub(super) project: ProjectId,
    told: SharedString,
    pub(super) is_under_a_card: bool,
}

pub(super) fn lines(cockpit: &Cockpit) -> Vec<NowhereLine> {
    let all = cockpit.all_sent_nowhere().into_iter();
    let lines = all.map(|(project, name, found)| NowhereLine {
        project,
        told: say::home::sent_nowhere(name, found.commits, found.base).into(),
        is_under_a_card: false,
    });
    lines.collect()
}

impl NowhereLine {
    pub(super) fn height(&self) -> Pixels {
        size::ROW_LG.px() + under_a_card(self.is_under_a_card)
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (project, spot) = (self.project, Spot::Nowhere(self.project));
        let opens = cockpit.clone();
        let press = move |_: &mut Window, cx: &mut App| {
            opens.update(cx, |cockpit, cx| {
                cockpit.opens_what_was_sent_nowhere(project, cx);
            });
        };
        let words = div().min_w_0().truncate().child(self.told.clone());
        let chevron = inline_icon(IconName::ChevronRight).flex_none();
        let row = h_flex().id(ids::sent_nowhere(project)).size_full();
        let row = keys
            .walkable(row, spot, self.told.clone(), press, cx)
            .cursor_pointer()
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(sign(inline_icon(IconName::CloudUpload)))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(space::S1)
                    .child(words)
                    .child(chevron.text_color(fill::idle(cx))),
            )
            .test_support()
            .map(|row| keys.stop(spot, row, cx));
        let frame = ids::sent_nowhere_line(project);
        let line = line_frame(frame, size::ROW_LG.px(), keys, spot, window, cx).child(row);
        div()
            .pt(under_a_card(self.is_under_a_card))
            .child(line)
            .into_any_element()
    }
}
