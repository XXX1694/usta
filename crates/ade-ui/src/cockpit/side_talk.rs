use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{AgentKind, BusEvent, BusRecv, SessionId};
use gpui_kit::{App, Context, Entity, Task};

use super::link::ESCAPE;
use super::{Cockpit, SendBlock};
use crate::terminal::TerminalView;
use crate::tokens::waits;

const ASKS: &str = "/btw";
const BEGINS: &str = "/btw ";
const PUTS_AWAY: &str = " ";
const PUTS_A_DRAFT_BY: &str = "\u{13}";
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
    is_sent: bool,
    goes_on: Option<Task<()>>,
}

impl SideTalk {
    fn way_out(&self) -> &'static str {
        match self.is_sent {
            true => PUTS_AWAY,
            false => CLEARS_THE_LINE,
        }
    }
}

enum Stroke {
    Types(&'static str),
    Pastes(Arc<str>),
    Sends,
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

    fn unanswered(&mut self, session: SessionId) -> Option<&mut SideQuestion> {
        let last = self.0.get_mut(&session)?.asked.last_mut()?;
        (last.answered == Answered::NotYet).then_some(last)
    }

    fn way_out(&self, session: SessionId) -> &'static str {
        self.0.get(&session).map_or(PUTS_AWAY, SideTalk::way_out)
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

    pub fn two_drafts_wait(&self, session: SessionId, cx: &App) -> bool {
        let view = self.terminals.read(cx).running_agent(session, cx);
        view.is_some_and(|view| {
            let view = view.read(cx);
            view.has_put_a_draft_by() && view.holds_a_draft()
        })
    }

    pub fn ask_beside(
        &mut self,
        session: SessionId,
        question: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let question: Arc<str> = in_a_line(question).into();
        if question.is_empty() || self.why_not_beside(session, cx).is_some() {
            return false;
        }
        let is_played = self.stand_in_hears(session, &format!("{BEGINS}{question}"));
        let view = self.terminals.read(cx).running_agent(session, cx);
        let goes_on = match (is_played, view) {
            (true, _) => self.waits_for_an_answer_beside(session, None, cx),
            (false, Some(view)) if !self.finds_a_choice(session, cx) => {
                if self.two_drafts_wait(session, cx) {
                    return false;
                }
                let strokes = Self::strokes_of(&question, view.read(cx).holds_a_draft());
                self.waits_for_an_answer_beside(session, Some((view, strokes)), cx)
            }
            _ => return false,
        };
        let talk = self.side_talks.0.entry(session).or_default();
        talk.asked.push(SideQuestion {
            question,
            answered: Answered::NotYet,
        });
        let over = talk.asked.len().saturating_sub(MOST_KEPT);
        talk.asked.drain(..over);
        talk.is_sent = is_played;
        talk.goes_on = Some(goes_on);
        cx.notify();
        true
    }

    fn strokes_of(question: &Arc<str>, over_a_draft: bool) -> Vec<Stroke> {
        let puts_by = over_a_draft.then_some(Stroke::Types(PUTS_A_DRAFT_BY));
        let asks = [
            Stroke::Types(BEGINS),
            Stroke::Pastes(Arc::clone(question)),
            Stroke::Sends,
        ];
        puts_by.into_iter().chain(asks).collect()
    }

    fn waits_for_an_answer_beside(
        &self,
        session: SessionId,
        typed: Option<(Entity<TerminalView>, Vec<Stroke>)>,
        cx: &Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |this, cx| {
            if let Some((view, strokes)) = &typed {
                for stroke in strokes {
                    let is_struck =
                        this.update(cx, |this, cx| this.strikes(session, view, stroke, cx));
                    if !is_struck.unwrap_or(false) {
                        this.update(cx, |this, cx| this.nobody_answers(session, cx))
                            .ok();
                        return;
                    }
                    cx.background_executor().timer(waits::PASTE_LANDS).await;
                }
            }
            cx.background_executor().timer(waits::ANSWER_BESIDE).await;
            this.update(cx, |this, cx| this.nobody_answers(session, cx))
                .ok();
        })
    }

    fn strikes(
        &mut self,
        session: SessionId,
        view: &Entity<TerminalView>,
        stroke: &Stroke,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.may_type_beside(session, view, cx) {
            return false;
        }
        view.update(cx, |view, cx| match stroke {
            Stroke::Types(keys) => view.type_text(keys, cx),
            Stroke::Pastes(text) => view.paste_text(text, cx),
            Stroke::Sends => view.type_text("\r", cx),
        });
        if let (Stroke::Sends, Some(talk)) = (stroke, self.side_talks.0.get_mut(&session)) {
            talk.is_sent = true;
        }
        true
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
        if let Some(last) = self.side_talks.unanswered(session) {
            last.answered = Answered::Never;
        }
        let way_out = self.side_talks.way_out(session);
        view.update(cx, |view, cx| view.type_text(way_out, cx));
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
        if let Some(last) = self.side_talks.unanswered(session) {
            last.answered = Answered::Never;
        }
        self.puts_the_answer_away(session, cx);
    }

    pub(super) fn hear_what_is_beside(&mut self, batch: &[BusRecv], cx: &mut Context<Self>) {
        for message in batch {
            let BusRecv::Event(BusEvent::Whisper(session, said)) = message else {
                continue;
            };
            if let Some(last) = self.side_talks.unanswered(*session) {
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
        let way_out = self.side_talks.way_out(session);
        let puts_away = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(waits::ANSWER_IS_DRAWN).await;
                let is_over = this.update(cx, |this, cx| {
                    let is_free = this.may_type_beside(session, &view, cx);
                    if is_free {
                        view.update(cx, |view, cx| view.type_text(way_out, cx));
                    }
                    is_free || !view.read(cx).is_running()
                });
                if is_over.unwrap_or(true) {
                    break;
                }
            }
            cx.background_executor().timer(waits::PASTE_LANDS).await;
            this.update(cx, |this, cx| this.lets_the_line_go(session, cx))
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
