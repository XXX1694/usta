use std::collections::HashMap;

use ade_core::SessionId;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FontWeight, Hsla};

use super::next::{Foot, Next};
use crate::cockpit::{Cockpit, PanelTab};
use crate::motion::now;
use crate::panel::Panel;
use crate::tokens::ease_out;
use crate::tokens::motion::BASE;
use crate::turning::{Answer, Deed, Inks, Stage, Turn, Word};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Merge,
    Publish,
    Commit,
    Get,
}

struct Acting {
    act: Act,
    deed: Deed,
    ground: Hsla,
    answer: Answer,
}

#[derive(Default)]
pub(super) struct Answers {
    acting: HashMap<SessionId, Acting>,
    said: HashMap<SessionId, String>,
}

impl Answers {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.acting.remove(&session);
        self.said.remove(&session);
    }

    pub(super) fn has_said(&self, session: SessionId, note: &str) -> bool {
        self.said.get(&session).is_some_and(|said| said == note)
    }
}

pub(super) struct Shown {
    pub(super) act: Act,
    pub(super) deed: Deed,
    pub(super) button: Button,
    pub(super) ink: Hsla,
    pub(super) ground: Hsla,
}

fn ground_at(turn: Turn, pressed: Hsla, rests: Hsla) -> Hsla {
    let turned = ease_out(turn.passed.as_secs_f32() / BASE.as_secs_f32());
    match turn.to {
        Stage::Does => pressed.opacity(pressed.a * (1.0 - turned)),
        Stage::Did => pressed.opacity(0.0),
        Stage::Rests => rests.opacity(rests.a * turned),
    }
}

impl Panel {
    pub(super) fn foot_while_it_answers(&self, session: SessionId, foot: Foot) -> Foot {
        let own = self.review.answers.acting.get(&session);
        let Some(own) = own else {
            return foot;
        };
        let next = match own.act {
            Act::Merge => Next::Merge,
            Act::Publish if own.deed == Deed::OPEN_PR => Next::OpenPr,
            Act::Publish => Next::Push,
            Act::Commit => Next::Commit,
            Act::Get => Next::Get,
        };
        Foot {
            next: Some(next),
            others: Vec::new(),
            pr: None,
            ..foot
        }
    }

    pub(super) fn answering(&self, session: SessionId, shown: Shown, cx: &App) -> Button {
        let Shown {
            act,
            deed,
            button,
            ink,
            ground,
        } = shown;
        let own = self.review.answers.acting.get(&session);
        let own = own.filter(|own| own.act == act);
        let turn = own.map_or(Turn::RESTS, |own| own.answer.turn(now(cx)));
        let deed = own.map_or(deed, |own| own.deed);
        let theme = cx.theme();
        let inks = Inks {
            rests: ink,
            does: theme.muted_foreground,
            did: theme.foreground,
        };
        let word = Word::new(deed, turn, inks);
        let button = button.accessibility_label(deed.word(turn.to)).child(word);
        let answers = turn.to != Stage::Rests || turn.moves() && !cx.reduce_motion();
        let Some(own) = own.filter(|_| answers) else {
            return button;
        };
        let ground = ground_at(turn, own.ground, ground);
        let look = ButtonCustomVariant::new(cx).foreground(ink);
        button
            .custom(look.hover(ground).active(ground))
            .font_weight(FontWeight::MEDIUM)
            .bg(ground)
    }

    pub(super) fn act_and_answer(
        &mut self,
        session: SessionId,
        (act, deed, ground): (Act, Deed, Hsla),
        does: impl FnOnce(&mut Cockpit, &mut Context<Cockpit>) -> bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let started = self.cockpit.update(cx, does);
        if started {
            let answer = Answer::begins(now(cx));
            self.review.answers.forget(session);
            self.review.answers.acting.insert(
                session,
                Acting {
                    act,
                    deed,
                    ground,
                    answer,
                },
            );
            cx.notify();
        }
        started
    }

    pub(in crate::panel) fn follow_the_acts(&mut self, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let is_open = cockpit.panel_shown() && cockpit.panel_tab() == PanelTab::Changes;
        let open_session = cockpit.panel_session_in_sight().filter(|_| is_open);
        let open = self.review.answers.acting.iter();
        let ended: Vec<(SessionId, bool, Option<String>)> = open
            .filter(|(session, own)| own.answer.is_open() && !cockpit.git_busy(**session))
            .map(|(session, _)| {
                let note = cockpit.git_note(*session);
                let went_well = note.is_some_and(|note| note.is_done);
                let is_seen = Some(*session) == open_session;
                let told = note.filter(|_| went_well && is_seen);
                let said = told.filter(|note| !note.says_more);
                (*session, went_well, said.map(|note| note.text.clone()))
            })
            .collect();
        for (session, went_well, said) in ended {
            self.review
                .answers
                .said
                .extend(said.map(|said| (session, said)));
            if let Some(own) = self.review.answers.acting.get_mut(&session) {
                own.answer.ends(went_well, now(cx));
                self.turn_on_time(session, cx);
            }
        }
    }

    fn turn_on_time(&mut self, session: SessionId, cx: &mut Context<Self>) {
        cx.notify();
        let own = self.review.answers.acting.get(&session);
        let Some(answer) = own.map(|own| own.answer) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            loop {
                let next = this.update(cx, |this, cx| {
                    let now = now(cx);
                    let own = this.review.answers.acting.get(&session);
                    let is_mine = own.is_some_and(|own| own.answer == answer);
                    if is_mine && answer.is_over(now) {
                        this.review.answers.acting.remove(&session);
                    }
                    cx.notify();
                    answer.turns_again_in(now).filter(|_| is_mine)
                });
                let Ok(Some(wait)) = next else {
                    return;
                };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
    }
}
