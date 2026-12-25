use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use ade_draw::{Body, Figure, Point as Spot};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, CursorStyle, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, PinchEvent, Pixels, Point, RenderImage, Role, ScrollDelta, ScrollEvent,
    SharedString, Task, TestSupportExt, Window, canvas, div, fill, point, px,
};

use super::laid::{Laying, Sheet, lay};
use super::lit::{Lit, part_at, stop_at};
use super::paint::{Easel, Show};
use super::reading::reading;
use super::ruler::Faces;
use super::view::View;
use super::{menu, raster};
use crate::ids;
use crate::look::ActiveLook as _;
use crate::tokens::{Type, drawing, radius, size, space};

const ROOM: f32 = 600.0;
const WIDE: f32 = 960.0;
const STEP: f32 = 1.2;
const NOTCH: f32 = 0.12;
const PUSH: f32 = 48.0;

pub(crate) fn open(sheet: &Sheet, window: &mut Window, cx: &mut App) {
    if window.has_active_dialog(cx) {
        return;
    }
    let view = cx.new(|cx| Large::new(sheet.clone(), cx));
    let focus = view.read(cx).focus.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        let room = window.viewport_size();
        let edge = drawing::LARGE_EDGE;
        dialog
            .w(room.width - edge * 2.)
            .margin_top(edge)
            .rounded(radius::LG)
            .bg(cx.theme().background)
            .close_button(false)
            .p_0()
            .child(
                div()
                    .w_full()
                    .h(room.height - edge * 2.)
                    .child(view.clone()),
            )
    });
    focus.focus(window, cx);
}

pub(crate) struct Large {
    sheet: Sheet,
    figure: Option<Arc<Figure>>,
    view: Option<View>,
    dragged: Option<Point<Pixels>>,
    pointer: Option<Spot>,
    image: Option<(f32, Arc<RenderImage>)>,
    wanted: Option<f32>,
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    laying: Option<Task<()>>,
    painting: Option<Task<()>>,
}

impl Large {
    fn new(sheet: Sheet, cx: &mut Context<Self>) -> Self {
        let room = match sheet.drawing.body {
            Body::Chart(_) => WIDE,
            _ => ROOM,
        };
        let mut large = Self {
            figure: None,
            view: None,
            dragged: None,
            pointer: None,
            image: None,
            wanted: None,
            focus: cx.focus_handle(),
            bounds: Rc::default(),
            laying: None,
            painting: None,
            sheet,
        };
        match lay(&large.sheet, room, cx) {
            Laying::Done(figure) => large.figure = Some(figure),
            Laying::Soon(soon) => {
                large.laying = Some(cx.spawn(async move |this, cx| {
                    let figure = soon.await;
                    let _ = this.update(cx, |large, cx| {
                        large.figure = Some(figure);
                        cx.notify();
                    });
                }));
            }
        }
        cx.on_release(|large, cx| {
            if let Some((_, image)) = large.image.take() {
                cx.drop_image(image, None);
            }
        })
        .detach();
        large
    }

    fn room(&self) -> (f32, f32) {
        let size = self.bounds.get().size;
        (size.width.into(), size.height.into())
    }

    fn view(&self) -> Option<View> {
        let figure = self.figure.as_ref()?;
        Some(
            self.view
                .unwrap_or_else(|| View::fitting(figure, self.room())),
        )
    }

    fn zoom(&mut self, by: f32, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let Some(view) = self.view() else {
            return;
        };
        let room = self.room();
        let at = at.map_or((room.0 / 2.0, room.1 / 2.0), |at| {
            let at = at - self.bounds.get().origin;
            (at.x.into(), at.y.into())
        });
        self.view = Some(view.zoomed(by, at));
        cx.notify();
    }

    fn slide(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        self.view = self.view().map(|view| view.moved(x, y));
        cx.notify();
    }

    fn fit(&mut self, cx: &mut Context<Self>) {
        self.view = None;
        cx.notify();
    }

    fn wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        match event.delta {
            ScrollDelta::Lines(lines) => {
                self.zoom((lines.y * NOTCH).exp(), Some(event.position), cx);
            }
            ScrollDelta::Pixels(by) if event.modifiers.platform => {
                let by = f32::from(by.y) * NOTCH / 12.0;
                self.zoom(by.exp(), Some(event.position), cx);
            }
            ScrollDelta::Pixels(by) => self.slide(by.x.into(), by.y.into(), cx),
        }
    }

    fn pinch(&mut self, event: &PinchEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        self.zoom(1.0 + event.delta, Some(event.position), cx);
    }

    fn hold(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.dragged = Some(event.position);
        cx.notify();
    }

    fn point(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if let Some(last) = self.dragged {
            if event.pressed_button != Some(MouseButton::Left) {
                self.dragged = None;
                return cx.notify();
            }
            let by = event.position - last;
            self.dragged = Some(event.position);
            return self.slide(by.x.into(), by.y.into(), cx);
        }
        let at = event.position - self.bounds.get().origin;
        self.pointer = self.view().map(|view| view.within(at));
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        match event.keystroke.key.as_str() {
            "+" | "=" => self.zoom(STEP, None, cx),
            "-" => self.zoom(1.0 / STEP, None, cx),
            "0" => self.fit(cx),
            "left" => self.slide(PUSH, 0.0, cx),
            "right" => self.slide(-PUSH, 0.0, cx),
            "up" => self.slide(0.0, PUSH, cx),
            "down" => self.slide(0.0, -PUSH, cx),
            _ => return false,
        }
        true
    }

    fn picture(
        &mut self,
        scale: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Arc<RenderImage>> {
        let wanted = raster::wanted(&self.sheet, scale * window.scale_factor())?;
        if self.wanted.is_none_or(|known| known < wanted) {
            self.wanted = Some(wanted);
            let painted = raster::painted(&self.sheet, wanted, cx)?;
            self.painting = Some(cx.spawn(async move |this, cx| {
                let Some(image) = painted.await else {
                    return;
                };
                let _ = this.update(cx, |large, cx| {
                    if let Some((_, old)) = large.image.replace((wanted, image)) {
                        cx.drop_image(old, None);
                    }
                    cx.notify();
                });
            }));
        }
        self.image.as_ref().map(|(_, image)| Arc::clone(image))
    }

    fn head(&self, scale: f32, cx: &Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let told = &self.sheet.drawing;
        h_flex()
            .flex_none()
            .h(size::SUBBAR)
            .pl(space::S5)
            .pr(space::S3)
            .gap(space::S2)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(space::S3)
                    .child(
                        div()
                            .flex_none()
                            .type_running_head()
                            .child(SharedString::from(told.title.clone())),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .type_meta()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(told.says.clone())),
                    ),
            )
            .child(
                Button::new(ids::LARGE_FIT)
                    .ghost()
                    .xsmall()
                    .label(format!("{}%", (scale * 100.0).round()))
                    .tooltip("Fit to the window")
                    .on_click(cx.listener(|large, _, _, cx| large.fit(cx))),
            )
            .child(menu::button(ids::LARGE_MORE.into(), &self.sheet, true))
            .child(
                Button::new(ids::LARGE_CLOSE)
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .tooltip("Close")
                    .on_click(|_, window, cx| window.close_dialog(cx)),
            )
    }
}

impl Render for Large {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let known = self.figure.clone().zip(self.view());
        let scale = known.as_ref().map_or(1.0, |(_, view)| view.scale);
        let picture = self.picture(scale, window, cx);
        let pointer = self.pointer.filter(|_| self.dragged.is_none());
        let drawn = known.map(|(figure, view)| {
            let part = pointer.and_then(|at| part_at(&figure, at));
            let stop = pointer.and_then(|at| stop_at(&figure, at));
            let stop = stop.and_then(|ix| figure.stops.get(ix)).cloned();
            (figure, view, part, stop)
        });
        let card = drawn.as_ref().and_then(|(figure, view, _, stop)| {
            let card = reading(stop.as_ref()?, figure, view.scale, cx);
            Some(
                div()
                    .absolute()
                    .left(px(view.x))
                    .top(px(view.y))
                    .w(px(figure.width * view.scale))
                    .h(px(figure.height * view.scale))
                    .child(card),
            )
        });
        let (faces, bounds, entity) = (Faces::of(cx), self.bounds.clone(), cx.entity());
        let paper = canvas(
            move |at, window, cx| {
                if bounds.replace(at) != at {
                    window.defer(cx, move |_, cx| entity.update(cx, |_, cx| cx.notify()));
                }
            },
            move |at, (), window, cx| {
                let Some((figure, view, part, stop)) = &drawn else {
                    return;
                };
                let easel = Easel {
                    origin: at.origin + point(px(view.x.round()), px(view.y.round())),
                    scale: view.scale,
                    faces: &faces,
                };
                if let Some(picture) = &picture {
                    let whole = ade_draw::Area::new(0.0, 0.0, figure.width, figure.height);
                    if let Some(dark) = raster::ground(cx) {
                        window.paint_quad(fill(easel.bounds(whole), dark));
                    }
                    raster::paint(picture, easel.bounds(whole), window);
                }
                if let Some(stop) = stop {
                    easel.cross(stop, window, cx);
                }
                let lit = Lit::around(figure, *part);
                let back = cx.look().shares.back;
                let show = |part| Show {
                    ink: lit.share(part, back),
                    drawn: 1.0,
                };
                easel.paint(figure, show, window, cx);
                if let Some(stop) = stop {
                    easel.dots(stop, window, cx);
                }
            },
        )
        .absolute()
        .inset_0();
        let hand = if self.dragged.is_some() {
            CursorStyle::ClosedHand
        } else {
            CursorStyle::OpenHand
        };
        v_flex()
            .id(ids::LARGE)
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|large, event, _, cx| {
                if large.key(event, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(self.head(scale, cx))
            .child(
                div()
                    .id(ids::DRAWING)
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .cursor(hand)
                    .role(Role::Image)
                    .aria_label(self.sheet.spoken.clone())
                    .on_scroll(cx.listener(|large, event, _, cx| large.wheel(event, cx)))
                    .on_pinch(cx.listener(|large, event, _, cx| large.pinch(event, cx)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|large, event, window, cx| large.hold(event, window, cx)),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|large, _, _, cx| {
                            large.dragged = None;
                            cx.notify();
                        }),
                    )
                    .on_mouse_move(cx.listener(|large, event, _, cx| large.point(event, cx)))
                    .child(paper)
                    .children(card),
            )
            .test_support()
    }
}
