use ade_core::Ability;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, KeyDownEvent, MouseDownEvent, Pixels, Role, SharedString,
    TestSupportExt, Window, deferred, div,
};

use super::Bar;
use super::cell::What;
use super::facts::InTheWay;
use super::fit::Side;
use super::proven::parts;
use super::rooms::Drawn;
use super::told::told_of;
use crate::fault::{Fault, Notice};
use crate::ids;
use crate::motion::entering_in;
use crate::tokens::bar::{EDGE, HEIGHT, POPOVER};
use crate::tokens::{Type, motion, press, radius, space};
use crate::words::Words as _;

const COMPACT: &str = "/compact";

fn starts_at(what: What, drawn: &[Drawn]) -> Option<(Pixels, Pixels)> {
    let left: Vec<&Drawn> = drawn.iter().filter(|it| it.side == Side::Left).collect();
    let at = left.iter().position(|it| it.cell.what == what)?;
    let before = left[..at].iter();
    let starts = before.fold(EDGE, |starts, cell| starts + cell.width);
    Some((starts, starts + left[at].width))
}

impl Bar {
    pub(super) fn opens(&mut self, what: What, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == Some(what) {
            return self.closes(window, cx);
        }
        if self.open.is_none() {
            self.opened_from = window.focused(cx).map(|held| held.downgrade());
        }
        self.open = Some(what);
        window.focus(&self.pop_focus, cx);
        cx.notify();
    }

    pub(super) fn closes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.take().is_none() {
            return;
        }
        let before = self.opened_from.take().and_then(|held| held.upgrade());
        let page = self.cockpit.read(cx).page_focus().clone();
        if self.pop_focus.contains_focused(window, cx) {
            window.focus(&before.unwrap_or(page), cx);
        }
        cx.notify();
    }

    fn fault(&self, fault: &Fault, cx: &Context<Self>) -> AnyElement {
        let name = fault.name;
        let away = (!fault.waits).then(|| {
            Button::new(ids::STRIP_CLOSE)
                .ghost()
                .icon(IconName::X)
                .text_color(cx.theme().muted_foreground)
                .tooltip(say::fault::dismiss())
                .on_click(cx.listener(move |bar, _, window, cx| {
                    bar.closes(window, cx);
                    bar.cockpit
                        .update(cx, |cockpit, cx| cockpit.put_away(name, cx));
                }))
        });
        let notice = Notice::new(ids::STRIP, fault.clone(), &self.cockpit);
        match away {
            Some(away) => notice.closed_by(away),
            None => notice,
        }
        .into_any_element()
    }

    fn compaction(&self, cx: &Context<Self>) -> Option<Div> {
        let chat = self.facts.chat.as_ref()?;
        let context = chat.context.as_ref()?;
        let title = say::session::context_share(context.percent);
        let compact = Button::new(ids::BAR_COMPACT)
            .label(say::session::compact())
            .offered(cx.theme().foreground, cx)
            .on_click(cx.listener(|bar, _, window, cx| {
                bar.closes(window, cx);
                bar.session
                    .update(cx, |session, cx| session.run_command(COMPACT, cx));
            }));
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.state().session(chat.id);
        let compacts = session.is_some_and(|session| session.can(Ability::Compacts));
        let may_go = compacts && cockpit.send_block(cx).is_none();
        let body = v_flex()
            .child(titled(title.into()))
            .child(quiet(context.tokens.clone().into(), cx));
        Some(body.when(may_go, |body| {
            body.child(h_flex().pt(space::S3).child(compact))
        }))
    }

    fn proof(&self, cx: &Context<Self>) -> Option<Div> {
        let view = self.cockpit.read(cx);
        let session = view.state().session(self.facts.chat.as_ref()?.id)?;
        let checks = self.facts.chat.as_ref()?.checks.as_ref()?;
        let line = checks.line.clone().or_else(|| checks.sentence.clone());
        let proof = view.proof_of(session);
        let parts = proof.map(|proof| parts(proof, cx));
        let project = session.project_id;
        let known = project.map(|id| view.approved_checks(id));
        let has_checks = known.is_some_and(|checks| !checks.is_empty());
        let add = project.filter(|_| !has_checks).map(|project| {
            Button::new(ids::BAR_ADD_CHECKS)
                .label(say::proof::add_checks())
                .word(cx.theme().foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(move |bar, _, window, cx| {
                    bar.closes(window, cx);
                    bar.cockpit
                        .update(cx, |cockpit, cx| cockpit.open_project(project, cx));
                }))
        });
        let body = v_flex()
            .gap(space::S3)
            .children(line.map(|line| titled(line.into())))
            .children(parts.unwrap_or_default())
            .children(add.map(|add| h_flex().child(add)));
        Some(body)
    }

    fn inside(&self, what: What, cx: &Context<Self>) -> Option<AnyElement> {
        match (what, &self.facts.in_the_way) {
            (What::Fault, Some(InTheWay::App(fault))) => Some(self.fault(fault, cx)),
            (What::Fault, Some(offline)) => {
                let told = told_of(offline);
                let body = v_flex()
                    .child(titled(told.headline.into()))
                    .child(quiet(told.advice.into(), cx));
                Some(body.into_any_element())
            }
            (What::Context, _) => self.compaction(cx).map(IntoElement::into_any_element),
            (What::Checks, _) => self.proof(cx).map(IntoElement::into_any_element),
            _ => None,
        }
    }

    pub(super) fn popover(
        &self,
        drawn: &[Drawn],
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let what = self.open?;
        let inside = self.inside(what, cx)?;
        let (starts, ends) = starts_at(what, drawn)?;
        let cell = drawn.iter().find(|it| it.cell.what == what)?;
        let spoken = SharedString::from(cell.cell.spoken.clone());
        let last = window.viewport_size().width - EDGE - POPOVER.px();
        let top = window.viewport_size().height - HEIGHT.px();
        let theme = cx.theme();
        let plate = v_flex()
            .id(ids::BAR_POPOVER)
            .w_full()
            .px(space::S4)
            .py(space::S3)
            .rounded(radius::LG)
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .role(Role::Group)
            .aria_label(spoken)
            .track_focus(&self.pop_focus)
            .occlude()
            .on_key_down(cx.listener(|bar, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    bar.closes(window, cx);
                    cx.stop_propagation();
                }
            }))
            .on_mouse_down_out(cx.listener(move |bar, event: &MouseDownEvent, window, cx| {
                let at = event.position;
                let is_on_its_cell = at.y >= top && at.x >= starts && at.x < ends;
                if !is_on_its_cell {
                    bar.closes(window, cx);
                }
            }))
            .child(inside)
            .test_support();
        let comes = entering_in(
            motion::BASE,
            div().w_full().child(plate),
            what.id().into(),
            cx,
        );
        let placed = div()
            .absolute()
            .left(starts.min(last))
            .bottom(HEIGHT.px() + space::S2)
            .w(POPOVER)
            .child(comes);
        Some(deferred(placed).into_any_element())
    }
}

fn titled(text: SharedString) -> Div {
    div().w_full().type_body().font_medium().child(text)
}

fn quiet(text: SharedString, cx: &Context<Bar>) -> Div {
    div()
        .w_full()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text)
}
