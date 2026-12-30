use ade_bridge::readiness::CliVersion;
use ade_core::{AgentKind, Cause, SessionId, enclosed};
use ade_words as say;
use gpui_kit::{App, Context, Entity};

use super::link::ESCAPE;
use super::{Cockpit, Trouble, is_announced};
use crate::terminal::TerminalView;
use crate::tokens::waits;
use crate::trouble::GO_ON;

const ENTER: &str = "\r";
const SENDS_NOW: &str = "\u{18}\u{13}";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Submits {
    AsUsual,
    AtOnce,
}

impl Submits {
    fn keys(self) -> &'static str {
        match self {
            Self::AsUsual => ENTER,
            Self::AtOnce => SENDS_NOW,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtOnce {
    AsUsual,
    InThisTurn,
    StopsFirst,
}

impl Cockpit {
    pub fn send_prompt(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        self.selected
            .is_some_and(|session| self.send_prompt_to(session, text, cx))
    }

    pub fn send_prompt_to(
        &mut self,
        session: SessionId,
        text: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        self.send_with(session, text, Submits::AsUsual, cx)
    }

    pub fn reads_at_once(&self, session: SessionId, text: &str, cx: &App) -> AtOnce {
        if !self.can_interrupt(session, cx) || !is_announced(text) {
            return AtOnce::AsUsual;
        }
        if self.stands_in(session) {
            return AtOnce::InThisTurn;
        }
        let version = self.terminals.read(cx).claude_version();
        let knows_the_key = version.is_some_and(|version| version >= CliVersion::SENDS_NOW);
        let is_claude = self
            .state
            .session(session)
            .is_some_and(|session| session.agent == AgentKind::Claude);
        match is_claude && knows_the_key {
            true => AtOnce::InThisTurn,
            false => AtOnce::StopsFirst,
        }
    }

    pub fn is_being_asked(&mut self, session: SessionId, cx: &mut Context<Self>) -> bool {
        self.send_block_for(session, cx).is_some() || self.finds_a_choice(session, cx)
    }

    pub fn is_being_typed_to(&self, session: SessionId) -> bool {
        self.links.typed.contains_key(&session)
    }

    fn begins_to_type(&mut self, session: SessionId) {
        *self.links.typed.entry(session).or_default() += 1;
    }

    fn has_typed(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if let Some(open) = self.links.typed.get_mut(&session) {
            *open -= 1;
            if *open == 0 {
                self.links.typed.remove(&session);
                cx.notify();
            }
        }
    }

    fn has_typed_once_it_is_heard(&self, session: SessionId, cx: &Context<Self>) {
        let pause = cx.background_executor().timer(waits::QUEUE_SETTLES);
        cx.spawn(async move |this, cx| {
            pause.await;
            this.update(cx, |this, cx| this.has_typed(session, cx)).ok();
        })
        .detach();
    }

    pub fn send_into_the_turn(
        &mut self,
        session: SessionId,
        text: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        self.send_with(session, text, Submits::AtOnce, cx)
    }

    fn send_with(
        &mut self,
        session: SessionId,
        text: &str,
        submits: Submits,
        cx: &mut Context<Self>,
    ) -> bool {
        let text = text.trim();
        let ready = !text.is_empty() && self.send_block_for(session, cx).is_none();
        if ready && self.stand_in_hears(session, text) {
            return true;
        }
        if ready && self.has_a_guest(session) {
            return self.says_to_the_guest(session, text);
        }
        let view = ready
            .then(|| self.terminals.read(cx).running_agent(session, cx))
            .flatten();
        let Some(view) = view else {
            return false;
        };
        let text = text.to_owned();
        if self.may_show_a_menu(session) {
            view.update(cx, |view, cx| view.type_text(ESCAPE, cx));
            self.begins_to_type(session);
            let pause = cx.background_executor().timer(waits::AGENT_MENU_CLOSES);
            cx.spawn(async move |this, cx| {
                pause.await;
                this.update(cx, |this, cx| {
                    this.paste_if_free(session, view, text, submits, cx);
                    this.has_typed(session, cx);
                })
                .ok();
            })
            .detach();
            return true;
        }
        if self.finds_a_choice(session, cx) {
            return false;
        }
        self.paste(session, view, text, submits, cx);
        true
    }

    fn paste_if_free(
        &mut self,
        session: SessionId,
        view: Entity<TerminalView>,
        text: String,
        submits: Submits,
        cx: &mut Context<Self>,
    ) {
        if !self.finds_a_choice(session, cx) && self.send_block_for(session, cx).is_none() {
            return self.paste(session, view, text, submits, cx);
        }
        self.report(
            Trouble::new(
                format!("unsent-{session}"),
                say::cockpit::message_was_not_sent(),
                say::cockpit::claude_code_asks_something(),
            ),
            cx,
        );
        if text != GO_ON {
            self.offer_draft(session, text, cx);
        }
    }

    fn may_show_a_menu(&self, id: SessionId) -> bool {
        self.state
            .session(id)
            .and_then(|session| session.trouble.as_ref())
            .is_some_and(|trouble| matches!(trouble.cause, Cause::Limit(_)))
    }

    fn paste(
        &mut self,
        session: SessionId,
        view: Entity<TerminalView>,
        text: String,
        submits: Submits,
        cx: &mut Context<Self>,
    ) {
        let whole = match enclosed::ends_in_a_mention(&text) {
            true => format!("{text} "),
            false => text.clone(),
        };
        self.begins_to_type(session);
        let clears = self.clears_what_was_given_back(session);
        view.update(cx, |view, cx| {
            if let Some(clears) = clears {
                view.type_text(&clears, cx);
            }
            view.paste_text(&whole, cx);
        });
        let pause = cx.background_executor().timer(waits::PASTE_SETTLES);
        cx.spawn(async move |this, cx| {
            pause.await;
            this.update(cx, |this, cx| {
                this.submit_pasted(session, view, &text, submits, cx)
            })
            .ok();
        })
        .detach();
    }

    fn submit_pasted(
        &mut self,
        session: SessionId,
        view: Entity<TerminalView>,
        text: &str,
        submits: Submits,
        cx: &mut Context<Self>,
    ) {
        let same_agent = self.terminals.read(cx).running_agent(session, cx).as_ref() == Some(&view);
        let is_free =
            self.send_block_for(session, cx).is_none() && !self.finds_a_choice(session, cx);
        if same_agent && is_free {
            let still_works = self
                .state
                .session(session)
                .is_some_and(|session| session.main_agent_works());
            let keys = match still_works {
                true => submits.keys(),
                false => ENTER,
            };
            view.update(cx, |view, cx| view.type_text(keys, cx));
            self.expect_an_answer(session, text, cx);
            match submits {
                Submits::AtOnce if !still_works => self.has_typed_once_it_is_heard(session, cx),
                _ => self.has_typed(session, cx),
            }
        } else {
            self.has_typed(session, cx);
            self.report(
                Trouble::new(
                    format!("unsent-{session}"),
                    say::cockpit::message_was_not_sent(),
                    say::cockpit::agent_started_asking_something(),
                ),
                cx,
            );
        }
    }
}
