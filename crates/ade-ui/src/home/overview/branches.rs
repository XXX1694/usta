use ade_core::SessionId;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, SharedString, TestSupportExt, canvas, div, point};

use super::super::Entry;
use crate::cockpit::{Cockpit, HomeKey};
use crate::commits::{Flowing, flowing, trunk};
use crate::pill::{Says, pill};
use crate::signal::{Sign, changed};
use crate::tokens::{Type, home, space};
use crate::widgets::{mono, section_label};
use crate::{fill, ids, session_sign};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Branch {
    pub(super) session: SessionId,
    pub(super) name: SharedString,
    pub(super) changed: Option<SharedString>,
    pub(super) section: HomeKey,
    pub(super) sign: Sign,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Branches {
    pub(super) all: Vec<Branch>,
    pub(super) base: Option<SharedString>,
}

impl Branches {
    pub(super) fn of(entries: &[Entry], cockpit: &Cockpit) -> Self {
        let mut bases: Vec<String> = Vec::new();
        let mut all = Vec::new();
        for entry in entries {
            let session = &entry.session;
            let git = cockpit.git_of(session);
            let base = git.and_then(|git| git.base.clone());
            let read = git.and_then(|git| git.snapshot.branch.clone());
            let Some(name) = read.or_else(|| session.branch.clone()) else {
                continue;
            };
            if base.as_deref() == Some(name.as_str()) {
                continue;
            }
            if let Some(base) = base
                && !bases.contains(&base)
            {
                bases.push(base);
            }
            let told = changed(session.diff).filter(|_| entry.has_its_change);
            all.push(Branch {
                session: session.id,
                name: name.into(),
                changed: told.map(SharedString::from),
                section: entry.section,
                sign: entry.line.sign,
            });
        }
        all.truncate(home::BRANCHES_AT_ONCE);
        let base = (bases.len() == 1).then(|| bases.remove(0).into());
        Self { all, base }
    }

    fn title(&self) -> SharedString {
        match &self.base {
            Some(base) => say::home::branches_into(base).into(),
            None => say::home::branches().into(),
        }
    }

    fn drawn_lines(&self, cx: &App) -> impl IntoElement + use<> {
        let inks = self.all.iter().map(|branch| {
            let works = branch.sign.works();
            (session_sign::ink_of(branch.session, cx), works)
        });
        let inks: Vec<(Hsla, bool)> = inks.collect();
        let (row, quiet) = (home::BRANCH.px(), fill::idle(cx));
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let stem = bounds.left() + home::BRANCH_STEM;
                let dots = bounds.left() + home::BRANCH_LANE - home::BRANCH_STEM;
                let middle = |at: usize| bounds.top() + row * at as f32 + row / 2.;
                let foot = middle(inks.len());
                trunk(point(stem, middle(0) + row / 2.), foot, quiet, window);
                for (at, (ink, works)) in inks.iter().enumerate() {
                    let branch = Flowing {
                        dot: point(dots, middle(at)),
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
        .h(row * (self.all.len() + 1) as f32)
    }

    fn said(branch: &Branch, cx: &App) -> impl IntoElement + use<> {
        let id = ids::branch_state(branch.session);
        let (word, says) = match (branch.section, branch.sign) {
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
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(cx.theme().foreground)
            .test_text(branch.name.clone());
        let lines = branch.changed.clone().filter(|_| is_wide).map(|told| {
            div()
                .flex_none()
                .type_meta()
                .tabular()
                .text_color(fill::idle(cx))
                .child(told)
        });
        h_flex()
            .id(ids::branch_on_home(branch.session))
            .w_full()
            .h(home::BRANCH)
            .pl(home::BRANCH_LANE)
            .gap(space::S2)
            .child(name)
            .children(lines)
            .child(Self::said(branch, cx))
            .test_support()
            .into_any_element()
    }

    pub(super) fn drawn(&self, is_wide: bool, cx: &App) -> Option<AnyElement> {
        if self.all.is_empty() {
            return None;
        }
        let rows = self.all.iter().map(|branch| Self::row(branch, is_wide, cx));
        let base = self.base.clone().map(|base| {
            mono(base, cx)
                .truncate()
                .text_color(cx.theme().muted_foreground)
        });
        let foot = h_flex()
            .w_full()
            .h(home::BRANCH)
            .pl(home::BRANCH_LANE)
            .children(base);
        let list = v_flex()
            .relative()
            .w_full()
            .child(self.drawn_lines(cx))
            .children(rows)
            .child(foot);
        Some(
            v_flex()
                .id(ids::HOME_BRANCHES)
                .w_full()
                .gap(space::S2)
                .child(section_label(self.title(), cx))
                .child(list)
                .test_support()
                .into_any_element(),
        )
    }
}
