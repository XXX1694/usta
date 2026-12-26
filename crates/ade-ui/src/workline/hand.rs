use gpui_kit::{Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point};

use super::lay::Spot;
use super::view::{Goes, WorkLine};
use crate::tokens::{waits, workline as token};

#[derive(Clone, Copy)]
pub(super) struct Press {
    from: Point<Pixels>,
    leads: bool,
}

impl WorkLine {
    pub(super) fn goes(&mut self, at: usize, is_led: bool, cx: &mut Context<Self>) {
        let Some((_, line)) = self.subject(cx) else {
            return;
        };
        if let Some(request) = line.requests().get(at) {
            let goes = Goes::To {
                request: request.id,
                at: request.at,
                is_led,
            };
            (self.here, self.went) = (Some(request.id), Some(request.id));
            cx.emit(goes);
        }
        cx.notify();
    }

    fn turns_the_page(&mut self, spot: Spot) {
        let Some(lay) = self.lay else { return };
        self.back = match spot {
            Spot::Earlier => self.back + lay.pages(),
            _ => self.back.saturating_sub(lay.pages()),
        };
    }

    pub(super) fn spot(&self) -> Option<Spot> {
        Some(self.lay?.spot(self.pointed?))
    }

    pub(super) fn points_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let before = self.spot();
        self.pointed = Some(position.x - self.corner.get().x);
        if self.spot() != before {
            self.went = None;
            cx.notify();
        }
    }

    pub(super) fn is_pointed_at(&mut self, is_here: bool, cx: &mut Context<Self>) {
        if !is_here {
            self.lets_the_pointer_go(cx);
            return;
        }
        self.rests = Some(cx.spawn(async move |this, cx| {
            let clock = cx.background_executor().clone();
            clock.timer(waits::THE_LINE_TELLS).await;
            this.update(cx, |this, cx| {
                this.tells = true;
                cx.notify();
            })
            .ok();
        }));
    }

    fn lets_the_pointer_go(&mut self, cx: &mut Context<Self>) {
        if self.pressed.is_some() {
            return;
        }
        (self.pointed, self.tells, self.rests) = (None, false, None);
        cx.notify();
    }

    pub(super) fn is_pressed(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        self.points_at(event.position, cx);
        self.pressed = Some(Press {
            from: event.position,
            leads: false,
        });
        cx.notify();
    }

    pub(super) fn leads(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(press) = &mut self.pressed else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.pressed = None;
            return self.lets_the_pointer_go(cx);
        }
        press.leads |= (event.position.x - press.from.x).abs() >= token::MOVED;
        if !press.leads {
            return;
        }
        let before = self.spot();
        self.points_at(event.position, cx);
        let spot = self.spot().filter(|spot| Some(*spot) != before);
        self.goes_to(spot, true, cx);
    }

    pub(super) fn is_let_go(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(press) = self.pressed.take() else {
            return;
        };
        if !press.leads {
            self.goes_to(self.spot(), false, cx);
        }
        let below = position.y - self.corner.get().y;
        if below.abs() > token::BAND / 2. {
            self.lets_the_pointer_go(cx);
        }
        cx.notify();
    }

    fn goes_to(&mut self, spot: Option<Spot>, is_led: bool, cx: &mut Context<Self>) {
        match spot {
            Some(Spot::Request(at)) => self.goes(at, is_led, cx),
            Some(Spot::End) => {
                let line = self.subject(cx).map(|(_, line)| line.requests());
                self.went = line.and_then(|all| all.last()).map(|request| request.id);
                cx.emit(Goes::ToTheEnd);
            }
            Some(spot) if !is_led => self.turns_the_page(spot),
            _ => {}
        }
    }
}
