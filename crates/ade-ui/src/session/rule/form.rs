use ade_core::EventId;
use ade_project::knowledge::NewRule;
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Subscription, Window};

use crate::session::SessionView;

const MOST_LINES: usize = 5;
const APART: &str = ", ";

pub(super) struct Form {
    pub(super) key: EventId,
    pub(super) text: Entity<TextareaState>,
    pub(super) files: Entity<InputState>,
    _heard: [Subscription; 2],
}

fn saves(view: &mut SessionView, key: EventId, event: &InputEvent, cx: &mut Context<SessionView>) {
    if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
        view.saves_the_rule(key, cx);
    }
}

impl Form {
    pub(super) fn new(
        key: EventId,
        rule: &NewRule,
        window: &mut Window,
        cx: &mut Context<SessionView>,
    ) -> Self {
        let (written, listed) = (rule.text.clone(), rule.paths.join(APART));
        let text = cx.new(|cx| {
            let state = TextareaState::new(window, cx).auto_grow(1, MOST_LINES);
            let mut state = state.submit_on_enter(true);
            state.set_value(written, window, cx);
            state
        });
        let files = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(say::rule::every_file())
                .default_value(listed)
        });
        let heard = [
            cx.subscribe(&text, move |view, _, event: &InputEvent, cx| {
                saves(view, key, event, cx);
            }),
            cx.subscribe(&files, move |view, _, event: &InputEvent, cx| {
                saves(view, key, event, cx);
            }),
        ];
        text.update(cx, |text, cx| text.focus(window, cx));
        Self {
            key,
            text,
            files,
            _heard: heard,
        }
    }

    pub(super) fn rule(&self, cx: &App) -> Option<NewRule> {
        let files = self.files.read(cx).value();
        let files = files.split([',', ' ']).map(str::to_owned);
        NewRule::of(&self.text.read(cx).value(), files)
    }
}
