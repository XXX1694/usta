use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use ade_core::{EventId, UserReply};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, ClickEvent, Context, Div, MouseDownEvent, Pixels, Stateful, Window, canvas,
};

use super::super::SessionView;
use crate::motion::now;
use crate::tokens::{motion, press};

#[derive(Clone, Copy)]
struct Series {
    last: Instant,
    clicks: usize,
    aimed: bool,
}

#[derive(Default)]
pub(crate) struct Rest {
    stands: Cell<Option<Bounds<Pixels>>>,
    since: Cell<Option<Instant>>,
    series: Cell<Option<Series>>,
}

impl Rest {
    fn moved(&self, to: Bounds<Pixels>) -> bool {
        self.stands.get().is_none_or(|stood| {
            let apart = |a: Pixels, b: Pixels| (a - b).abs() > press::SLACK;
            apart(stood.top(), to.top())
                || apart(stood.bottom(), to.bottom())
                || apart(stood.left(), to.left())
        })
    }

    pub(super) fn carried(&self, up: Pixels) {
        let carried = self.stands.get().map(|mut stood| {
            stood.origin.y -= up;
            stood
        });
        self.stands.set(carried);
    }

    fn stir(&self) {
        self.stands.set(None);
        self.since.set(None);
    }

    pub(crate) fn share(&self, at: Instant) -> f32 {
        let Some(since) = self.since.get() else {
            return 0.0;
        };
        let rested = at.saturating_duration_since(since);
        (rested.as_secs_f32() / motion::REST.as_secs_f32()).min(1.0)
    }

    fn is_over(&self, at: Instant) -> bool {
        self.share(at) >= 1.0
    }

    fn pressed(&self, click: &MouseDownEvent, at: Instant) {
        let began_here = self.series.get().is_some_and(|series| {
            click.click_count == series.clicks + 1
                && at.saturating_duration_since(series.last) < motion::SERIES
        });
        self.series.set(
            (!click.first_mouse && (click.click_count <= 1 || began_here)).then(|| Series {
                last: at,
                clicks: click.click_count,
                aimed: self.is_over(at),
            }),
        );
    }

    pub(crate) fn is_meant(&self, click: Option<&ClickEvent>, at: Instant) -> bool {
        let aimed = match click {
            Some(ClickEvent::Mouse(_)) => self.series.get().is_some_and(|series| series.aimed),
            _ => true,
        };
        aimed && self.is_over(at)
    }
}

pub(crate) fn not_yet(ready: f32) -> f32 {
    press::NOT_YET + (1.0 - press::NOT_YET) * ready
}

pub(crate) fn watched(rest: &Rc<Rest>) -> impl IntoElement + use<> {
    let rest = Rc::clone(rest);
    canvas(
        move |bounds, window, cx| {
            if rest.moved(bounds) {
                rest.stands.set(Some(bounds));
                rest.since.set(Some(now(cx)));
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

pub(crate) fn aimed(rest: &Rc<Rest>) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + use<> {
    let rest = Rc::clone(rest);
    move |click, _, cx| rest.pressed(click, now(cx))
}

impl SessionView {
    pub(super) fn guarded(&self, card: EventId, slip: Stateful<Div>) -> Stateful<Div> {
        match self.cards.rest(card) {
            Some(rest) => slip
                .child(watched(rest))
                .capture_any_mouse_down(aimed(rest)),
            None => slip,
        }
    }

    fn is_drawn(&self, card: EventId, cx: &App) -> bool {
        let held = self.cards.get(card);
        held.is_none_or(|held| held.is_drawn(cx))
    }

    pub(super) fn ready_share(&self, card: EventId, cx: &App) -> f32 {
        if !self.is_drawn(card, cx) {
            return 0.0;
        }
        let rest = self.cards.rest(card);
        rest.map_or(0.0, |rest| rest.share(now(cx)))
    }

    pub(in super::super) fn wake_until_ready(&self, card: EventId, window: &Window, cx: &App) {
        let rests = self.cards.rest(card);
        if rests.is_some_and(|rest| rest.since.get().is_some() && !rest.is_over(now(cx))) {
            window.request_animation_frame();
        }
    }

    pub(in super::super) fn look_at_the_cards(&mut self, in_sight: bool) {
        if in_sight && !self.cards_in_sight {
            self.cards.rests().for_each(|rest| rest.stir());
        }
        self.cards_in_sight = in_sight;
    }

    pub(super) fn is_meant(&self, card: EventId, click: Option<&ClickEvent>, cx: &App) -> bool {
        let rest = self.cards.rest(card);
        self.is_drawn(card, cx) && rest.is_some_and(|rest| rest.is_meant(click, now(cx)))
    }

    pub(super) fn refuse_as_written(
        &mut self,
        card: EventId,
        click: Option<&ClickEvent>,
        refusal: UserReply,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if click.is_some() {
            self.reply_if_meant(card, click, refusal, window, cx);
        } else if self.is_drawn(card, cx) {
            self.spend_enter(true, cx);
            self.reply(card, refusal, window, cx);
        }
    }

    pub(super) fn reply_if_meant(
        &mut self,
        card: EventId,
        click: Option<&ClickEvent>,
        reply: UserReply,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let meant = self.is_meant(card, click, cx);
        if meant {
            self.spend_enter(click.is_none(), cx);
            self.reply(card, reply, window, cx);
        }
        meant
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui_kit::{point, px, size};

    use super::*;

    fn at(top: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(top)), size(px(600.), px(300.)))
    }

    fn click(count: usize, first_mouse: bool) -> MouseDownEvent {
        MouseDownEvent {
            click_count: count,
            first_mouse,
            ..MouseDownEvent::default()
        }
    }

    #[test]
    fn a_breath_of_the_layout_is_no_move() {
        let rest = Rest::default();
        assert!(rest.moved(at(100.)));
        rest.stands.set(Some(at(100.)));
        assert!(!rest.moved(at(101.)));
        assert!(rest.moved(at(110.)));
    }

    #[test]
    fn a_series_counts_only_where_it_began() {
        let start = Instant::now();
        let later = start + motion::REST;
        let rest = Rest::default();
        rest.since.set(Some(start));
        let mouse = ClickEvent::Mouse(gpui_kit::MouseClickEvent::default());
        let meant = |at| rest.is_meant(Some(&mouse), at);

        rest.pressed(&click(2, false), later);
        assert!(!meant(later), "the first click fell elsewhere");
        rest.pressed(&click(1, true), later);
        assert!(!meant(later), "it brought the window forward");
        rest.pressed(&click(2, false), later);
        assert!(!meant(later), "and so did its double click");
        rest.pressed(&click(1, false), start);
        assert!(!meant(later), "pressed before the card was ready");
        rest.pressed(&click(2, false), later);
        assert!(meant(later));
        rest.pressed(&click(3, false), later + Duration::from_secs(5));
        assert!(!meant(later + Duration::from_secs(5)));
    }
}
