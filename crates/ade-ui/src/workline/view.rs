use std::cell::Cell;
use std::rc::Rc;

use ade_core::{EventId, LineOfWork, SessionId, TaskSession};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, DispatchPhase, Entity, EventEmitter, FocusHandle, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Task,
    TestSupportExt, WeakEntity, Window, canvas, div, point,
};

use super::drawn::Drawn;
use super::hand::Press;
use super::hunt::{is_drawn_over, ring_at};
use super::lay::{Lay, Spot};
use super::moves::Motion;
use super::paint::{Lit, Moves, paint};
use super::told::{Told, spoken};
use crate::cockpit::Cockpit;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::entering;
use crate::session::SessionView;
use crate::session::beside::CardsMoved;
use crate::tokens::{radius, size, space, workline as token};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    To {
        request: EventId,
        at: DateTime<Utc>,
        is_led: bool,
    },
    ToTheEnd,
}

pub struct WorkLine {
    cockpit: Entity<Cockpit>,
    chat: WeakEntity<SessionView>,
    focus: FocusHandle,
    shown: Option<SessionId>,
    pub(super) lay: Option<Lay>,
    pub(super) back: usize,
    pub(super) here: Option<EventId>,
    pub(super) went: Option<EventId>,
    pub(super) pointed: Option<Pixels>,
    pub(super) pressed: Option<Press>,
    pub(super) tells: bool,
    motion: Motion,
    pub(super) corner: Rc<Cell<Point<Pixels>>>,
    pub(super) rests: Option<Task<()>>,
}

impl EventEmitter<Goes> for WorkLine {}

impl WorkLine {
    pub(crate) fn new(
        cockpit: Entity<Cockpit>,
        chat: &Entity<SessionView>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(chat, |_, _, _: &CardsMoved, cx| cx.notify())
            .detach();
        Self {
            cockpit,
            chat: chat.downgrade(),
            focus: cx.focus_handle().tab_stop(true),
            shown: None,
            lay: None,
            back: 0,
            here: None,
            went: None,
            pointed: None,
            pressed: None,
            tells: false,
            motion: Motion::default(),
            corner: Rc::default(),
            rests: None,
        }
    }

    pub fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    pub(super) fn subject<'a>(&self, cx: &'a App) -> Option<(&'a TaskSession, &'a LineOfWork)> {
        let cockpit = self.cockpit.read(cx);
        let session: &TaskSession = cockpit.selected_session()?;
        Some((session, cockpit.line_of(session.id)?))
    }

    pub fn drawn(&self, cx: &App) -> Option<Drawn> {
        let (session, line) = self.subject(cx)?;
        let cockpit = self.cockpit.read(cx);
        let mut drawn = Drawn::of(session, line, cockpit)?;
        if let Some(hunted) = cockpit.hunted(session.id) {
            is_drawn_over(&mut drawn, hunted, line);
        }
        Some(drawn)
    }

    pub fn sought(&self, window: &Window, cx: &App) -> Option<f32> {
        let (session, line) = self.subject(cx)?;
        let hunted = self.cockpit.read(cx).hunted(session.id)?;
        ring_at(hunted, line, window, cx)
    }

    pub fn places(&self) -> Vec<Pixels> {
        let lay = self.lay.into_iter();
        lay.flat_map(|lay| (lay.before..=lay.last()).map(move |at| lay.x(at)))
            .collect()
    }

    fn at(&self, line: &LineOfWork) -> usize {
        let here = self.here.and_then(|here| line.place_of(here));
        here.unwrap_or_else(|| line.requests().len().saturating_sub(1))
    }

    pub(crate) fn spoken(&self, cx: &App) -> Option<(SharedString, usize, usize)> {
        let (session, line) = self.subject(cx)?;
        let at = self.at(line);
        let said = spoken(session, line, at, self.cockpit.read(cx))?;
        Some((said, at + 1, line.requests().len()))
    }

    fn place_it_went_to(&self, cx: &App) -> Option<usize> {
        let (_, line) = self.subject(cx)?;
        line.place_of(self.went?)
    }

    pub(crate) fn takes_a_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Some((_, line)) = self.subject(cx) else {
            return false;
        };
        let last = line.requests().len() - 1;
        let at = self.at(line);
        let to = match key {
            "left" | "up" => at.saturating_sub(1),
            "right" | "down" => (at + 1).min(last),
            "pageup" => at.saturating_sub(token::A_PAGE),
            "pagedown" => (at + token::A_PAGE).min(last),
            "home" => 0,
            "end" => last,
            "enter" | "space" => {
                self.goes(at, false, cx);
                return true;
            }
            _ => return false,
        };
        self.here = line.requests().get(to).map(|request| request.id);
        self.went = None;
        self.brings_into_sight(to, last + 1);
        cx.notify();
        true
    }

    fn brings_into_sight(&mut self, at: usize, count: usize) {
        if let Some(lay) = self.lay.filter(|lay| !lay.has(at)) {
            let ends = (at + lay.shown / 2).min(count - 1);
            self.back = count - 1 - ends;
        }
    }

    fn told(&self, lit: Option<usize>, cx: &App) -> Option<Told> {
        let (session, line) = self.subject(cx)?;
        let lay = self.lay?;
        match self.spot() {
            Some(Spot::Earlier) => Some(Told::of_the_folded(say::line::earlier(lay.before))),
            Some(Spot::Later) => Some(Told::of_the_folded(say::line::later(lay.after))),
            _ => Told::of(session, line, lit?, self.cockpit.read(cx)),
        }
    }

    fn plate(&self, lit: Option<usize>, wide: Pixels, cx: &App) -> Option<AnyElement> {
        let lay = self.lay?;
        let told = self.told(lit, cx)?.drawn(cx);
        let width = token::TOLD.px().min(wide);
        let x = match self.spot() {
            Some(Spot::Earlier) => Pixels::ZERO,
            Some(Spot::Later) => lay.ends(),
            _ => lay.x(lit?),
        };
        let left = (x - width / 2.).min(wide - width).max(Pixels::ZERO);
        let plate = div()
            .id(ids::LINE_TOLD)
            .w_full()
            .px(space::S3)
            .py(space::S2)
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .border_1()
            .border_color(cx.theme().border)
            .child(told)
            .test_support();
        Some(
            div()
                .absolute()
                .top(token::BAND / 2. + token::TOLD_UNDER)
                .left(left)
                .w(width)
                .child(entering(plate, ids::LINE_TOLD.into(), cx))
                .into_any_element(),
        )
    }

    fn painted(&self, drawn: Drawn, moves: Moves, lit: Lit, cx: &Context<Self>) -> AnyElement {
        let corner = Rc::clone(&self.corner);
        let (chat, line) = (self.chat.clone(), cx.entity());
        let is_pressed = self.pressed.is_some();
        canvas(
            move |bounds, _, _| {
                let axis = point(bounds.left(), bounds.center().y);
                corner.set(axis);
                axis
            },
            move |_, axis, window, cx| {
                let seen = chat
                    .upgrade()
                    .and_then(|chat| chat.read(cx).requests_in_sight(cx));
                paint(&drawn, &moves, Lit { seen, ..lit }, axis, window, cx);
                if !is_pressed {
                    return;
                }
                let moved = line.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        moved.update(cx, |line, cx| line.leads(event, cx));
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        line.update(cx, |line, cx| line.is_let_go(event.position, cx));
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .into_any_element()
    }
}

impl Render for WorkLine {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chat = self.chat.upgrade();
        let place = chat.and_then(|chat| chat.read(cx).place_of_the_line(cx));
        let drawn = self.drawn(cx);
        let sought = self.sought(window, cx);
        let Some(((left, wide), drawn)) = place.zip(drawn) else {
            (self.shown, self.lay) = (None, None);
            return div().into_any_element();
        };
        let session = self.cockpit.read(cx).selected();
        if self.shown != session {
            self.shown = session;
            (self.here, self.pointed, self.pressed) = (None, None, None);
            (self.back, self.tells, self.went) = (0, false, None);
        }
        let count = drawn.marks.len();
        self.back = self.back.min(count - 1);
        let lay = Lay::of(wide, count, drawn.works(), self.back);
        self.lay = Some(lay);
        let by_key = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let here = self.subject(cx).map(|(_, line)| self.at(line));
        let lit = match self.spot() {
            Some(Spot::Request(at)) => Some(at),
            Some(Spot::End) => Some(count - 1),
            Some(Spot::Earlier | Spot::Later) => None,
            None => here.filter(|_| by_key),
        };
        let stands_there = lit.is_some() && lit == self.place_it_went_to(cx);
        let tells = !stands_there && (by_key || self.tells && self.pointed.is_some());
        let plate = tells.then(|| self.plate(lit, wide, cx)).flatten();
        let Some(id) = session else {
            return div().into_any_element();
        };
        let place = (id, wide, self.back);
        let moves = self.motion.follow(place, &drawn, lay, window, cx);
        let chat = self.chat.upgrade();
        let lit = Lit {
            pointed: lit,
            seen: None,
            is_ringed: by_key,
            card_is_seen: chat.is_none_or(|chat| chat.read(cx).shows_the_card(cx)),
            lies_on_a_rule: true,
            sought,
        };
        let band = div()
            .id(ids::LINE)
            .absolute()
            .top_0()
            .left_0()
            .h_full()
            .w(lay.ends().min(wide))
            .cursor_pointer()
            .block_mouse_except_scroll()
            .kept_by_keyboard()
            .on_hover(cx.listener(|line, is_here: &bool, _, cx| line.is_pointed_at(*is_here, cx)))
            .on_mouse_move(cx.listener(|line, event: &MouseMoveEvent, _, cx| {
                line.points_at(event.position, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|line, event: &MouseDownEvent, _, cx| line.is_pressed(event, cx)),
            )
            .test_support();
        let axis = size::island_head() - token::THREAD / 2.;
        div()
            .absolute()
            .top(axis - token::BAND / 2.)
            .left(left)
            .w(wide)
            .h(token::BAND)
            .child(self.painted(drawn, moves, lit, cx))
            .child(band)
            .children(plate)
            .into_any_element()
    }
}
