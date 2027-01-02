use ade_core::SessionId;
use ade_words as say;
use gpui_kit::base::{MotionReveal, TestTextExt as _};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Hsla, Pixels, SharedString, TestSupportExt, canvas, div, point,
};

use super::super::Entry;
use crate::cockpit::{Cockpit, HomeKey};
use crate::commits::{Flowing, flowing, trunk as trunk_line};
use crate::motion::Edge;
use crate::pill::{Says, pill};
use crate::signal::{Sign, changed};
use crate::tokens::{Type, home, space};
use crate::widgets::{as_many_as_fit, dot, mono, section_label};
use crate::{fill, ids, session_sign};

const PLACE: &str = "overview";

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Branch {
    pub(super) session: SessionId,
    pub(super) rank: usize,
    pub(super) name: SharedString,
    pub(super) base: Option<SharedString>,
    pub(super) changed: Option<SharedString>,
    pub(super) section: HomeKey,
    pub(super) sign: Sign,
    pub(super) goes: Option<Goes>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Goes {
    pub(super) edge: Edge,
    pub(super) has_landed: bool,
    pub(super) flowed: f32,
}

impl Branch {
    fn edge(&self) -> Edge {
        self.goes.map_or(Edge::WHOLE, |goes| goes.edge)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Trunk {
    pub(super) project: Option<SharedString>,
    pub(super) base: Option<SharedString>,
    pub(super) all: Vec<Branch>,
}

impl Trunk {
    fn base_of_all(&self) -> Option<SharedString> {
        let base = self.all.first()?.base.clone()?;
        let has_it = |branch: &Branch| branch.base.as_ref() == Some(&base);
        self.all.iter().all(has_it).then_some(base)
    }

    pub(super) fn leaves(&self) -> Option<Edge> {
        let edges = self.all.iter().map(|branch| Some(branch.goes?.edge));
        let edges = edges.collect::<Option<Vec<Edge>>>()?;
        let last = |one: &Edge, other: &Edge| one.opened.total_cmp(&other.opened);
        edges.into_iter().max_by(last)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Branches {
    pub(super) trunks: Vec<Trunk>,
    pub(super) more: usize,
    pub(super) more_wait: bool,
}

fn folded(id: ElementId, edge: Option<Edge>, gap: Pixels, body: Div) -> AnyElement {
    let Some(edge) = edge else {
        return body.into_any_element();
    };
    let body = MotionReveal::new(id, edge.opened, body.opacity(edge.words).into_any_element());
    let air = div().w_full().mt(-gap * (1. - edge.opened));
    air.child(body).into_any_element()
}

impl Branches {
    pub(super) fn has(&self, session: SessionId) -> bool {
        let mut all = self.trunks.iter().flat_map(|trunk| &trunk.all);
        all.any(|branch| branch.session == session)
    }

    pub(super) fn of(entries: &[Entry], cockpit: &Cockpit) -> Self {
        let mut trunks: Vec<Trunk> = Vec::new();
        for (rank, entry) in entries.iter().enumerate() {
            let session = &entry.session;
            let git = cockpit.git_of(session);
            let base = git.and_then(|git| git.base.clone());
            let read = git.and_then(|git| git.snapshot.branch.clone());
            let Some(name) = read.or_else(|| session.branch.clone()) else {
                continue;
            };
            let is_the_base = base.as_deref() == Some(name.as_str());
            if is_the_base || cockpit.branch_is_in_its_base(session) {
                continue;
            }
            let project = cockpit.state().project_of(session);
            let project = project.map(|project| SharedString::from(project.name.clone()));
            let told = changed(session.diff).filter(|_| entry.has_its_change);
            let branch = Branch {
                session: session.id,
                rank,
                name: name.into(),
                base: base.map(SharedString::from),
                changed: told.map(SharedString::from),
                section: entry.section,
                sign: entry.line.sign,
                goes: None,
            };
            match trunks.iter_mut().find(|trunk| trunk.project == project) {
                Some(trunk) => trunk.all.push(branch),
                None => trunks.push(Trunk {
                    project,
                    base: None,
                    all: vec![branch],
                }),
            }
        }
        Self {
            trunks,
            ..Self::default()
        }
    }

    pub(super) fn at_once(mut self, stands: impl Fn(SessionId) -> bool) -> Self {
        let all = self.trunks.iter().flat_map(|trunk| &trunk.all);
        let mut all: Vec<&Branch> = all.collect();
        all.sort_by_key(|branch| (!stands(branch.session), branch.rank));
        let over = all.split_off(all.len().min(home::BRANCHES_AT_ONCE));
        let waits = |branch: &&Branch| branch.section == HomeKey::NeedsYou;
        (self.more, self.more_wait) = (over.len(), over.iter().any(waits));
        let over: Vec<SessionId> = over.iter().map(|branch| branch.session).collect();
        for trunk in &mut self.trunks {
            trunk.all.retain(|branch| !over.contains(&branch.session));
            trunk.base = trunk.base_of_all();
        }
        self.trunks.retain(|trunk| !trunk.all.is_empty());
        self
    }

    fn drawn_lines(trunk: &Trunk, cx: &App) -> impl IntoElement + use<> {
        let inks = trunk.all.iter().map(|branch| {
            let works = branch.sign.works();
            let ink = session_sign::ink_of(branch.session, cx);
            let flowed = branch.goes.map_or(0., |goes| goes.flowed);
            (ink.opacity(branch.edge().words), works, flowed)
        });
        let inks: Vec<(Hsla, bool, f32)> = inks.collect();
        let (row, quiet) = (home::BRANCH.px(), fill::idle(cx));
        let mut tops = vec![Pixels::ZERO];
        for branch in &trunk.all {
            let above = tops.last().copied().unwrap_or_default();
            tops.push(above + row * branch.edge().opened);
        }
        let high = tops.last().copied().unwrap_or_default() + row;
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let stem = bounds.left() + home::BRANCH_STEM;
                let dots = bounds.left() + home::BRANCH_LANE - home::BRANCH_STEM;
                let middle = |at: usize| bounds.top() + (tops[at] + tops[at] + row) / 2.;
                let foot = middle(inks.len());
                trunk_line(point(stem, middle(0) + row / 2.), foot, quiet, window);
                for (at, (ink, works, flowed)) in inks.iter().enumerate() {
                    let branch = Flowing {
                        dot: point(dots + (stem - dots) * *flowed, middle(at)),
                        trunk: stem,
                        meets: middle(at) + row / 2.,
                        ink: *ink,
                        is_under_way: *works,
                    };
                    flowing(&branch, window);
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .w(home::BRANCH_LANE)
        .h(high)
    }

    fn said(branch: &Branch, cx: &App) -> impl IntoElement + use<> {
        let id = ids::branch_state(branch.session);
        let has_landed = branch.goes.is_some_and(|goes| goes.has_landed);
        let (word, says) = match (branch.section, branch.sign) {
            _ if has_landed => (say::home::branch_is_in(), Says::Passed),
            (HomeKey::NeedsYou, _) => (say::home::waits(), Says::Waits),
            (_, sign) if sign.works() => (say::labels::working(), Says::Works(branch.session)),
            (_, Sign::Failed) => (say::labels::failed(), Says::Failed),
            (_, Sign::Ready) => (say::home::ready(), Says::Passed),
            _ => (say::home::at_rest(), Says::Rests),
        };
        pill(id, word, says, cx)
    }

    fn row(branch: &Branch, is_wide: bool, cx: &App) -> AnyElement {
        let name = mono(branch.name.clone(), cx)
            .max_w_full()
            .truncate()
            .text_color(cx.theme().foreground)
            .test_text(branch.name.clone());
        let lines = branch.changed.clone().filter(|_| is_wide).map(|told| {
            h_flex()
                .id(ids::lines_of(PLACE, branch.session))
                .flex_none()
                .h(home::BRANCH)
                .ml_auto()
                .type_meta()
                .tabular()
                .text_color(fill::idle(cx))
                .child(told)
                .test_support()
        });
        let name = h_flex().h(home::BRANCH).max_w_full().child(name);
        let told = as_many_as_fit(home::BRANCH)
            .flex_1()
            .gap_x(space::S2)
            .child(name)
            .children(lines);
        let edge = branch.edge();
        let row = h_flex()
            .id(ids::branch_on_home(branch.session))
            .w_full()
            .h(home::BRANCH)
            .opacity(edge.words)
            .pl(home::BRANCH_LANE)
            .gap(space::S2)
            .child(told)
            .child(Self::said(branch, cx))
            .test_support();
        let room = div().flex_none().w_full().h(home::BRANCH * edge.opened);
        room.overflow_hidden().child(row).into_any_element()
    }

    fn trunk(&self, trunk: &Trunk, is_wide: bool, cx: &App) -> AnyElement {
        let quiet = cx.theme().muted_foreground;
        let rows = trunk
            .all
            .iter()
            .map(|branch| Self::row(branch, is_wide, cx));
        let base = trunk.base.clone().map(|base| mono(base, cx).truncate());
        let foot = h_flex()
            .w_full()
            .h(home::BRANCH)
            .pl(home::BRANCH_LANE)
            .text_color(quiet)
            .children(base);
        let project = trunk.project.clone().filter(|_| self.trunks.len() > 1);
        let project = project.map(|project| {
            div()
                .type_meta()
                .text_color(quiet)
                .child(project.clone())
                .test_text(project)
        });
        let list = v_flex()
            .relative()
            .w_full()
            .child(Self::drawn_lines(trunk, cx))
            .children(rows)
            .child(foot);
        let whole = v_flex().w_full().children(project).child(list);
        let name = trunk.project.clone().unwrap_or_default();
        let id = (ElementId::from(ids::HOME_BRANCHES), name).into();
        let edge = trunk.leaves().filter(|_| self.leaves().is_none());
        folded(id, edge, space::S2, whole)
    }

    fn leaves(&self) -> Option<Edge> {
        let edges = self.trunks.iter().map(Trunk::leaves);
        let edges = edges.collect::<Option<Vec<Edge>>>()?;
        let last = |one: &Edge, other: &Edge| one.opened.total_cmp(&other.opened);
        edges.into_iter().max_by(last)
    }

    pub(super) fn drawn(&self, is_wide: bool, cx: &App) -> Option<AnyElement> {
        if self.trunks.is_empty() {
            return None;
        }
        let title = match (self.trunks.as_slice(), self.trunks[0].base.as_ref()) {
            ([_], Some(base)) => say::home::branches_into(base),
            _ => say::home::branches().to_owned(),
        };
        let trunks = self.trunks.iter();
        let trunks = trunks.map(|trunk| self.trunk(trunk, is_wide, cx));
        let more = (self.more > 0).then(|| {
            let told = SharedString::from(say::home::more(self.more));
            let told = div().child(told.clone()).test_text(told);
            h_flex()
                .gap(space::S2)
                .pl(home::BRANCH_LANE)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(told)
                .children(self.more_wait.then(|| dot(fill::waiting(cx))))
        });
        let section = v_flex()
            .id(ids::HOME_BRANCHES)
            .w_full()
            .gap(space::S2)
            .child(section_label(title, cx))
            .children(trunks)
            .children(more)
            .test_support();
        let id = ids::HOME_BRANCHES_LEAVE.into();
        let body = div().w_full().child(section);
        Some(folded(id, self.leaves(), space::S6, body))
    }
}
