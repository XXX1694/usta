use ade_core::{SessionId, TaskSession, Tone};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Entity, Role, SharedString, TestSupportExt, div};

use super::super::SessionView;
use super::super::sheet::Sheet;
use crate::before::{AllJudged, Judging, line_of};
use crate::evidence::sign;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::entering;
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;

impl SessionView {
    pub fn curtain_at(&self, cx: &App) -> Option<f32> {
        let judging = self.life.looks_open.as_ref()?.read(cx);
        judging.is_drawn().then(|| judging.share())
    }

    fn opens_the_looks(&mut self, session: &TaskSession, cx: &mut Context<Self>) {
        if self.life.looks_open.take().is_some() {
            cx.notify();
            return;
        }
        let (cockpit, id) = (self.cockpit.clone(), session.id);
        let judging = cx.new(|cx| Judging::new(cockpit, id, cx));
        cx.subscribe(&judging, |view, _, _: &AllJudged, cx| {
            view.life.looks_open = None;
            cx.notify();
        })
        .detach();
        self.life.looks_open = Some(judging);
        cx.notify();
    }

    pub(in crate::session) fn judging_of(
        &self,
        session: SessionId,
        cx: &App,
    ) -> Option<&Entity<Judging>> {
        let judging = self.life.looks_open.as_ref();
        judging.filter(|it| it.read(cx).session() == session)
    }

    pub(super) fn looks_line(
        &self,
        session: &TaskSession,
        sheet: Sheet,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let comparison = self.cockpit.read(cx).looks_of(session)?;
        let told = line_of(comparison);
        let judging = self.judging_of(session.id, cx);
        let judging = judging.filter(|_| told.can_open).cloned();
        let is_open = judging.is_some();
        if let Some(judging) = &judging {
            let yields = !self.has_nothing_to_say(cx);
            judging.update(cx, |judging, _| judging.yields(yields));
        }
        let mark = match told.is_good {
            true => sign(Tone::Proven, cx),
            false => set_side_by_side(cx),
        };
        let lane = h_flex().h(size::ROW).child(mark);
        let (beside, inline) = sheet.placed(lane.into_any_element());
        let chevron = inline_icon(match is_open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        });
        let of = session.clone();
        let mut name = vec![told.words.clone()];
        name.extend(told.more.clone().into_iter().chain(told.hint.clone()));
        let quiet = cx.theme().muted_foreground;
        let line = h_flex()
            .id(ids::looks_line(session.id))
            .w_full()
            .min_h(size::ROW)
            .gap(space::S2)
            .type_body()
            .text_color(cx.theme().foreground)
            .aria_label(name.join(". "))
            .children(inline)
            .child(div().min_w_0().child(SharedString::from(told.words)))
            .children(told.more.map(|more| {
                let more = SharedString::from(more);
                div().min_w_0().truncate().text_color(quiet).child(more)
            }))
            .when_some(told.hint, |line, hint| {
                let hint = SharedString::from(hint);
                line.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            })
            .when(told.can_open, |line| {
                line.cursor_pointer()
                    .role(Role::Button)
                    .aria_expanded(is_open)
                    .keyboard_stop(cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.opens_the_looks(&of, cx)))
                    .child(chevron.text_color(fill::idle(cx)))
            })
            .test_support();
        let line = entering(line, ids::looks_line(session.id), cx);
        let body = v_flex().w_full().child(line).children(judging);
        Some(sheet.row(beside, body).into_any_element())
    }
}

fn set_side_by_side(cx: &App) -> Div {
    let icon = inline_icon(IconName::Columns2).text_color(cx.theme().muted_foreground);
    h_flex()
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(icon)
}
