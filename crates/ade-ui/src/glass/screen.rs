use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::live::{Live, Pace, Place, State, Status, Touch, Turn};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, HitboxBehavior, MouseButton, Pixels,
    Subscription, Task, TestSupportExt, Window, canvas, div,
};

use super::body::Family;
use super::cursor::{Cursors, SomebodyElse};
use super::draw::{Laid, Paints, Shared, room_in};
use super::input::Wheels;
use super::touches::Touches;
use super::typing::Typed;
use super::{Glass, Pane, Shown};
use crate::toasts::{self, Toast};
use crate::tokens::device;
use crate::{fill, ids, motion, offscreen};

const LOST: &str = "The touch did not reach the device";

pub struct Screen {
    pub(super) key: String,
    place: usize,
    narrow: bool,
    pub(super) live: Live,
    pub(super) laid: Shared,
    pub(super) touches: Entity<Touches>,
    pub(super) cursors: Entity<Cursors>,
    pub(super) focus: FocusHandle,
    pub(super) pressed: Option<Touch>,
    pub(super) middle: Place,
    pub(super) pointer: Option<Place>,
    pub(super) wheels: Wheels,
    family: Family,
    pane: Pane,
    shown: Option<Arc<Shown>>,
    status: Status,
    watched: bool,
    arrived: Option<Instant>,
    still: bool,
    settling: Option<Task<()>>,
    _heard: [Task<()>; 4],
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
        let family = Family::of(platform);
        let pane = glass.face(&live, family);
        let laid = Shared::default();
        let focus = cx.focus_handle().tab_stop(true);
        let status = live.status().borrow().clone();
        let heard = [
            Self::hear_pictures(&pane, cx),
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
        Self {
            key: key.into(),
            place: 0,
            narrow: false,
            touches: cx.new(|_| Touches::over(laid.clone())),
            cursors: cx.new(|_| Cursors::over(laid.clone())),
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
            still: false,
            settling: None,
            _heard: heard,
            _agents: None,
            _window: subscriptions,
        }
    }

    fn hear_pictures(pane: &Pane, cx: &mut Context<Self>) -> Task<()> {
        let mut shown = pane.shown();
        cx.spawn(async move |this, cx| {
            while shown.changed().await.is_ok() {
                if this.update(cx, |this, cx| this.arrived(cx)).is_err() {
                    return;
                }
            }
        })
    }

    fn hear_status(live: &Live, cx: &mut Context<Self>) -> Task<()> {
        let mut status = live.status();
        cx.spawn(async move |this, cx| {
            while status.changed().await.is_ok() {
                let now = status.borrow_and_update().clone();
                let told = this.update(cx, |this, cx| {
                    this.status = now;
                    cx.notify();
                });
                if told.is_err() {
                    return;
                }
            }
        })
    }

    fn hear_trouble(live: &Live, window: &Window, cx: &mut Context<Self>) -> Task<()> {
        let mut trouble = live.hand().trouble();
        cx.spawn_in(window, async move |this, cx| {
            let mut said = None;
            while trouble.changed().await.is_ok() {
                let why = trouble.borrow_and_update().clone();
                let Some(why) = why.filter(|why| said.as_ref() != Some(why)) else {
                    continue;
                };
                let told = this.update_in(cx, |_, window, cx| {
                    let message =
                        format!("Restart the device, then touch the preview again. {why}");
                    let toast = Toast::error(message)
                        .title(LOST)
                        .key(ids::PREVIEW_TOUCH_LOST);
                    toasts::push(toast, window, cx);
                });
                if told.is_err() {
                    return;
                }
                said = Some(why);
            }
        })
    }

    pub fn watch(&mut self, watched: bool, window: &Window, cx: &mut Context<Self>) {
        if self.watched == watched {
            return;
        }
        self.watched = watched;
        self.keep_pace(window);
        if !watched {
            self.let_go(cx);
        }
        cx.notify();
    }

    pub fn stand_at(&mut self, place: usize, narrow: bool, cx: &mut Context<Self>) {
        if (self.place, self.narrow) != (place, narrow) {
            (self.place, self.narrow) = (place, narrow);
            cx.notify();
        }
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

    fn arrived(&mut self, cx: &mut Context<Self>) {
        self.arrived = Some(motion::now(cx));
        self.still = false;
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

    fn face(&self) -> ((u32, u32), Turn) {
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
            bezel: fill::bezel(),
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
            self.shown = Some(latest);
        }
        let focused = self.focus.is_focused(window) && self.can_be_touched();
        let paints = self.paints(focused, cx);
        let (size, held) = self.face();
        let body = self.family.body(size);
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
                match &shown {
                    Some(shown) => shown.paint(placed.picture, window),
                    None => window.paint_quad(gpui_kit::fill(placed.picture, paints.bezel)),
                }
                placed.paint_body(&body, held, paints, window);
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
            .test_support();
        v_flex()
            .size_full()
            .child(glass)
            .child(self.bar(focused, cx))
    }
}
