use ade_core::{AgentStatus, Evidence, SessionId, TaskSession, Tone};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, TestSupportExt, div};

use super::footer::quiet;
use super::index::index;
use super::next::{Foot, Next};
use super::passing::Passage;
use super::road::Road;
use super::top::{
    Heading, heading, height_of_the_proof, height_over_the_heading, over_the_heading, proof,
};
use crate::cockpit::GitView;
use crate::evidence::parted;
use crate::ids;
use crate::motion::Edge;
use crate::panel::Panel;
use crate::theme::layout;
use crate::tokens::{road, size, space};

#[derive(Clone)]
pub(super) struct Opening {
    road: Option<Road>,
    words: String,
    seen: Option<String>,
    evidence: Option<Evidence>,
    edge: Edge,
}

fn was_cut_short(session: &TaskSession) -> bool {
    let status = session.agent_status;
    let is_in_trouble = session.trouble.is_some() && status != AgentStatus::Working;
    status == AgentStatus::Failed || is_in_trouble || session.was_interrupted()
}

fn heading_of(
    foot: &Foot,
    evidence: Option<Evidence>,
    was_cut_short: bool,
) -> (String, Option<Evidence>) {
    let is_ready = foot.next == Some(Next::Commit);
    match evidence {
        _ if !is_ready => (foot.line.clone(), evidence),
        other if was_cut_short => (say::road::unfinished().to_owned(), other),
        Some(it) if it.tone == Tone::Failed => {
            let (words, rest) = parted(&it.line);
            (words, rest.map(|line| Evidence { line, ..it }))
        }
        other => (say::road::ready().to_owned(), other),
    }
}

impl Opening {
    fn whole(&self) -> Pixels {
        let seen = self.seen.as_ref();
        height_over_the_heading(self.road.as_ref())
            + road::HEADING
            + seen.map_or(Pixels::ZERO, |_| road::UNDER_THE_HEADING + size::META_LINE)
            + height_of_the_proof(self.evidence.as_ref())
            + road::FOOT
    }

    pub(super) fn height(&self) -> Pixels {
        self.whole() * self.edge.opened
    }

    pub(super) fn drawn(&self, passage: &Passage<'_, Road>, cx: &App) -> AnyElement {
        let words = Heading {
            id: ids::CHANGES_REVIEW.into(),
            told: self.words.clone(),
            words: self.words.clone(),
            is_the_end: false,
            figures: None,
        };
        let seen = self.seen.clone().map(|seen| {
            quiet(seen, cx)
                .h(size::META_LINE + road::UNDER_THE_HEADING)
                .pt(road::UNDER_THE_HEADING)
        });
        let body = v_flex()
            .w_full()
            .pt(road::TOP)
            .opacity(self.edge.words)
            .children(over_the_heading(self.road.as_ref(), passage, cx))
            .child(heading(words, passage, cx).h(road::HEADING))
            .children(seen)
            .children(self.evidence.clone().map(|it| proof(it, cx)));
        div()
            .id(ids::CHANGES_OPENING)
            .flex_none()
            .w_full()
            .h(self.height())
            .overflow_hidden()
            .px(space::S5)
            .child(body)
            .test_support()
            .into_any_element()
    }
}

impl Panel {
    pub(super) fn height_of_the_opening(&self) -> Pixels {
        let opening = self.review.opening.as_ref();
        opening.map_or(Pixels::ZERO, Opening::height)
    }

    pub(super) fn height_over_the_files(&self) -> Pixels {
        let over = self.height_of_the_opening() + self.height_of_the_index();
        match over > Pixels::ZERO {
            true => over + layout::HAIRLINE,
            false => over,
        }
    }

    pub(super) fn over_the_files(
        &self,
        session: SessionId,
        view: &GitView,
        cx: &Context<Self>,
    ) -> AnyElement {
        let contents = self.review.shelf.contents();
        let passage = self.review.road.passage(cx);
        let opening = self.review.opening.as_ref();
        v_flex()
            .w_full()
            .h(self.height_over_the_files())
            .overflow_hidden()
            .when(self.height_over_the_files() > Pixels::ZERO, |over| {
                over.border_b_1().border_color(cx.theme().border)
            })
            .children(opening.map(|opening| opening.drawn(&passage, cx)))
            .children(index(self, session, view, contents, cx))
            .into_any_element()
    }

    pub(super) fn opening_over(
        &self,
        session: &TaskSession,
        view: &GitView,
        foot: &Foot,
        cx: &App,
    ) -> Opening {
        let seen = self.viewed_files();
        let evidence = self.cockpit.read(cx).evidence_over_the_files(session);
        let (words, evidence) = heading_of(foot, evidence, was_cut_short(session));
        Opening {
            road: Road::of(view, foot),
            words,
            seen: (seen > 0).then(|| say::panel::viewed_of(seen, view.files.len())),
            evidence,
            edge: self.review.unfolds.edge(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{Cause, SessionChange, Trouble};
    use ade_words::{Told, Tongue, here};

    use super::*;

    #[test]
    fn it_is_ready_unless_something_failed() {
        let _english = here(Tongue::English);
        let foot = Foot::does("4 files", Next::Commit, Vec::new());
        let told = |tone, line: &str| {
            let line = line.to_owned();
            heading_of(&foot, Some(Evidence { tone, line }), false)
        };
        let (words, proof) = told(Tone::Proven, "Tests passed. Nothing changed since.");
        assert_eq!(words, "Ready to commit");
        assert!(proof.is_some());
        let (words, proof) = told(Tone::Failed, "Tests failed. The rest was not run.");
        assert_eq!(words, "Tests failed", "nothing is ready");
        assert_eq!(proof.unwrap().line, "The rest was not run.");
        assert_eq!(told(Tone::Failed, "Tests failed.").1, None);
        let clash = Foot::does("1 file conflicts", Next::SeeConflicts, Vec::new());
        assert_eq!(heading_of(&clash, None, true).0, "1 file conflicts");
    }

    #[test]
    fn a_change_that_was_cut_short_is_not_ready() {
        let _english = here(Tongue::English);
        let foot = Foot::does("1 file", Next::Commit, Vec::new());
        let session = || TaskSession::new("Rename the tea", "Rename it", "/work/harbor");
        let mut cut = session().with_agent_status(AgentStatus::Failed);
        cut.trouble = Some(Trouble::new(Cause::Cut).cutting_short(true));
        let mut stopped = session();
        stopped.does(Told::Interrupted);
        let mut done = session().with_agent_status(AgentStatus::ReadyForReview);
        done.does(Told::Finished);
        let let_go = SessionChange::LetGo.on(&done).unwrap();
        for (session, words) in [
            (cut, "Change not finished"),
            (stopped, "Change not finished"),
            (done, "Ready to commit"),
            (let_go, "Ready to commit"),
        ] {
            let was_cut = was_cut_short(&session);
            assert_eq!(heading_of(&foot, None, was_cut).0, words);
        }
    }
}
