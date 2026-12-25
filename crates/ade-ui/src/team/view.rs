use std::time::Instant;

use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Window, div};

use super::TeamView;
use crate::ids;
use crate::motion::{Edge, now, turned_at};
use crate::segmented::{Segment, segmented};
use crate::tokens::space;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Tree,
    Time,
}

const ALL: [View; 2] = [View::Tree, View::Time];

impl View {
    fn word(self) -> &'static str {
        match self {
            View::Tree => say::team::tree(),
            View::Time => say::team::in_time(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Chosen {
    pub(super) view: View,
    since: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Turn {
    pub(super) share: f32,
    pub(super) time: f32,
    pub(super) tree: f32,
}

impl Chosen {
    pub(super) fn turn(&mut self, view: View, cx: &App) {
        if self.view != view {
            self.since = Some(turned_at(view == View::Time, self.since, now(cx)));
            self.view = view;
        }
    }

    pub(super) fn seen(self, window: &Window, cx: &App) -> Turn {
        let is_time = self.view == View::Time;
        let time = Edge::shown(is_time, self.since, window, cx);
        let since = self.since.filter(|_| !cx.reduce_motion());
        Turn {
            share: time.opened,
            time: time.words,
            tree: Edge::at(!is_time, since, now(cx)).words,
        }
    }
}

impl Turn {
    pub(super) fn between(self, tree: f32, time: f32) -> f32 {
        tree + (time - tree) * self.share
    }
}

pub(super) fn words_of_the_choice() -> impl Iterator<Item = &'static str> {
    ALL.iter().map(|view| view.word())
}

impl TeamView {
    pub fn view(&self) -> View {
        self.chosen().view
    }

    pub(super) fn chosen(&self) -> Chosen {
        let shown = self.shown.and_then(|shown| self.views.get(&shown));
        shown.copied().unwrap_or_default()
    }

    pub fn turn_to(&mut self, view: View, cx: &mut Context<Self>) {
        if let Some(shown) = self.shown {
            self.views.entry(shown).or_default().turn(view, cx);
            self.put_the_plate_away();
            cx.notify();
        }
    }

    pub(super) fn choice_of_view(&self, cx: &Context<Self>) -> Div {
        let view = self.view();
        let selected = ALL.iter().position(|known| *known == view);
        let this = cx.entity().downgrade();
        let words = segmented(
            ids::TEAM_VIEW,
            ALL.map(|view| Segment::new(view.word())),
            selected.unwrap_or_default(),
            move |at: &usize, _, cx| {
                if let Some(view) = ALL.get(*at) {
                    let _ = this.update(cx, |this, cx| this.turn_to(*view, cx));
                }
            },
            cx,
        );
        div().flex_none().mr(space::S2).child(words)
    }
}
