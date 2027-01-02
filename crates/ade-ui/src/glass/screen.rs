use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::live::{Live, Pace, Place, State, Status, Touch, Turn};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, HitboxBehavior, MouseButton, Pixels,
    SharedString, Subscription, Task, TestSupportExt, Window, canvas, div,
};

use super::body::Family;
use super::cursor::{Cursors, SomebodyElse};
use super::draw::{Laid, Paints, Shared, room_in};
use super::input::Wheels;
use super::passing::{Face, Passing};
use super::pointing::Pointing;
use super::room::Line;
use super::touches::Touches;
use super::typing::Typed;
use super::{Glass, Pane, Shown};
use crate::tokens::device;
use crate::tokens::motion::DEVELOP;
use crate::{fill, ids, motion, offscreen};

pub struct Screen {
    pub(super) key: String,
    place: usize,
    narrow: bool,
    pub(super) line: Line,
    bare: bool,
    pub(super) live: Live,
    pub(super) laid: Shared,
    pub(super) touches: Entity<Touches>,
    pub(super) cursors: Entity<Cursors>,
    pub(super) pointing: Entity<Pointing>,
    pub(super) focus: FocusHandle,
    pub(super) pressed: Option<Touch>,
    pub(super) middle: Place,
    pub(super) pointer: Option<Place>,
    pub(super) wheels: Wheels,
    pub(super) family: Family,
    pane: Pane,
    pub(super) shown: Option<Arc<Shown>>,
    pub(super) status: Status,
    pub(super) watched: bool,
    arrived: Option<Instant>,
    opened: Option<Instant>,
    pub(super) passing: Option<Passing>,
    still: bool,
    settling: Option<Task<()>>,
    pub(super) unpainted: Option<SharedString>,
    _heard: [Task<()>; 5],
    _agents: Option<(Task<()>, Subscription)>,
    _window: [Subscription; 4],
}

impl Screen {
    pub fn new(
        key: impl Into<String>,
        platform: &str,
        live: Live,
        glass: &Glass,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let pane = glass.face(&live, Family::of(platform));
        Self::over(pane, key, live, window, cx)
    }

    pub fn over(
        pane: Pane,
        key: impl Into<String>,
        live: Live,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let family = pane.family;
        let laid = Shared::default();
        let focus = cx.focus_handle().tab_stop(true);
        let status = live.status().borrow().clone();
        let heard = [
            Self::hear_pictures(&pane, cx),
            Self::hear_the_painter(&pane, cx),
            Self::hear_status(&live, cx),
            Self::hear_trouble(&live, window, cx),
            Self::hear_who_holds(&live, cx),
        ];
        let subscriptions = [
            cx.on_focus(&focus, window, |_, _, cx| cx.notify()),
            cx.on_blur(&focus, window, |_, _, cx| cx.notify()),
            cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.let_go(cx);
                }
            }),
            {
                let this = cx.weak_entity();
                window.observe_window_visibility(move |_, window, cx| {
                    this.update(cx, |this, _| this.keep_pace(window)).ok();
                })
            },
        ];
        let (key, drawn) = (key.into(), pane.shown());
        Self {
            pointing: cx.new(|cx| Pointing::over(&key, &live, laid.clone(), drawn, window, cx)),
            key,
            place: 0,
            narrow: false,
            line: Line::default(),
            bare: false,
            touches: cx.new(|_| Touches::over(laid.clone())),
            cursors: cx.new(|_| Cursors::over(laid.clone(), pane.shown())),
            live,
            laid,
            focus,
            pressed: None,
            middle: Place::MIDDLE,
            pointer: None,
            wheels: Wheels::default(),
            family,
            pane,
            shown: None,
            status,
            watched: false,
            arrived: None,
            opened: None,
            passing: None,
            still: false,
            settling: None,
            unpainted: None,
            _heard: heard,
            _agents: None,
            _window: subscriptions,
        }
    }

    pub fn watch(&mut self, watched: bool, window: &Window, cx: &mut Context<Self>) {
        if self.watched == watched {
            return;
        }
        self.watched = watched;
        self.keep_pace(window);
        if !watched {
            self.let_go(cx);
            self.pointing.update(cx, Pointing::ends);
        }
        cx.notify();
    }

    pub fn stand_at(&mut self, place: usize, narrow: bool, cx: &mut Context<Self>) {
        if (self.place, self.narrow) != (place, narrow) {
            (self.place, self.narrow) = (place, narrow);
            cx.notify();
        }
    }

    pub fn stand_alone(&mut self, cx: &mut Context<Self>) {
        self.bare = true;
        self.cursors.update(cx, |cursors, _| cursors.say_nothing());
    }

    pub(super) fn is_narrow(&self) -> bool {
        self.narrow
    }

    fn keep_pace(&self, window: &Window) {
        let seen = window.is_visible() || offscreen::is_driven();
        self.live.pace(if self.watched && seen {
            Pace::Full
        } else {
            Pace::Paused
        });
    }

    pub(super) fn arrived(&mut self, cx: &mut Context<Self>) {
        self.arrived = Some(motion::now(cx));
        self.still = false;
        if self.cursors.read(cx).is_framing() {
            self.cursors
                .update(cx, |cursors, cx| cursors.look_again(cx));
        }
        self.pointing.update(cx, Pointing::look_again);
        if self.settling.is_none() {
            self.settling = Some(cx.spawn(async move |this, cx| {
                let mut left = device::STILL_AFTER;
                loop {
                    cx.background_executor().timer(left).await;
                    let more = this.update(cx, |this, cx| this.settled(cx));
                    match more {
                        Ok(Some(more)) => left = more,
                        _ => return,
                    }
                }
            }));
        }
        cx.notify();
    }

    fn settled(&mut self, cx: &mut Context<Self>) -> Option<Duration> {
        let since = self.arrived?;
        let quiet = motion::now(cx).saturating_duration_since(since);
        let left = device::STILL_AFTER.saturating_sub(quiet);
        if !left.is_zero() {
            return Some(left);
        }
        self.still = true;
        self.settling = None;
        cx.notify();
        None
    }

    pub fn number(&self) -> Option<u64> {
        self.shown.as_ref().map(|shown| shown.number())
    }

    pub fn is_filled(&self) -> bool {
        self.pane.latest().is_some()
    }

    pub fn last_picture(&self) -> Option<Arc<Shown>> {
        self.pane.latest()
    }

    pub fn picture_bounds(&self) -> Option<Bounds<Pixels>> {
        self.laid.get().map(|laid| laid.picture)
    }

    pub fn is_settled(&self) -> bool {
        let taken = self.live.pictures().borrow().as_ref().map(|it| it.number);
        let drawn = self.pane.latest().map(|shown| shown.number());
        self.live.hand().is_idle() && (!self.watched || taken == drawn)
    }

    pub fn has_news(&self) -> bool {
        self.pane.latest().map(|latest| latest.number()) != self.number()
    }

    pub fn age_of_the_newest(&self) -> Option<Duration> {
        self.pane.latest().map(|latest| latest.taken().elapsed())
    }

    pub fn shown(&self) -> Option<&Arc<Shown>> {
        self.shown.as_ref()
    }

    pub fn live(&self) -> &Live {
        &self.live
    }

    pub fn cursors(&self) -> &Entity<Cursors> {
        &self.cursors
    }

    pub(super) fn follow_the_agents(&mut self, told: Task<()>, cx: &mut Context<Self>) {
        let someone = cx.subscribe(&self.cursors, |_, _, _: &SomebodyElse, cx| cx.notify());
        self._agents = Some((told, someone));
    }

    pub fn touches(&self) -> &Entity<Touches> {
        &self.touches
    }

    pub(super) fn status(&self) -> &Status {
        &self.status
    }

    pub(super) fn is_still(&self) -> bool {
        self.still
    }

    pub(super) fn can_be_touched(&self) -> bool {
        self.status.state == State::Live
    }

    pub(super) fn face(&self) -> ((u32, u32), Turn) {
        self.shown.as_ref().map_or_else(
            || (self.family.usual_size(), Turn::Upright),
            |shown| (shown.size, shown.held),
        )
    }

    fn paints(&self, focused: bool, cx: &App) -> Paints {
        let theme = cx.theme();
        let (outline, thick) = if focused {
            (theme.ring, device::KEYBOARD)
        } else {
            (theme.input, device::OUTLINE)
        };
        Paints {
            behind: theme.background,
            bezel: fill::bezel(cx),
            mark: theme.input,
            outline,
            thick,
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        self.live.hand().let_go();
        self.live.pace(Pace::Paused);
    }
}

impl Focusable for Screen {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Screen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(latest) = self.pane.latest() {
            if self.shown.is_none() {
                self.opened = Some(motion::now(cx));
            }
            self.shown = Some(latest);
        }
        let developed = motion::progress(true, self.opened, DEVELOP, window, cx);
        let focused = self.focus.is_focused(window) && self.can_be_touched();
        let paints = self.paints(focused, cx);
        self.fits_its_words(window, cx);
        let (size, held) = self.face();
        let body = self.body();
        let at = motion::now(cx);
        self.passing.take_if(|passing| passing.step(at).is_none());
        let passing = self.passing.clone();
        if passing.is_some() {
            window.request_animation_frame();
        }
        let (shown, laid) = (self.shown.clone(), self.laid.clone());
        let (this, measured) = (cx.entity(), cx.weak_entity());
        let typed = Typed::by(cx.entity());
        let (focus, types) = (self.focus.clone(), self.status.source.grip.types);
        let glass = canvas(
            move |bounds, window, cx| {
                let scale = window.scale_factor();
                let room = room_in(bounds, scale);
                measured.update(cx, |this, _| this.pane.aim(room)).ok();
                let placed = Laid::in_room(bounds, scale, &body, size, held);
                laid.set(placed);
                let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
                (placed, hitbox)
            },
            move |bounds, (placed, hitbox), window, cx| {
                let Some(placed) = placed else {
                    return;
                };
                let face = Face {
                    laid: placed,
                    body,
                    held,
                    picture: shown.as_ref(),
                    shown: developed,
                };
                face.on_its_way(passing.as_ref(), bounds, at)
                    .paint(paints, window);
                Self::follow_the_pointer(&this, hitbox, window);
                if types {
                    window.handle_input(&focus, typed.within(bounds), cx);
                }
            },
        )
        .size_full();
        let glass = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .id(ids::live_screen(&self.key))
            .key_context(super::KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::pressed_down))
            .on_scroll(cx.listener(Self::rolled))
            .on_key_down(cx.listener(Self::key_down))
            .on_modifiers_changed(cx.listener(Self::modifiers_changed))
            .child(glass)
            .child(
                div()
                    .id(ids::preview_screen(self.place))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(self.cursors.clone())
                    .child(self.touches.clone())
                    .test_support(),
            )
            .children(self.notice(cx))
            .child(self.pointing.clone())
            .test_support();
        v_flex().size_full().child(glass).when(!self.bare, |body| {
            body.child(self.line_under(focused, window, cx))
        })
    }
}
