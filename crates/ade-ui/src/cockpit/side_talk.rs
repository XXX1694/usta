use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{AgentKind, BusEvent, BusRecv, SessionId};
use gpui_kit::{App, Context, Entity, Task};

use super::link::ESCAPE;
use super::{Cockpit, SendBlock};
use crate::terminal::TerminalView;
use crate::tokens::waits;

const ASKS: &str = "/btw";
const PUTS_AWAY: &str = " ";
const CLEARS_THE_LINE: &str = "\u{15}";
const LONGEST: usize = 2_000;
const MOST_KEPT: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answered {
    NotYet,
    Said(Arc<str>),
    Never,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideQuestion {
    pub question: Arc<str>,
    pub answered: Answered,
}

#[derive(Default)]
struct SideTalk {
    asked: Vec<SideQuestion>,
    goes_on: Option<Task<()>>,
}

#[derive(Default)]
pub(super) struct SideTalks(HashMap<SessionId, SideTalk>);

impl SideTalks {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.0.remove(&session);
    }

    fn holds_the_line(&self, session: SessionId) -> bool {
        let talk = self.0.get(&session);
        talk.is_some_and(|talk| talk.goes_on.is_some())
    }

    fn last(&mut self, session: SessionId) -> Option<&mut SideQuestion> {
        self.0.get_mut(&session)?.asked.last_mut()
    }
}

pub fn question_beside(text: &str) -> Option<String> {
    let rest = text.trim().strip_prefix(ASKS)?;
    let is_a_command = rest.is_empty() || rest.starts_with(char::is_whitespace);
    is_a_command.then(|| in_a_line(rest))
}

fn in_a_line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").chars().take(LONGEST).collect()
}

impl Cockpit {
    pub fn asked_beside(&self, session: SessionId) -> &[SideQuestion] {
        let talk = self.side_talks.0.get(&session);
        talk.map_or(&[], |talk| &talk.asked)
    }

    pub(super) fn is_asked_beside(&self, session: SessionId) -> bool {
        self.side_talks.holds_the_line(session)
    }

    pub fn why_not_beside(&self, session: SessionId, cx: &App) -> Option<SendBlock> {
        let is_claude = self
            .state
            .session(session)
            .is_some_and(|known| known.agent == AgentKind::Claude);
        match is_claude {
            true => self.send_block_for(session, cx),
            false => Some(SendBlock::NotRunning),
        }
    }

    pub fn ask_beside(
        &mut self,
        session: SessionId,
        question: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let question = in_a_line(question);
        if question.is_empty() || self.why_not_beside(session, cx).is_some() {
            return false;
        }
        let line = format!("{ASKS} {question}");
        let is_played = self.stand_in_hears(session, &line);
        let view = self.terminals.read(cx).running_agent(session, cx);
        let goes_on = match (is_played, view) {
            (true, _) => self.waits_for_an_answer_beside(session, None, cx),
            (false, Some(view)) if !self.finds_a_choice(session, cx) => {
                view.update(cx, |view, cx| view.paste_text(&line, cx));
                self.waits_for_an_answer_beside(session, Some(view), cx)
            }
            _ => return false,
        };
        let talk = self.side_talks.0.entry(session).or_default();
        talk.asked.push(SideQuestion {
            question: question.into(),
            answered: Answered::NotYet,
        });
        let over = talk.asked.len().saturating_sub(MOST_KEPT);
        talk.asked.drain(..over);
        talk.goes_on = Some(goes_on);
        cx.notify();
        true
    }

    fn waits_for_an_answer_beside(
        &self,
        session: SessionId,
        view: Option<Entity<TerminalView>>,
        cx: &Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |this, cx| {
            if let Some(view) = &view {
                cx.background_executor().timer(waits::PASTE_LANDS).await;
                let is_typed = this.update(cx, |this, cx| {
                    let is_free = this.may_type_beside(session, view, cx);
                    if is_free {
                        view.update(cx, |view, cx| view.type_text("\r", cx));
                    }
                    is_free
                });
                if !is_typed.unwrap_or(false) {
                    this.update(cx, |this, cx| this.nobody_answers(session, cx))
                        .ok();
                    return;
                }
            }
            cx.background_executor().timer(waits::ANSWER_BESIDE).await;
            this.update(cx, |this, cx| this.nobody_answers(session, cx))
                .ok();
        })
    }

    pub(super) fn stops_behind_the_side_talk(
        &mut self,
        session: SessionId,
        view: &Entity<TerminalView>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.is_asked_beside(session) {
            return false;
        }
        if let Some(last) = self.side_talks.last(session)
            && last.answered == Answered::NotYet
        {
            last.answered = Answered::Never;
        }
        view.update(cx, |view, cx| view.type_text(PUTS_AWAY, cx));
        let view = view.clone();
        let stops = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(waits::PASTE_LANDS).await;
            this.update(cx, |this, cx| {
                view.update(cx, |view, cx| view.type_text(ESCAPE, cx));
                this.lets_the_line_go(session, cx);
            })
            .ok();
        });
        if let Some(talk) = self.side_talks.0.get_mut(&session) {
            talk.goes_on = Some(stops);
        }
        cx.notify();
        true
    }

    fn may_type_beside(
        &mut self,
        session: SessionId,
        view: &Entity<TerminalView>,
        cx: &mut Context<Self>,
    ) -> bool {
        let runs = self.terminals.read(cx).running_agent(session, cx).as_ref() == Some(view);
        runs && !self.has_open_card(session) && !self.asks_in_the_terminal(session)
    }

    fn nobody_answers(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(last) = self.side_talks.last(session)
            && last.answered == Answered::NotYet
        {
            last.answered = Answered::Never;
        }
        self.puts_the_answer_away(session, cx);
    }

    pub(super) fn hear_what_is_beside(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        for message in batch {
            let BusRecv::Event(BusEvent::Whisper(session, said)) = message else {
                continue;
            };
            let waits = self
                .side_talks
                .last(*session)
                .filter(|last| last.answered == Answered::NotYet);
            if let Some(last) = waits {
                last.answered = Answered::Said(said.text.as_str().into());
                self.puts_the_answer_away(*session, cx);
            }
        }
    }

    fn puts_the_answer_away(&mut self, session: SessionId, cx: &mut Context<Self>) {
        cx.notify();
        let view = self.terminals.read(cx).running_agent(session, cx);
        let Some(view) = view else {
            self.lets_the_line_go(session, cx);
            return;
        };
        let puts_away = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(waits::ANSWER_IS_DRAWN).await;
                let is_free = this.update(cx, |this, cx| {
                    let is_free = this.may_type_beside(session, &view, cx);
                    if is_free {
                        view.update(cx, |view, cx| view.type_text(PUTS_AWAY, cx));
                    }
                    is_free || !view.read(cx).is_running()
                });
                if is_free.unwrap_or(true) {
                    break;
                }
            }
            cx.background_executor().timer(waits::PASTE_LANDS).await;
            this.update(cx, |this, cx| {
                if this.may_type_beside(session, &view, cx) {
                    view.update(cx, |view, cx| view.type_text(CLEARS_THE_LINE, cx));
                }
                this.lets_the_line_go(session, cx);
            })
            .ok();
        });
        if let Some(talk) = self.side_talks.0.get_mut(&session) {
            talk.goes_on = Some(puts_away);
        }
    }

    fn lets_the_line_go(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(talk) = self.side_talks.0.get_mut(&session) {
            talk.goes_on = None;
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_beside_is_the_command_of_claude_code() {
        let asked = |text: &str| question_beside(text);
        assert_eq!(
            asked("/btw which\n file was it?").as_deref(),
            Some("which file was it?")
        );
        assert_eq!(asked(" /btw ").as_deref(), Some(""));
        assert_eq!(asked("/btween us"), None);
        assert_eq!(asked("say /btw"), None);
    }
}
