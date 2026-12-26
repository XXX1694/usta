use ade_devices::live::Place;
use gpui_kit::{Context, KeyDownEvent, MouseDownEvent, MouseMoveEvent, Pixels, Point, Window};

use super::Pointing;

impl Pointing {
    fn place_at(&self, position: Point<Pixels>) -> Option<Place> {
        let place = self.laid.get()?.share_at(position)?;
        place.is_inside().then_some(place)
    }

    pub(super) fn follows_the_pointer(&mut self, cx: &mut Context<Self>) {
        let sketch = self.sketch.as_ref();
        let at = sketch
            .zip(self.over)
            .and_then(|(sketch, place)| sketch.at(place));
        self.frames(at, cx);
    }

    pub(super) fn moved_over(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.over = self.place_at(event.position);
        if !self.is_taking() {
            self.follows_the_pointer(cx);
        }
    }

    pub(super) fn left_by_the_pointer(
        &mut self,
        is_over: &bool,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !is_over && self.over.take().is_some() && !self.is_taking() {
            self.frames(None, cx);
        }
    }

    pub(super) fn pressed(
        &mut self,
        event: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        let Some(place) = self.place_at(event.position) else {
            return;
        };
        match self.sketch.as_ref().map(|sketch| sketch.at(place)) {
            Some(Some(at)) => self.picks(at, cx),
            Some(None) => {}
            None => self.clicked = Some(place),
        }
    }

    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let framed = self.framed.as_ref().map(|framed| framed.at);
        let step = |to: &dyn Fn(&ade_devices::Sketch, usize) -> Option<usize>| {
            let sketch = self.sketch.as_ref()?;
            match framed {
                Some(at) => to(sketch, at).or(Some(at)),
                None => sketch.inner(0).or(Some(0)),
            }
        };
        let to = match event.keystroke.key.as_str() {
            "escape" => {
                cx.stop_propagation();
                return self.leaves(window, cx);
            }
            "enter" | "space" => {
                cx.stop_propagation();
                if let Some(at) = framed {
                    self.picks(at, cx);
                }
                return;
            }
            "up" => step(&|sketch, at| sketch.outer(at)),
            "down" => step(&|sketch, at| sketch.inner(at)),
            "left" => step(&|sketch, at| sketch.beside(at, -1)),
            "right" => step(&|sketch, at| sketch.beside(at, 1)),
            _ => return,
        };
        cx.stop_propagation();
        if !self.is_taking() {
            self.over = None;
            self.frames(to, cx);
        }
    }
}
