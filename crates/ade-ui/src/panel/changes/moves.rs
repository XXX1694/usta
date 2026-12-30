use ade_core::{AgentStatus, TaskSession};
use gpui_kit::{App, Pixels, Window, point};

use super::next::{Foot, Next};
use super::road::Road;
use super::{ReviewState, Stands};
use crate::cockpit::{GitView, PanelTab};
use crate::motion::now;
use crate::panel::Panel;

impl ReviewState {
    pub(super) fn stands_still(&mut self) {
        self.road.is_new_here();
        self.unfolds.is_new_here();
        self.presses.is_new_here();
        self.words.is_new_here();
        self.dots.is_new_here();
        self.stood = None;
        self.parting = None;
        self.opening = None;
        self.glides.stands_still();
    }

    fn moves(&self, cx: &App) -> bool {
        self.road.passage(cx).passed.is_some()
            || self.unfolds.moves(cx)
            || self.presses.moves(cx)
            || self.words.moves(cx)
            || self.dots.moves(cx)
            || self.is_parting()
            || self.glides.moves(cx)
    }

    fn is_parting(&self) -> bool {
        self.parting.as_ref().is_some_and(|it| it.has_begun())
    }
}

fn is_at_rest(session: &TaskSession) -> bool {
    !matches!(
        session.agent_status,
        AgentStatus::Working | AgentStatus::NeedsYou
    )
}

impl Panel {
    fn commits_too_early(&self, session: &TaskSession, cx: &App) -> bool {
        let is_written = self.commit_message(cx).is_some();
        !is_at_rest(session) && !is_written && !self.is_answering(session.id, cx)
    }

    pub(super) fn what_it_says(
        &mut self,
        session: &TaskSession,
        view: &GitView,
        cx: &App,
    ) -> Stands {
        let (id, at) = (session.id, now(cx));
        let foot = self.foot_of(session, view, cx);
        let answered = self.foot_while_it_answers(id, foot.clone(), cx);
        let answered = Foot {
            next: answered
                .next
                .filter(|next| *next != Next::Commit || !self.commits_too_early(session, cx)),
            ..answered
        };
        let waits = self.is_on_its_way_to_main(id, cx);
        let road = Road::of(view, &foot);
        let road = road.map(|road| if waits { road.before_its_end() } else { road });
        let has_words = self.has_words_in_the_foot(id, view, &answered, cx);
        let has_dots = self.has_dots_in_the_foot(view, &answered, cx);
        let review = &mut self.review;
        if let Some(road) = &road {
            let is_another = review.road.is_another(id, road);
            review.road.comes_to(id, road.clone(), at);
            if is_another {
                review.page.set_offset(point(Pixels::ZERO, Pixels::ZERO));
            }
        }
        review.unfolds.turns(id, is_at_rest(session), at);
        if !review.presses.was_open(id) {
            review.dots.is_new_here();
        }
        review.presses.turns(id, answered.next.is_some(), at);
        review.words.turns(id, has_words, at);
        review.dots.turns(id, has_dots, at);
        if !view.files.is_empty() {
            self.review.opening = Some(self.opening_over(session, view, &foot, cx));
        } else if !self.fades(cx) {
            self.review.opening = None;
        }
        Stands {
            foot,
            answered,
            road,
        }
    }

    pub(in crate::panel) fn goes_on_moving(&self, window: &Window, cx: &App) {
        if self.review.moves(cx) {
            window.request_animation_frame();
        }
    }

    pub(in crate::panel) fn rests_when_nobody_looks(&mut self, cx: &App) {
        let cockpit = self.cockpit.read(cx);
        if !cockpit.panel_shown() || cockpit.panel_tab() != PanelTab::Changes {
            self.review.stands_still();
        }
        if !cockpit.panel_shown() {
            self.turned.forgets();
        }
    }
}
