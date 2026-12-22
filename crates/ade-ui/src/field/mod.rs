mod rows;
mod zones;

use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::sync::OnceLock;
use std::time::Instant;

use ade_core::EventId;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt, AnyElement, App, Bounds, DispatchPhase, Entity, Font, FontFeatures, Hsla,
    MouseMoveEvent, Pixels, Point, ScrollHandle, SharedString, TestSupportExt, TextAlign, TextRun,
    Window, canvas, div, font, point, px, transparent_black,
};

use crate::ids;
use crate::motion::{now, ticker};
use crate::tokens::{field, mix};
pub use rows::{Glyph, Side, row, scrambled};
pub use zones::{Columns, Zone, beside_nothing, beside_page, beside_text};

const TRAIL_POINTS: usize = 12;
const CELL_ASPECT: f32 = 0.6;
const HALF: f32 = 0.5;
const VISIBLE: f32 = 0.004;

#[derive(Default)]
pub struct Trail {
    epoch: Option<Instant>,
    points: VecDeque<(Point<Pixels>, Instant)>,
    rest: Option<Point<Pixels>>,
    moves: u64,
}

impl Trail {
    fn fresh(&self, at: Instant) -> bool {
        self.points
            .back()
            .is_some_and(|(_, since)| at.saturating_duration_since(*since) < field::TRAIL)
    }

    fn track(&mut self, position: Point<Pixels>, at: Instant) {
        self.points
            .retain(|(_, since)| at.saturating_duration_since(*since) < field::TRAIL);
        self.points.push_back((position, at));
        while self.points.len() > TRAIL_POINTS {
            self.points.pop_front();
        }
        self.rest = Some(position);
        self.moves += 1;
    }

    fn sources(&self, at: Instant) -> Vec<(Point<Pixels>, f32)> {
        let trail = field::TRAIL.as_secs_f32();
        let mut sources: Vec<_> = self
            .points
            .iter()
            .filter_map(|(position, since)| {
                let age = at.saturating_duration_since(*since).as_secs_f32();
                (age < trail).then(|| (*position, 1.0 - age / trail))
            })
            .collect();
        sources.extend(self.rest.map(|position| (position, field::REST)));
        sources
    }
}

struct Scene {
    zones: Vec<Zone>,
    live: bool,
    seconds: f32,
    sources: Vec<(Point<Pixels>, f32)>,
    generation: u64,
    muted: Hsla,
    accent: Hsla,
    face: Font,
    strength: f32,
}

struct Row {
    line: usize,
    zone: Zone,
    top: f32,
}

struct Frame {
    origin: Point<Pixels>,
    cell: f32,
}

fn set(zones: Vec<Zone>, live: bool, epoch: Instant, cx: &App) -> Scene {
    let theme = cx.theme();
    let mut face = font(theme.mono_font_family.clone());
    face.features = FontFeatures::disable_ligatures();
    Scene {
        zones,
        live: live && !cx.reduce_motion(),
        seconds: now(cx).saturating_duration_since(epoch).as_secs_f32(),
        sources: Vec::new(),
        generation: 0,
        muted: theme.muted_foreground,
        accent: theme.ring,
        face,
        strength: field::OPACITY,
    }
}

pub fn corner(
    list: ScrollHandle,
    live: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let begun = now(cx);
    let epoch = *window
        .use_keyed_state(ids::FIELD_CORNER, cx, |_, _| begun)
        .read(cx);
    let mut scene = set(Vec::new(), live, epoch, cx);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let Some(listed) = list.bounds_for_item(0) else {
                return;
            };
            let above = f32::from(listed.bottom() - bounds.origin.y);
            let free = f32::from(bounds.size.height) - above;
            if free < f32::from(field::LINE) * 2. {
                return;
            }
            let margin = f32::from(field::MARGIN);
            scene.zones.push(Zone {
                side: Side::Left,
                from: margin,
                to: f32::from(bounds.size.width) - margin,
                above,
                dawn: f32::from(field::DAWN),
                fade: f32::from(field::FADE),
            });
            scene.paint(bounds, window, cx);
        },
    )
    .absolute()
    .inset_0()
}

pub fn chapter(of: EventId, live: bool, cx: &App) -> AnyElement {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    let epoch = *EPOCH.get_or_init(|| now(cx));
    let mut scene = set(Vec::new(), live, epoch, cx);
    scene.strength = field::CHAPTER;
    if scene.live {
        scene.muted = scene.accent;
    }
    let ticking = scene.live;
    let line = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let frame = scene.frame(bounds, window);
            let zone = Zone::across(bounds.size.width);
            let cells = (f32::from(bounds.size.width) / frame.cell) as usize;
            let at = Row {
                line: 0,
                zone,
                top: (f32::from(bounds.size.height - field::LINE) * HALF).round(),
            };
            scene.paint_row(&rows::chapter(of, cells), &at, &frame, window, cx);
        },
    )
    .size_full();
    let layer = div().size_full().child(line);
    if ticking {
        layer
            .with_animation(ids::chapter(of), ticker(field::PERIOD), |layer, _| layer)
            .into_any_element()
    } else {
        layer.into_any_element()
    }
}

pub fn field(zones: Vec<Zone>, live: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let calm = cx.reduce_motion();
    let trail = window.use_keyed_state(ids::FIELD_TRAIL, cx, |_, _| Trail::default());
    let at = now(cx);
    let epoch = trail.update(cx, |trail, _| *trail.epoch.get_or_insert(at));
    let mut scene = set(zones, live, epoch, cx);
    let mut fresh = false;
    if !calm {
        let trail = trail.read(cx);
        scene.sources = trail.sources(at);
        scene.generation = trail.moves / 2;
        fresh = trail.fresh(at);
    }
    let ticking = scene.live || fresh;
    let listener = (!calm).then_some(trail);
    let layer = div()
        .id(ids::FIELD)
        .absolute()
        .inset_0()
        .child(
            canvas(
                move |_, _, _| scene,
                move |bounds, scene, window, cx| {
                    scene.paint(bounds, window, cx);
                    if let Some(trail) = listener {
                        listen(bounds, scene.zones, trail, window);
                    }
                },
            )
            .size_full(),
        )
        .test_support();
    if ticking {
        layer
            .with_animation(ids::FIELD_TICK, ticker(field::PERIOD), |layer, _| layer)
            .into_any_element()
    } else {
        layer.into_any_element()
    }
}

fn listen(bounds: Bounds<Pixels>, zones: Vec<Zone>, trail: Entity<Trail>, window: &mut Window) {
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let at = now(cx);
        let across = f32::from(event.position.x - bounds.origin.x);
        let inside =
            bounds.contains(&event.position) && zones.iter().any(|zone| zone.holds(across));
        trail.update(cx, |trail, cx| {
            let resting = !trail.fresh(at);
            if inside {
                trail.track(event.position, at);
                if resting {
                    cx.notify();
                }
            } else if trail.rest.take().is_some() {
                cx.notify();
            }
        });
    });
}

impl Scene {
    fn frame(&self, bounds: Bounds<Pixels>, window: &Window) -> Frame {
        let text = window.text_system();
        let cell = text
            .advance(text.resolve_font(&self.face), field::FONT, 'm')
            .map_or(field::FONT * CELL_ASPECT, |advance| advance.width);
        Frame {
            origin: bounds.origin,
            cell: f32::from(cell).max(1.0),
        }
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let frame = self.frame(bounds, window);
        let line = f32::from(field::LINE);
        let lines = (f32::from(bounds.size.height) / line).max(0.0) as usize;
        for index in 0..lines {
            for zone in &self.zones {
                let cells = ((zone.to - zone.from) / frame.cell).max(0.0) as usize;
                let glyphs = row(index, zone.side, cells);
                if glyphs.is_empty() {
                    continue;
                }
                let at = Row {
                    line: index,
                    zone: *zone,
                    top: index as f32 * line,
                };
                self.paint_row(&glyphs, &at, &frame, window, cx);
            }
        }
    }

    fn paint_row(
        &self,
        glyphs: &[Glyph],
        at: &Row,
        frame: &Frame,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (Some(first), Some(last)) = (glyphs.first(), glyphs.last()) else {
            return;
        };
        let mut text = String::new();
        let mut runs: Vec<TextRun> = Vec::new();
        let mut pending = glyphs.iter().peekable();
        for column in first.column..=last.column {
            let (ch, color) = match pending.next_if(|glyph| glyph.column == column) {
                Some(glyph) => self.look(glyph, at, frame),
                None => (' ', transparent_black()),
            };
            text.push(ch);
            runs.push(TextRun {
                len: ch.len_utf8(),
                font: self.face.clone(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        }
        let cell = px(frame.cell);
        let origin = point(
            frame.origin.x + px(at.zone.from + first.column as f32 * frame.cell),
            frame.origin.y + px(at.top),
        );
        let shaped = window.text_system().clone().shape_line(
            SharedString::from(text),
            field::FONT,
            &runs,
            Some(cell),
        );
        if let Err(error) = shaped.paint(origin, field::LINE, TextAlign::Left, None, window, cx) {
            tracing::debug!(%error, "a background line was not painted");
        }
    }

    fn look(&self, glyph: &Glyph, at: &Row, frame: &Frame) -> (char, Hsla) {
        let left = at.zone.from + glyph.column as f32 * frame.cell;
        let fade = at.zone.ink(left + frame.cell * HALF) * at.zone.rise(at.top);
        let center = point(
            frame.origin.x + px(left + frame.cell * HALF),
            frame.origin.y + px(at.top + f32::from(field::LINE) * HALF),
        );
        let heat = self.heat(center);
        let wave = if self.live {
            let turn = TAU * self.seconds / (field::PERIOD.as_secs_f32() * glyph.period);
            1.0 - field::PULSE + field::PULSE * (HALF + HALF * (turn + glyph.phase).sin())
        } else {
            1.0 - field::PULSE * HALF
        };
        let alpha =
            (self.strength * glyph.base * wave + heat * field::GLOW).min(field::CEILING) * fade;
        if alpha < VISIBLE {
            return (glyph.ch, transparent_black());
        }
        let ch = if heat > field::SCRAMBLE {
            scrambled(at.line, at.zone.side, glyph.column, self.generation)
        } else {
            glyph.ch
        };
        (
            ch,
            mix(self.muted, self.accent, heat * field::TINT).opacity(alpha),
        )
    }

    fn heat(&self, center: Point<Pixels>) -> f32 {
        let radius = f32::from(field::RADIUS);
        self.sources
            .iter()
            .map(|(source, strength)| {
                let dx = f32::from(center.x - source.x);
                let dy = f32::from(center.y - source.y);
                let near = (1.0 - (dx * dx + dy * dy).sqrt() / radius).max(0.0);
                near * near * strength
            })
            .fold(0.0, f32::max)
    }
}
