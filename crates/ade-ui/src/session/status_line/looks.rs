use ade_core::{SessionId, TaskSession, Tone};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Entity, Role, SharedString, TestSupportExt, div};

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
        let (words, is_settled) = line_of(comparison);
        let judging = self.judging_of(session.id, cx);
        let judging = judging.filter(|_| !is_settled).cloned();
        let is_open = judging.is_some();
        if let Some(judging) = &judging {
            let yields = !self.has_nothing_to_say(cx);
            judging.update(cx, |judging, _| judging.yields(yields));
        }
        let tone = match is_settled {
            true => Tone::Proven,
            false => Tone::Open,
        };
        let lane = h_flex().h(size::ROW).child(sign(tone, cx));
        let (beside, inline) = sheet.placed(lane.into_any_element());
        let chevron = inline_icon(match is_open {
            true => IconName::ChevronDown,
            false => IconName::ChevronRight,
        });
        let of = session.clone();
        let line = h_flex()
            .id(ids::looks_line(session.id))
            .w_full()
            .min_h(size::ROW)
            .gap(space::S2)
            .type_body()
            .text_color(cx.theme().foreground)
            .aria_label(words.clone())
            .children(inline)
            .child(div().min_w_0().child(SharedString::from(words)))
            .when(!is_settled, |line| {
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
