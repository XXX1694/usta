use ade_core::{Evidence, SessionId, TaskSession};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Pixels, SharedString, TestSupportExt, div};

use super::footer::quiet;
use super::index::index;
use super::next::Foot;
use super::passing::Passage;
use super::road::Road;
use super::top::{
    Heading, heading, heading_comes, height_of_the_proof, height_over_the_heading,
    over_the_heading, proof,
};
use crate::cockpit::GitView;
use crate::motion::Edge;
use crate::panel::Panel;
use crate::theme::layout;
use crate::tokens::{Type, road, size, space, width};
use crate::widgets::{inline_icon, plain};
use crate::{figures, ids};

#[derive(Clone)]
pub(super) struct Opening {
    session: SessionId,
    road: Option<Road>,
    line: String,
    branch: String,
    added: u32,
    removed: u32,
    seen: Option<String>,
    evidence: Option<Evidence>,
    edge: Edge,
}

pub(super) fn branch_of(label: String, cx: &App) -> impl IntoElement + use<> {
    h_flex()
        .id(ids::CHANGES_BRANCH)
        .flex_1()
        .min_w(width::BRANCH)
        .gap(space::S1)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(inline_icon(IconName::GitBranch).flex_none())
        .child(div().min_w_0().truncate().child(SharedString::from(label)))
        .test_support()
}

impl Opening {
    fn closed() -> Pixels {
        size::SUBBAR.px()
    }

    fn whole(&self) -> Pixels {
        height_over_the_heading(self.road.as_ref())
            + road::HEADING
            + road::UNDER_THE_HEADING
            + size::META_LINE
            + height_of_the_proof(self.evidence.as_ref())
            + road::FOOT
    }

    pub(super) fn height(&self) -> Pixels {
        let closed = Self::closed();
        closed + (self.whole() - closed) * self.edge.opened
    }

    fn figures(&self, cx: &App) -> Div {
        let id = ids::changed_figures(self.session);
        figures::stat(&id, self.added, self.removed, cx)
    }

    fn told(&self) -> SharedString {
        SharedString::from(self.line.clone())
    }

    fn one_line(&self, cx: &App) -> AnyElement {
        let line = div()
            .id(ids::CHANGES_REVIEW)
            .aria_label(self.told())
            .min_w_0()
            .truncate()
            .type_body()
            .child(plain(self.told()))
            .test_support();
        h_flex()
            .w_full()
            .h(Self::closed())
            .gap(space::S3)
            .child(line)
            .child(branch_of(self.branch.clone(), cx))
            .children(self.seen.clone().map(|seen| quiet(seen, cx).flex_none()))
            .child(self.figures(cx))
            .into_any_element()
    }

    fn in_full(&self, passage: &Passage<'_, Road>, cx: &App) -> AnyElement {
        let words = Heading {
            id: ids::CHANGES_REVIEW.into(),
            words: self.line.clone(),
            told: self.line.clone(),
            is_the_end: false,
            figures: Some(self.figures(cx)),
        };
        let under = h_flex()
            .w_full()
            .h(size::META_LINE)
            .gap(space::S3)
            .child(branch_of(self.branch.clone(), cx))
            .children(self.seen.clone().map(|seen| quiet(seen, cx).flex_none()));
        v_flex()
            .w_full()
            .pt(road::TOP)
            .children(over_the_heading(self.road.as_ref(), passage, cx))
            .child(heading(words, passage, cx).h(road::HEADING))
            .child(
                div()
                    .w_full()
                    .pt(road::UNDER_THE_HEADING)
                    .opacity(heading_comes(passage))
                    .child(under),
            )
            .children(self.evidence.clone().map(|it| proof(it, cx)))
            .into_any_element()
    }

    pub(super) fn drawn(&self, passage: &Passage<'_, Road>, cx: &App) -> AnyElement {
        let is_full = self.edge.opened > 0.0;
        let body = match is_full {
            true => self.in_full(passage, cx),
            false => self.one_line(cx),
        };
        let words = if is_full { self.edge.words } else { 1.0 };
        div()
            .id(ids::CHANGES_OPENING)
            .flex_none()
            .w_full()
            .h(self.height())
            .overflow_hidden()
            .px(space::S5)
            .child(div().w_full().opacity(words).child(body))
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
            .border_b_1()
            .border_color(cx.theme().border)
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
        let stat = view.stat();
        let seen = self.viewed_files();
        Opening {
            session: session.id,
            road: Road::of(view, foot),
            line: foot.line.clone(),
            branch: view.branch_label(),
            added: stat.added,
            removed: stat.removed,
            seen: (seen > 0).then(|| say::panel::viewed_of(seen, stat.files)),
            evidence: self.cockpit.read(cx).evidence_of(session),
            edge: self.review.unfolds.edge(cx),
        }
    }
}
