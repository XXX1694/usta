use std::rc::Rc;
use std::sync::Arc;

use ade_core::{Outcome, QueueReason, QueueStep, QueueTaskId, QueuedTask, SessionId, Stretch};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div};

use super::super::keys::{Acts, Keys, Spot};
use super::super::leaf::Leaf;
use super::super::line::{line_frame, sign};
use super::super::queue::Over;
use super::opened;
use super::scale::{Part, Scale};
use super::top::clock;
use crate::closed;
use crate::cockpit::Cockpit;
use crate::tokens::{Type, home, night, press, size, space};
use crate::widgets::{ROW_GROUP, dot};
use crate::words::Words as _;
use crate::{fill, ids, queue};

#[derive(Clone)]
pub(super) enum Stands {
    Over(Box<Over>),
    Works,
    Waits,
}

#[derive(Clone)]
pub(in crate::home) struct Rung {
    pub(in crate::home) id: QueueTaskId,
    name: SharedString,
    said: SharedString,
    session: Option<SessionId>,
    pub(super) stands: Stands,
    pub(super) runs: Vec<Part>,
    pub(super) scale: Rc<Scale>,
    pub(super) leaf: Leaf,
    pub(super) has_a_commit: bool,
    pub(in crate::home) is_open: bool,
}

fn in_a_slot(sign: impl IntoElement) -> AnyElement {
    let slot = h_flex().w(size::ICON).justify_center().child(sign);
    slot.into_any_element()
}

fn first_words(said: &str) -> String {
    let first = said.split_once(". ").map_or(said, |(first, _)| first);
    first.trim_end_matches('.').to_owned()
}

fn shortly(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Proven => say::night::proven(),
        Outcome::NotProven => say::night::not_proven(),
        Outcome::Failed => say::night::failed(),
        Outcome::Stopped => say::night::stopped(),
        Outcome::Skipped => say::night::skipped(),
        Outcome::WaitsForYou => say::night::waits(),
    }
}

fn told(over: &Over, task: &QueuedTask, leaf: Leaf) -> String {
    let is_a_check = matches!(task.reason, Some(QueueReason::Checks(_)));
    if let Some(file) = &over.secret {
        return say::night::holds(file);
    }
    match over.outcome {
        outcome if !leaf.annotated() => shortly(outcome).to_owned(),
        Outcome::Skipped => say::night::skipped().to_owned(),
        Outcome::Failed if is_a_check => say::signal::tests_failed().to_owned(),
        _ => first_words(&over.result),
    }
}

impl Rung {
    pub(super) fn of(
        (task, runs): (&Arc<QueuedTask>, &[Stretch]),
        scale: &Rc<Scale>,
        leaf: Leaf,
        is_open: bool,
        cockpit: &Cockpit,
    ) -> Self {
        let (stands, said) = match task.step {
            step if step.is_over() => {
                let over = Over::of(task, leaf, cockpit);
                let said = told(&over, task, leaf);
                (Stands::Over(Box::new(over)), said)
            }
            QueueStep::Asked if leaf.annotated() => {
                let since = say::night::waits_since(clock(task.changed_at));
                (Stands::Waits, since)
            }
            QueueStep::Asked => (Stands::Waits, say::night::waits().to_owned()),
            _ => (Stands::Works, say::night::works().to_owned()),
        };
        let runs = runs.iter();
        Self {
            id: task.id,
            name: queue::name(task).into(),
            said: said.into(),
            session: task.session_id,
            is_open: is_open && matches!(stands, Stands::Over(_)),
            stands,
            runs: runs
                .map(|run| scale.part(run.began_at, run.ended_at))
                .collect(),
            scale: Rc::clone(scale),
            leaf,
            has_a_commit: task
                .session_id
                .and_then(|id| cockpit.line_of(id))
                .is_some_and(|line| line.requests().iter().any(|it| it.commit().is_some())),
        }
    }

    pub(super) fn can_be_folded(&self) -> bool {
        let Stands::Over(over) = &self.stands else {
            return false;
        };
        let says_nothing_new = matches!(
            over.outcome,
            Outcome::Proven | Outcome::Stopped | Outcome::Skipped
        );
        says_nothing_new && !over.is_grave() && !self.is_open
    }

    fn row(&self) -> Pixels {
        match self.leaf {
            Leaf::Annotated => night::ROW.px(),
            Leaf::Plain => night::ROW_NARROW.px(),
        }
    }

    fn details(&self) -> Vec<(SharedString, bool)> {
        let Stands::Over(over) = &self.stands else {
            return Vec::new();
        };
        let notice = over.notice.clone().map(|notice| (notice, over.is_grave()));
        let figures: Vec<SharedString> = over.figures();
        let figures = (!figures.is_empty()).then(|| (figures.join(" · ").into(), false));
        let result = std::iter::once((over.result.clone(), true));
        result.chain(notice).chain(figures).collect()
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        match self.is_open {
            true => self.row() + size::META_LINE * self.details().len() as f32 + space::S3,
            false => self.row(),
        }
    }

    fn sign(&self, cx: &App) -> Option<AnyElement> {
        if closed::Part::Line.is_open() {
            return None;
        }
        match &self.stands {
            Stands::Over(over) => Some(in_a_slot(over.sign(cx))),
            Stands::Works => Some(in_a_slot(dot(cx.theme().ring))),
            Stands::Waits => None,
        }
    }

    fn end(&self, acts: Acts, way: Option<Button>, cx: &App) -> Div {
        let theme = cx.theme();
        let is_grave = matches!(&self.stands, Stands::Over(over) if over.is_grave());
        let ink = match &self.stands {
            Stands::Waits => theme.foreground,
            Stands::Works => theme.muted_foreground,
            Stands::Over(over) => match over.outcome {
                Outcome::Failed | Outcome::NotProven => theme.foreground,
                _ if is_grave => theme.foreground,
                Outcome::Skipped => fill::idle(cx),
                _ => theme.muted_foreground,
            },
        };
        let is_loud = is_grave || matches!(self.stands, Stands::Waits);
        let is_near = acts == Acts::Shown || self.is_open;
        let said = div()
            .w_full()
            .truncate()
            .type_meta()
            .text_color(ink)
            .when(is_loud, |said| said.font_medium())
            .child(self.said.clone())
            .test_text(self.said.clone());
        let said = h_flex()
            .size_full()
            .when(is_near, |said| said.invisible())
            .group_hover(ROW_GROUP, |said| said.invisible())
            .child(said);
        let way = way.map(|way| {
            h_flex()
                .absolute()
                .inset_0()
                .ml(-press::PAD)
                .when(!is_near, |way| {
                    way.invisible().group_hover(ROW_GROUP, |way| way.visible())
                })
                .child(way)
        });
        let width = match self.leaf {
            Leaf::Annotated => night::SAID,
            Leaf::Plain => night::SAID_SHORTLY,
        };
        div()
            .relative()
            .flex_none()
            .w(width)
            .h_full()
            .child(said)
            .children(way)
    }

    fn way(&self, cockpit: &Entity<Cockpit>, is_here: bool, cx: &App) -> Option<Button> {
        let id = self.session;
        let to_the_session = |label: &'static str, waits: bool| {
            let cockpit = cockpit.clone();
            Button::new(ids::queue_over_way(self.id))
                .label(label)
                .word(cx.theme().foreground, cx)
                .tab_stop(is_here)
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    let Some(id) = id else {
                        return;
                    };
                    cockpit.update(cx, |cockpit, cx| match waits {
                        true => cockpit.open_what_waits(id, cx),
                        false => cockpit.open_session(id, cx),
                    });
                })
        };
        Some(match &self.stands {
            Stands::Over(over) => over.button(over.goes(cockpit), is_here, cx),
            Stands::Works => to_the_session(say::home::open(), false),
            Stands::Waits => to_the_session(say::home::answer(), true),
        })
    }

    fn told(&self, cx: &App) -> Option<Div> {
        let lines = self.details().into_iter().map(|(line, is_bright)| {
            let ink = match is_bright {
                true => cx.theme().foreground,
                false => cx.theme().muted_foreground,
            };
            div()
                .h(size::META_LINE)
                .truncate()
                .type_meta()
                .tabular()
                .text_color(ink)
                .child(line.clone())
                .test_text(line)
        });
        let lines = v_flex().w_full().children(lines);
        if !self.is_open {
            return None;
        }
        let row = h_flex().w_full().flex_1().gap(space::S4).items_start();
        Some(match self.leaf {
            Leaf::Annotated => row
                .pl(home::SIGNS)
                .child(div().flex_none().w(home::NAME))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .children(self.ground(cx))
                        .child(lines.pr(space::S2)),
                )
                .child(div().flex_none().w(night::SAID)),
            Leaf::Plain => row.pl(home::SIGNS).child(lines),
        })
    }

    fn spoken(&self) -> SharedString {
        match &self.stands {
            Stands::Over(over) => over.spoken(),
            Stands::Works | Stands::Waits => [&*self.name, &*self.said].join(", ").into(),
        }
    }

    fn press(&self, cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> Press {
        let (opened, id) = (opened(window, cx), self.id);
        let (cockpit, session) = (cockpit.clone(), self.session);
        let is_over = matches!(self.stands, Stands::Over(_));
        let waits = matches!(self.stands, Stands::Waits);
        Rc::new(move |_, cx| {
            if is_over {
                opened.update(cx, |opened, cx| {
                    *opened = match *opened == Some(id) {
                        true => None,
                        false => Some(id),
                    };
                    cx.notify();
                });
            } else if let Some(session) = session {
                cockpit.update(cx, |cockpit, cx| match waits {
                    true => cockpit.open_what_waits(session, cx),
                    false => cockpit.open_session(session, cx),
                });
            }
        })
    }

    pub(in crate::home) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let spot = Spot::Over(self.id);
        let press = self.press(cockpit, window, cx);
        let pressed = Rc::clone(&press);
        let acts = keys.acts(spot, window, cx);
        let way = self.way(cockpit, keys.is_here(spot, cx), cx);
        let name = h_flex()
            .min_w_0()
            .h_full()
            .child(sign(
                self.sign(cx).unwrap_or_else(|| div().into_any_element()),
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .font_medium()
                    .when(self.runs.is_empty(), |name| {
                        name.text_color(cx.theme().muted_foreground)
                    })
                    .child(self.name.clone())
                    .test_text(self.name.clone()),
            )
            .map(|name| match self.leaf {
                Leaf::Annotated => name.flex_none().w(home::SIGNS + home::NAME),
                Leaf::Plain => name.flex_1(),
            });
        let line = h_flex()
            .w_full()
            .flex_none()
            .h(self.row())
            .gap(space::S4)
            .child(name)
            .child(self.scale(cx))
            .child(self.end(acts, way, cx));
        let row = v_flex().id(ids::queue_over(self.id)).size_full();
        let is_over = matches!(self.stands, Stands::Over(_));
        let row = keys
            .walkable(
                row,
                spot,
                self.spoken(),
                move |window, cx| press(window, cx),
                cx,
            )
            .cursor_pointer()
            .when(is_over, |row| row.aria_expanded(self.is_open))
            .child(line)
            .children(self.told(cx))
            .test_support()
            .map(|row| keys.stop(spot, row, cx));
        let frame = ids::queue_over_line(self.id);
        line_frame(frame, self.height(), keys, spot, window, cx)
            .on_click(move |_, window, cx| pressed(window, cx))
            .child(row)
            .into_any_element()
    }
}

type Press = Rc<dyn Fn(&mut Window, &mut App)>;
