use ade_core::EventId;
use ade_project::knowledge::{LONGEST_RULE, NewRule};
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Subscription, Window};

use super::sight::{Sought, rests_on_whole_lines};
use crate::session::SessionView;

const MOST_LINES: usize = 10;
const APART: &str = ", ";

pub(super) struct Form {
    pub(super) key: EventId,
    pub(super) text: Entity<TextareaState>,
    pub(super) files: Entity<InputState>,
    pub(super) is_open: bool,
    pub(super) sought: Sought,
    pub(super) fault: Option<String>,
    _heard: [Subscription; 3],
}

fn hears(view: &mut SessionView, key: EventId, event: &InputEvent, cx: &mut Context<SessionView>) {
    match event {
        InputEvent::PressEnter { shift: false, .. } => view.saves_the_rule(key, cx),
        InputEvent::Change => view.finds_fault(key, None, cx),
        _ => {}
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
                hears(view, key, event, cx);
            }),
            cx.subscribe(&files, move |view, _, event: &InputEvent, cx| {
                hears(view, key, event, cx);
            }),
            cx.observe(&text, |_, text, cx| rests_on_whole_lines(&text, cx)),
        ];
        text.update(cx, |text, cx| text.focus(window, cx));
        let sought = Sought::default();
        sought.begins();
        Self {
            key,
            text,
            files,
            is_open: true,
            sought,
            fault: None,
            _heard: heard,
        }
    }

    pub(super) fn opens_again(&mut self, window: &mut Window, cx: &mut Context<SessionView>) {
        self.is_open = true;
        self.sought.begins();
        self.text.update(cx, |text, cx| text.focus(window, cx));
    }

    pub(super) fn rule(&self, cx: &App) -> Result<NewRule, String> {
        let files = self.files.read(cx).value();
        let files = files.split([',', ' ']).map(str::to_owned);
        let rule = NewRule::of(&self.text.read(cx).value(), files);
        let rule = rule.ok_or_else(|| say::rule::needs_words().to_owned())?;
        match rule.is_too_long() {
            true => Err(say::rule::too_long(LONGEST_RULE, rule.length())),
            false => Ok(rule),
        }
    }
}
