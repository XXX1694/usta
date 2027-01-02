use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, SharedString, TestSupportExt, Window, div};

use super::keys::{Keys, Spot};
use super::line::{line_frame, sign};
use crate::cockpit::Cockpit;
use crate::names::Script;
use crate::tokens::{Type, face, home, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

#[derive(Clone)]
pub(super) struct NowhereLine {
    pub(super) project: ProjectId,
    told: SharedString,
    lines: usize,
}

pub(super) fn lines(
    cockpit: &Cockpit,
    width: Pixels,
    window: &Window,
    cx: &App,
) -> Vec<NowhereLine> {
    let signs = home::SIGNS.px() + size::ICON_SM.px() + space::S1;
    let room = width + home::AROUND_A_LINE - space::S2 * 2. - signs;
    let words = Script::words(face::BODY.px());
    let all = cockpit.all_sent_nowhere().into_iter();
    let lines = all.map(|(project, name, found)| {
        let told = say::home::sent_nowhere(name, found.commits, found.base);
        let lines = words.lines(&told, room, window, cx).min(home::REASON_LINES);
        NowhereLine {
            project,
            told: told.into(),
            lines,
        }
    });
    lines.collect()
}

impl NowhereLine {
    pub(super) fn height(&self) -> Pixels {
        size::ROW_LG.px() + size::BODY_LINE.px() * (self.lines - 1) as f32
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
        let words = div()
            .min_w_0()
            .line_clamp(self.lines)
            .child(self.told.clone());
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
        let line = line_frame(frame, self.height(), keys, spot, window, cx).child(row);
        line.into_any_element()
    }
}
