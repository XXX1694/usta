use std::time::Instant;

use ade_core::{Ability, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TextView;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Escape, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, Focusable as _, Pixels, ScrollHandle,
    SharedString, Subscription, TestSupportExt, Window, div,
};

use super::SessionView;
use super::said::{AS_IT_IS, dressed};
use super::sheet::Sheet;
use crate::closed::Part;
use crate::cockpit::{Answered, SendBlock, SideQuestion, question_beside};
use crate::folio::blank;
use crate::ids;
use crate::motion::{now, progress, risen};
use crate::theme::layout;
use crate::tokens::{Type, motion, press, radius, size, space, width};
use crate::tongue;
use crate::voice::while_it_is;
use crate::widgets::plain;
use crate::words::Words as _;

struct Field {
    state: Entity<InputState>,
    _heard: Subscription,
}

#[derive(Default)]
pub(super) struct SideSheet {
    open: Option<SessionId>,
    since: Option<Instant>,
    field: Option<Field>,
    scroll: ScrollHandle,
    seen: usize,
}

fn why(block: Option<SendBlock>) -> Option<&'static str> {
    match block? {
        SendBlock::NotRunning => Some(say::side_talk::not_running()),
        SendBlock::CardOpen | SendBlock::Asks => Some(say::side_talk::waits_for_you()),
        SendBlock::NotHeard => None,
    }
}

impl SessionView {
    pub fn has_the_side_sheet(&self) -> bool {
        self.shown.is_some() && self.side_sheet.open == self.shown
    }

    fn side_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(field) = &self.side_sheet.field {
            return field.state.clone();
        }
        let state = tongue::field(say::side_talk::hint, window, cx);
        let heard = cx.subscribe_in(&state, window, |view, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                view.asks_what_is_written(window, cx);
            }
        });
        self.side_sheet.field = Some(Field {
            state: state.clone(),
            _heard: heard,
        });
        state
    }

    pub(crate) fn turns_the_side_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.has_the_side_sheet() {
            true => self.closes_the_side_sheet(window, cx),
            false => self.opens_the_side_sheet(window, cx),
        }
    }

    pub(super) fn opens_the_side_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.shown_can(Ability::AnswersBeside, cx)
            || self.cockpit.read(cx).shown_session().is_none()
        {
            return;
        }
        if !self.has_the_side_sheet() {
            self.side_sheet.since = Some(now(cx));
            self.side_sheet.open = self.shown;
        }
        let field = self.side_field(window, cx);
        window.focus(&field.focus_handle(cx), cx);
        self.side_sheet.scroll.scroll_to_bottom();
        cx.notify();
    }

    fn closes_the_side_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.side_sheet.open = None;
        self.focus_composer(window, cx);
        cx.notify();
    }

    fn asks_what_is_written(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let field = self.side_field(window, cx);
        let question = field.read(cx).value().to_string();
        if self.asks_on_the_side(&question, cx) {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
    }

    fn asks_on_the_side(&mut self, question: &str, cx: &mut Context<Self>) -> bool {
        let Some(session) = self.shown else {
            return false;
        };
        let asked = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.ask_beside(session, question, cx));
        if asked {
            self.side_sheet.scroll.scroll_to_bottom();
            cx.notify();
        }
        asked
    }

    pub(super) fn takes_a_side_question(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let written = self.message(cx);
        let question = question_beside(&written).filter(|_| Part::SideTalk.is_open());
        let question = question.filter(|_| self.shown_can(Ability::AnswersBeside, cx));
        let Some(question) = question else {
            return false;
        };
        self.composer
            .update(cx, |composer, cx| composer.set_value("", window, cx));
        self.opens_the_side_sheet(window, cx);
        if !question.is_empty() && !self.asks_on_the_side(&question, cx) {
            let field = self.side_field(window, cx);
            field.update(cx, |field, cx| field.set_value(question, window, cx));
        }
        true
    }

    fn exchange(
        &self,
        session: SessionId,
        at: usize,
        asked: &SideQuestion,
        cx: &Context<Self>,
    ) -> Div {
        let quiet = cx.theme().muted_foreground;
        let question = SharedString::from(asked.question.to_string());
        let answer = match &asked.answered {
            Answered::NotYet => div()
                .type_body()
                .text_color(quiet)
                .child(say::side_talk::answers())
                .into_any_element(),
            Answered::Said(text) => {
                let text = TextView::markdown(ids::side_answer(session, at), text.to_string());
                let text = div()
                    .w_full()
                    .type_body()
                    .child(dressed(text, AS_IT_IS, cx));
                text.into_any_element()
            }
            Answered::Never => v_flex()
                .items_start()
                .type_body()
                .child(say::side_talk::no_answer())
                .child(self.way_to_the_terminal(cx))
                .into_any_element(),
        };
        v_flex()
            .w_full()
            .gap(space::S1)
            .child(
                div()
                    .type_meta()
                    .text_color(quiet)
                    .line_clamp(layout::SIDE_QUESTION_LINES)
                    .child(plain(question)),
            )
            .child(answer)
    }

    fn way_to_the_terminal(&self, cx: &Context<Self>) -> Button {
        Button::new(ids::SIDE_TERMINAL)
            .label(say::next::open_terminal())
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(|view, _, window, cx| {
                view.cockpit.update(cx, |cockpit, cx| {
                    cockpit.open_agent_terminal(window, cx);
                });
            }))
    }

    fn side_buttons(&self, last: Option<&SideQuestion>, cx: &Context<Self>) -> Div {
        let quiet = cx.theme().muted_foreground;
        let said = last.and_then(|last| match &last.answered {
            Answered::Said(text) => Some(text.to_string()),
            _ => None,
        });
        let copy = said.map(|text| {
            Button::new(ids::SIDE_COPY)
                .ghost()
                .text_color(quiet)
                .icon(IconName::Copy)
                .tooltip(say::side_talk::copy())
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                })
        });
        let close = Button::new(ids::SIDE_CLOSE)
            .ghost()
            .text_color(quiet)
            .icon(IconName::X)
            .tooltip(say::common::close())
            .on_click(cx.listener(|view, _, window, cx| view.closes_the_side_sheet(window, cx)));
        h_flex().flex_none().children(copy).child(close)
    }

    pub(super) fn side_sheet(
        &mut self,
        session: &TaskSession,
        (sheet, above): (Sheet, Pixels),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.side_sheet.open != Some(session.id) || !Part::SideTalk.is_open() {
            return None;
        }
        let field = self.side_field(window, cx);
        let shown = progress(true, self.side_sheet.since, motion::WORDS_COME, window, cx);
        let cockpit = self.cockpit.read(cx);
        let asked = cockpit.asked_beside(session.id);
        let said = asked.iter().filter(|it| it.answered != Answered::NotYet);
        let said = said.count() + asked.len();
        if std::mem::replace(&mut self.side_sheet.seen, said) != said {
            self.side_sheet.scroll.scroll_to_bottom();
        }
        let cockpit = self.cockpit.read(cx);
        let asked = cockpit.asked_beside(session.id);
        let theme = cx.theme();
        let two_drafts = cockpit
            .two_drafts_wait(session.id, cx)
            .then(say::side_talk::two_drafts);
        let told = why(cockpit.why_not_beside(session.id, cx)).or(two_drafts);
        let told = told.or_else(|| asked.is_empty().then(say::side_talk::stays_apart));
        let talk = (!asked.is_empty()).then(|| {
            let all = asked.iter().enumerate();
            let all = all.map(|(at, asked)| self.exchange(session.id, at, asked, cx));
            v_flex()
                .id(ids::SIDE_ANSWERS)
                .w_full()
                .max_h(size::ASKED)
                .overflow_y_scroll()
                .track_scroll(&self.side_sheet.scroll)
                .px(space::S4)
                .pt(space::S3)
                .gap(space::S4)
                .children(all)
                .test_support()
        });
        let (view, asks) = (cx.weak_entity(), self.side_sheet.open);
        let same_talk = while_it_is(move |cx| {
            let is_same = |view: &Self, _: &App| view.side_sheet.open == asks;
            view.read_with(cx, is_same).unwrap_or(false)
        });
        let written = h_flex()
            .w_full()
            .pl(space::S4)
            .pr(space::S2)
            .py(space::S2)
            .gap(space::S2)
            .child(
                div().flex_1().min_w_0().child(
                    blank(ids::SIDE_FIELD, &field)
                        .named(say::side_talk::hint())
                        .staying(same_talk),
                ),
            )
            .child(self.side_buttons(asked.last(), cx));
        let told = told.map(|told| {
            div()
                .px(space::S4)
                .pb(space::S3)
                .type_note()
                .text_color(theme.muted_foreground)
                .child(told)
        });
        let card = v_flex()
            .id(ids::SIDE_SHEET)
            .occlude()
            .w(width::SIDE_TALK)
            .max_w_full()
            .rounded(radius::LG)
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .on_action(cx.listener(|view, _: &Escape, window, cx| {
                view.closes_the_side_sheet(window, cx);
            }))
            .children(talk)
            .child(written)
            .children(told)
            .test_support();
        let row = h_flex().w_full().justify_end().child(risen(card, shown));
        let place = div()
            .absolute()
            .bottom_full()
            .left_0()
            .right_0()
            .pb(above + space::S2)
            .child(sheet.row(None, row));
        Some(place.into_any_element())
    }
}
