use std::collections::HashMap;
use std::time::Instant;

use ade_core::SessionId;
use ade_core::forge::PrState;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FontWeight, Hsla};

use super::next::{Foot, Next};
use crate::cockpit::{Cockpit, PanelTab};
use crate::forge::PrStep;
use crate::motion::now;
use crate::panel::Panel;
use crate::tokens::ease_out;
use crate::tokens::motion::BASE;
use crate::turning::{Answer, Deed, Inks, Stage, Turn, Word};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Merge,
    MergePr,
    Publish,
    Commit,
    Get,
}

struct Acting {
    act: Act,
    deed: Deed,
    ground: Hsla,
    answer: Answer,
    message: Option<String>,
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
    pub(super) rests: Option<&'static str>,
}

fn ground_at(turn: Turn, pressed: Hsla, rests: Hsla) -> Hsla {
    let turned = ease_out(turn.passed.as_secs_f32() / BASE.as_secs_f32());
    match turn.to {
        Stage::Does => pressed.opacity(pressed.a * (1.0 - turned)),
        Stage::Did => pressed.opacity(0.0),
        Stage::Rests => rests.opacity(rests.a * turned),
    }
}

fn is_going(cockpit: &Cockpit, session: SessionId, own: &Acting) -> bool {
    match own.act {
        Act::MergePr => cockpit.pr_deed(session).is_some(),
        _ => cockpit.git_busy(session),
    }
}

fn is_merged(cockpit: &Cockpit, session: SessionId) -> bool {
    let seen = cockpit.pr_of(session).and_then(|known| known.seen.as_ref());
    seen.is_some_and(|pr| pr.state == PrState::Merged)
}

impl Panel {
    pub(super) fn foot_while_it_answers(&self, session: SessionId, foot: Foot, cx: &App) -> Foot {
        let own = self.review.answers.acting.get(&session);
        let Some(own) = own else {
            return foot;
        };
        let is_turning_back = own.answer.turn(now(cx)).to == Stage::Rests;
        let is_done = match own.act {
            Act::MergePr => !self.is_merging_the_pr(session, cx),
            _ => is_turning_back,
        };
        if is_done {
            return foot;
        }
        if own.act == Act::MergePr {
            return Foot {
                next: Some(Next::Pr(PrStep::Merge { rests: false })),
                ..foot
            };
        }
        let next = match own.act {
            Act::Merge | Act::MergePr => Next::Merge,
            Act::Publish if own.deed == Deed::OPEN_PR => Next::OpenPr,
            Act::Publish => Next::Push,
            Act::Commit => Next::Commit,
            Act::Get => Next::Get,
        };
        Foot {
            next: Some(next),
            pr: None,
            ..foot
        }
    }

    pub(super) fn commits_as(&mut self, session: SessionId, message: String) {
        if let Some(own) = self.review.answers.acting.get_mut(&session) {
            own.message = Some(message);
        }
    }

    pub(super) fn is_answering(&self, session: SessionId, cx: &App) -> bool {
        let own = self.review.answers.acting.get(&session);
        own.is_some_and(|own| own.answer.turn(now(cx)).to != Stage::Rests)
    }

    pub(super) fn is_committing(&self, session: SessionId, cx: &App) -> bool {
        let own = self.review.answers.acting.get(&session);
        let own = own.filter(|own| own.act == Act::Commit);
        own.is_some_and(|own| own.answer.turn(now(cx)).to == Stage::Does)
    }

    pub(super) fn message_on_its_way(&self, session: SessionId, cx: &App) -> Option<String> {
        let was_taken = !self.review.committing.contains_key(&session);
        let is_on_its_way = was_taken && self.is_committing(session, cx);
        let own = self.review.answers.acting.get(&session);
        own.filter(|_| is_on_its_way)?.message.clone()
    }

    pub(super) fn committed_at(&self, session: SessionId, now: Instant) -> Option<Instant> {
        let own = self.review.answers.acting.get(&session);
        let Some(own) = own.filter(|own| own.act == Act::Commit) else {
            return Some(now);
        };
        match own.answer.is_open() {
            true => None,
            false => Some(own.answer.did_at().map_or(now, |at| at.max(now))),
        }
    }

    pub(super) fn is_on_its_way_to_main(&self, session: SessionId, cx: &App) -> bool {
        let own = self.review.answers.acting.get(&session);
        let own = own.filter(|own| own.act == Act::MergePr);
        own.is_some_and(|own| own.answer.turn(now(cx)).to == Stage::Does)
    }

    pub(super) fn is_merging_the_pr(&self, session: SessionId, cx: &App) -> bool {
        let own = self.review.answers.acting.get(&session);
        let own = own.filter(|own| own.act == Act::MergePr);
        own.is_some_and(|own| own.answer.is_open() || own.answer.turn(now(cx)).to != Stage::Rests)
    }

    pub(super) fn answering(&self, session: SessionId, shown: Shown, cx: &App) -> Button {
        let Shown {
            act,
            deed,
            button,
            ink,
            ground,
            rests,
        } = shown;
        let own = self.review.answers.acting.get(&session);
        let own = own.map(|own| (own, own.answer.turn(now(cx))));
        let own = own.filter(|(own, turn)| own.act == act || turn.to == Stage::Rests);
        let turn = own.map_or(Turn::RESTS, |(_, turn)| turn);
        let next = rests.unwrap_or_else(|| deed.word(Stage::Rests));
        let deed = own.map_or(deed, |(own, _)| own.deed);
        let theme = cx.theme();
        let inks = Inks {
            rests: ink,
            does: theme.muted_foreground,
            did: theme.foreground,
        };
        let word = Word::new(deed, turn, inks).and_then(next);
        let button = button.accessibility_label(word.said()).child(word);
        let answers = turn.to != Stage::Rests || turn.moves() && !cx.reduce_motion();
        let Some((own, _)) = own.filter(|_| answers) else {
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
                    message: None,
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
            .filter(|(session, own)| own.answer.is_open() && !is_going(cockpit, **session, own))
            .map(|(session, own)| {
                if own.act == Act::MergePr {
                    return (*session, is_merged(cockpit, *session), None);
                }
                let note = cockpit.git_note(*session);
                let went_well = note.is_some_and(|note| note.is_done);
                let is_seen = Some(*session) == open_session;
                let told = note.filter(|_| went_well && is_seen);
                let said = told.filter(|note| !note.says_more);
                (*session, went_well, said.map(|note| note.text.clone()))
            })
            .collect();
        for (session, went_well, said) in ended {
            if !went_well && self.is_merging_the_pr(session, cx) {
                self.review.answers.acting.remove(&session);
                cx.notify();
                continue;
            }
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
