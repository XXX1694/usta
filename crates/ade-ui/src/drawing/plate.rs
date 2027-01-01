use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_draw::{Body, Figure, Part, Point as Spot};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Context, ElementId, EventEmitter, HighlightStyle,
    MouseMoveEvent, Pixels, Role, StyledText, Task, TestSupportExt, Window, canvas, div, px,
};

use super::laid::{Laying, Sheet, guesses, lay};
use super::lit::{Lit, part_at, stop_at};
use super::paint::{Easel, Show};
use super::reading::reading;
use super::ruler::Faces;
use super::{Opens, ink, menu, raster, refused};
use crate::ids;
use crate::look::ActiveLook as _;
use crate::motion::{self, progress};
use crate::tokens::{Type, drawing, ease_out, motion as timing, space};

pub(crate) struct Grown;

pub(crate) struct Plate {
    id: ElementId,
    sheet: Sheet,
    opens: Option<Opens>,
    room: f32,
    figure: Option<Arc<Figure>>,
    laying: Option<Task<()>>,
    arrives: bool,
    begins: Option<Instant>,
    lit: (Option<Part>, Option<Part>),
    turned: Option<Instant>,
    stop: Option<usize>,
    raster: raster::Raster,
    tells_why: bool,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<Grown> for Plate {}

pub(super) fn arrival(sheet: &Sheet) -> Duration {
    match sheet.drawing.body {
        Body::Picture(_) => timing::DEVELOP,
        _ => drawing::LINES_AFTER + drawing::LINES,
    }
}

pub(super) fn shown(figure: &Figure, part: Part, elapsed: Duration) -> Show {
    let share = |after: Duration, length: Duration| {
        let passed = elapsed.saturating_sub(after).as_secs_f32();
        ease_out(passed / length.as_secs_f32())
    };
    let is_line = matches!(part, Part::Edge(_) | Part::Series(_));
    if is_line {
        let drawn = share(drawing::LINES_AFTER, drawing::LINES);
        return Show { ink: 1.0, drawn };
    }
    let place = match part {
        Part::Node(ix) => ix as f32 / figure.spots.len().max(1) as f32,
        _ => 0.0,
    };
    let after = drawing::NODES.mul_f32(place * 0.5);
    Show {
        ink: share(after, drawing::NODES.mul_f32(0.5)),
        drawn: 1.0,
    }
}

impl Plate {
    pub(crate) fn new(id: ElementId, sheet: Sheet, arrives: bool, cx: &mut Context<Self>) -> Self {
        cx.on_release(|plate, cx| {
            plate.raster.forget(cx);
            if let Some(laying) = plate.laying.take() {
                laying.detach();
            }
        })
        .detach();
        let mut raster = raster::Raster::default();
        raster.recalls(&sheet, cx);
        Self {
            id,
            sheet,
            opens: None,
            room: 0.0,
            figure: None,
            laying: None,
            arrives,
            begins: None,
            lit: (None, None),
            turned: None,
            stop: None,
            raster,
            tells_why: false,
            bounds: Rc::default(),
        }
    }

    pub(crate) fn opening(mut self, opens: Opens) -> Self {
        self.opens = Some(opens);
        self
    }

    pub(super) fn raster(&mut self) -> &mut raster::Raster {
        &mut self.raster
    }

    pub(crate) fn show(&mut self, sheet: Sheet, cx: &mut Context<Self>) {
        if self.sheet == sheet {
            return;
        }
        self.sheet = sheet;
        self.arrives = true;
        self.lit = (None, None);
        self.stop = None;
        self.raster.forget(cx);
        self.raster.recalls(&self.sheet, cx);
        self.tells_why = false;
        self.lay_out(cx);
        cx.notify();
    }

    pub(crate) fn fit(&mut self, room: f32, cx: &mut Context<Self>) {
        if self.room != room {
            self.room = room;
            self.lay_out(cx);
        }
    }

    fn lay_out(&mut self, cx: &mut Context<Self>) {
        self.laying = None;
        match lay(&self.sheet, self.room, cx) {
            Laying::Done(figure) => self.take(figure, cx),
            Laying::Soon(soon) => {
                self.laying = Some(cx.spawn(async move |this, cx| {
                    let figure = soon.await;
                    let _ = this.update(cx, |plate, cx| {
                        plate.take(figure, cx);
                        cx.emit(Grown);
                        cx.notify();
                    });
                }));
            }
        }
    }

    fn take(&mut self, figure: Arc<Figure>, cx: &App) {
        self.figure = Some(figure);
        if std::mem::take(&mut self.arrives) && !cx.reduce_motion() {
            self.begins = Some(motion::now(cx));
        }
    }

    fn scale(&self, figure: &Figure) -> f32 {
        (self.room / figure.width.max(1.0)).min(1.0)
    }

    fn point_at(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(figure) = self.figure.clone() else {
            return;
        };
        let bounds = self.bounds.get();
        let scale = self.scale(&figure);
        let at = event.position - bounds.origin;
        let at = Spot::new(f32::from(at.x) / scale, f32::from(at.y) / scale);
        self.point(part_at(&figure, at), stop_at(&figure, at), cx);
    }

    fn point(&mut self, part: Option<Part>, stop: Option<usize>, cx: &mut Context<Self>) {
        if self.lit.0 != part {
            self.lit = (part, self.lit.0);
            self.turned = Some(motion::now(cx));
            cx.notify();
        }
        if self.stop != stop {
            self.stop = stop;
            cx.notify();
        }
    }

    fn elapsed(&self, window: &Window, cx: &App) -> Option<Duration> {
        let elapsed = motion::now(cx).saturating_duration_since(self.begins?);
        if cx.reduce_motion() || elapsed >= arrival(&self.sheet) {
            return None;
        }
        window.request_animation_frame();
        Some(elapsed)
    }

    fn drawn(
        &mut self,
        figure: &Arc<Figure>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scale = self.scale(figure);
        let (wide, tall) = (px(figure.width * scale), px(figure.height * scale));
        let elapsed = self.elapsed(window, cx);
        let picture = self.raster.of(&self.sheet, scale, window, cx);
        let turned = progress(true, self.turned, timing::FAST, window, cx);
        let now = Lit::around(figure, self.lit.0);
        let was = Lit::around(figure, self.lit.1);
        let faces = Faces::of(cx);
        let (own, bounds) = (Arc::clone(figure), self.bounds.clone());
        let stop = self.stop.and_then(|ix| figure.stops.get(ix)).cloned();
        let crossed = stop.clone();
        let develop = elapsed.map_or(1.0, |elapsed| {
            ease_out(elapsed.as_secs_f32() / timing::DEVELOP.as_secs_f32())
        });
        div()
            .relative()
            .w(wide)
            .h(tall)
            .children(picture.map(|picture| raster::shown(picture, develop)))
            .child(
                canvas(
                    move |at, _, _| bounds.set(at),
                    move |at, (), window, cx| {
                        let easel = Easel {
                            origin: at.origin.map(|side| side.round()),
                            scale,
                            faces: &faces,
                        };
                        if let Some(stop) = &crossed {
                            easel.cross(stop, window, cx);
                        }
                        let back = cx.look().shares.back;
                        let show = |part: Part| {
                            let mut show = match elapsed {
                                Some(elapsed) => shown(&own, part, elapsed),
                                None => Show::WHOLE,
                            };
                            let share = was.share(part, back);
                            show.ink *= share + (now.share(part, back) - share) * turned;
                            show
                        };
                        easel.paint(&own, show, window, cx);
                        if let Some(stop) = &crossed {
                            easel.dots(stop, window, cx);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children(menu::places(
                &self.id,
                &self.sheet,
                figure,
                scale,
                self.opens.as_ref(),
            ))
            .children(stop.map(|stop| reading(&stop, figure, scale, cx)))
            .into_any_element()
    }

    fn caption(&self, cx: &App) -> Option<AnyElement> {
        let drawing = &self.sheet.drawing;
        let title = drawing.title.trim_end_matches('.');
        let text = match (title.is_empty(), drawing.says.is_empty()) {
            (true, true) => return None,
            (false, true) => title.to_owned(),
            (true, false) => drawing.says.clone(),
            (false, false) => format!("{title}. {}", drawing.says),
        };
        let bright = HighlightStyle {
            color: Some(ink::ink(ade_draw::Ink::Text, cx)),
            ..HighlightStyle::default()
        };
        Some(
            div()
                .flex_1()
                .min_w_0()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(StyledText::new(text).with_highlights([(0..title.len(), bright)]))
                .into_any_element(),
        )
    }
}

impl Render for Plate {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(figure) = self.figure.clone() else {
            guesses(cx);
            return div()
                .w_full()
                .h(self.sheet.guess(self.room))
                .into_any_element();
        };
        let refused = self.raster.refused();
        let drawn = match &refused {
            Some(why) => {
                let turns = cx.listener(|plate, _: &ClickEvent, _, cx| {
                    plate.tells_why = !plate.tells_why;
                    cx.notify();
                });
                refused::told(&self.id, why, self.tells_why, turns, cx)
            }
            None => self.drawn(&figure, window, cx),
        };
        let sheet = self.sheet.clone();
        let name = self.sheet.spoken.clone();
        let more = div()
            .flex_none()
            .invisible()
            .group_hover(ids::DRAWING, |more| more.visible())
            .when(refused.is_none(), |more| {
                more.child(menu::more(&self.id, &self.sheet))
            });
        let foot = match self.caption(cx) {
            Some(caption) => h_flex()
                .w_full()
                .items_start()
                .pt(drawing::CAPTION)
                .gap(space::S2)
                .child(caption)
                .child(more),
            None => more.absolute().top_0().right_0(),
        };
        let plate = v_flex()
            .id(self.id.clone())
            .relative()
            .w_full()
            .group(ids::DRAWING)
            .role(Role::Image)
            .aria_label(name);
        let plate = match refused {
            Some(_) => plate,
            None => plate
                .cursor_pointer()
                .on_mouse_move(cx.listener(|plate, event, _, cx| plate.point_at(event, cx)))
                .on_hover(cx.listener(|plate, on: &bool, _, cx| {
                    if !on {
                        plate.point(None, None, cx);
                    }
                }))
                .on_click(move |_, window, cx| super::open_large(&sheet, window, cx)),
        };
        plate
            .child(drawn)
            .child(foot)
            .test_support()
            .into_any_element()
    }
}
