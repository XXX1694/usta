use ade_core::Foreseen;
use ade_words as say;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, Pixels, TestSupportExt, Window, div, px,
};

use super::Back;
use super::groups::{Group, group, height, named_in_a_line};
use super::whole::{Parts, more_below};
use crate::cockpit::hour;
use crate::commits::cut_below;
use crate::ids;
use crate::team::measure::width_of;
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{face, size, space};

impl Back {
    pub(super) fn files(
        &self,
        seen: &Foreseen,
        window: &Window,
        cx: &Context<Self>,
    ) -> (Div, Option<AnyElement>) {
        let at = hour(self.point.taken_at);
        let parts = Parts::default();
        let drawn = |kind: Group| {
            let is_whole = self.unfolded.contains(&kind);
            group(kind, seen, &at, is_whole, &parts, cx)
        };
        let groups: Vec<_> = Group::SCROLLED.into_iter().filter_map(drawn).collect();
        let is_unfolded = self.unfolded.contains(&Group::Stay);
        let is_named = !is_unfolded && !self.has_room_for_all(seen, window, cx);
        let (stays, around) = match seen.stay.is_empty() {
            true => (None, Pixels::ZERO),
            false if is_named => {
                let line = named_in_a_line(seen, cx).into_any_element();
                (Some(line), size::BODY_LINE + space::S4)
            }
            false => {
                let whole = div()
                    .id(ids::BACK_STAYS)
                    .w_full()
                    .max_h(layout::BACK_STAYS_HEIGHT)
                    .overflow_y_scroll()
                    .children(group(
                        Group::Stay,
                        seen,
                        &at,
                        is_unfolded,
                        &Parts::default(),
                        cx,
                    ));
                (
                    Some(whole.into_any_element()),
                    layout::BACK_STAYS_HEIGHT.px(),
                )
            }
        };
        let around = self.around_the_list(seen, window, cx) + around;
        let list = self.listed((groups.into_iter(), &parts), around, window, cx);
        (list, stays)
    }

    fn listed(
        &self,
        (groups, parts): (impl Iterator<Item = impl IntoElement>, &Parts),
        around: Pixels,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let room = window.viewport_size().height - around;
        let most = room
            .min(layout::BACK_LIST_HEIGHT.px())
            .max(size::ROW_XL.px());
        let below = self.scroll.max_offset().y + self.scroll.offset().y;
        let is_cut = below > Pixels::ZERO;
        let ends = parts.end_on_a_whole_one(is_cut, cx);
        div()
            .relative()
            .w_full()
            .child(
                v_flex()
                    .id(ids::BACK_LIST)
                    .w_full()
                    .max_h(most)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .gap(space::S4)
                    .children(groups)
                    .test_support(),
            )
            .child(ends)
            .children(is_cut.then(|| more_below(cx)))
            .children(is_cut.then(|| cut_below(cx)))
    }

    fn around_the_list(&self, seen: &Foreseen, window: &Window, cx: &App) -> Pixels {
        let words = say::back::only_files();
        let words = width_of(words, face::META.px(), FontWeight::NORMAL, window, cx);
        let room = within(layout::BACK_WIDTH, window) - space::S6 * 2.;
        let wraps = (px(words) > room).then(|| size::META_LINE.px());
        let news = self.changed_at.map(|_| size::BODY_LINE + space::S4);
        let unknown = (!seen.knows_mine).then(|| size::META_LINE.px());
        let more = [wraps, news, unknown].into_iter().flatten();
        let always = layout::BACK_AIR + layout::BACK_WORDS.px();
        more.fold(always, |all, line| all + line)
    }

    fn has_room_for_all(&self, seen: &Foreseen, window: &Window, cx: &App) -> bool {
        let tall = |kind: Group| height(kind, seen, self.unfolded.contains(&kind));
        let groups: Vec<Pixels> = Group::SCROLLED.into_iter().filter_map(tall).collect();
        let gaps = groups.iter().skip(1).map(|_| space::S4);
        let wanted = groups
            .iter()
            .copied()
            .chain(gaps)
            .fold(Pixels::ZERO, |all, one| all + one);
        let around = self.around_the_list(seen, window, cx) + layout::BACK_STAYS_HEIGHT.px();
        let room = window.viewport_size().height - around;
        room >= wanted.min(layout::BACK_LIST_HEIGHT.px())
    }
}
