mod page;
mod rows;
mod zones;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::ops::Range;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, DispatchPhase, Entity, Font, FontFeatures, Hsla, MouseMoveEvent,
    Pixels, Point, ShapedLine, SharedString, TestSupportExt, TextAlign, TextRun, Window, canvas,
    div, font, point, px, transparent_black,
};

use crate::ids;
use crate::look::ActiveLook as _;
use crate::motion::now;
use crate::pulse;
use crate::tokens::{field, mix, size};
use page::{Ground, Inks, Lines, Page, Written};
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
    page: Rc<RefCell<Page>>,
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
    foot: Pixels,
    live: bool,
    seconds: f32,
    sources: Vec<(Point<Pixels>, f32)>,
    generation: u64,
    muted: Hsla,
    accent: Hsla,
    face: Font,
    strength: f32,
    glow: f32,
    page: Rc<RefCell<Page>>,
}

struct Frame {
    origin: Point<Pixels>,
    cell: f32,
    quiet: Hsla,
}

pub fn whole_lines(height: Pixels, foot: Pixels) -> Range<usize> {
    let line = f32::from(field::LINE);
    let first = (f32::from(size::HEAD) / line).ceil() as usize;
    let end = (f32::from(height - foot) / line).max(0.0) as usize;
    first..end.max(first)
}

fn top(row: &Written) -> f32 {
    row.line as f32 * f32::from(field::LINE)
}

fn set(zones: Vec<Zone>, foot: Pixels, live: bool, trail: (Instant, &Trail), cx: &App) -> Scene {
    let (epoch, trail) = trail;
    let theme = cx.theme();
    let look = &cx.look().field;
    let mut face = font(theme.mono_font_family.clone());
    face.features = FontFeatures::disable_ligatures();
    Scene {
        zones,
        foot,
        live: live && !cx.reduce_motion(),
        seconds: now(cx).saturating_duration_since(epoch).as_secs_f32(),
        sources: Vec::new(),
        generation: 0,
        muted: theme.muted_foreground,
        accent: theme.ring,
        face,
        strength: look.strength,
        glow: look.glow,
        page: Rc::clone(&trail.page),
    }
}

pub fn field(
    zones: Vec<Zone>,
    foot: Pixels,
    live: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let calm = cx.reduce_motion();
    let trail = window.use_keyed_state(ids::FIELD_TRAIL, cx, |_, _| Trail::default());
    let at = now(cx);
    let epoch = trail.update(cx, |trail, _| *trail.epoch.get_or_insert(at));
    let mut scene = set(zones, foot, live, (epoch, trail.read(cx)), cx);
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
        pulse::go_along(window, cx);
    }
    layer.into_any_element()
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
            quiet: mix(self.muted, self.accent, 0.0),
        }
    }

    fn inks(&self) -> Inks {
        Inks {
            muted: self.muted,
            accent: self.accent,
            face: self.face.clone(),
            strength: self.strength,
            glow: self.glow,
        }
    }

    fn lines(&self, bounds: Bounds<Pixels>, window: &Window) -> Lines {
        let frame = self.frame(bounds, window);
        let shaped = |rows: &[Written]| {
            let lines = rows.iter().map(|row| self.shaped(row, &frame, window));
            Rc::new(lines.collect::<Vec<_>>())
        };
        let mut page = self.page.borrow_mut();
        page.turns_to(Ground {
            lines: whole_lines(bounds.size.height, self.foot),
            zones: self.zones.clone(),
            cell: frame.cell,
        });
        match self.live || !self.sources.is_empty() {
            true => shaped(page.rows()),
            false => page.at_rest(self.inks(), shaped),
        }
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        for (at, line) in self.lines(bounds, window).iter() {
            let at = bounds.origin + *at;
            if let Err(error) = line.paint(at, field::LINE, TextAlign::Left, None, window, cx) {
                tracing::debug!(%error, "a background line was not painted");
            }
        }
    }

    fn shaped(&self, row: &Written, frame: &Frame, window: &Window) -> (Point<Pixels>, ShapedLine) {
        let first = row.glyphs.first().map_or(0, |glyph| glyph.column);
        let (text, runs) = self.written(row, frame);
        let shaped = window.text_system().shape_line(
            SharedString::from(text),
            field::FONT,
            &runs,
            Some(px(frame.cell)),
        );
        let left = px(row.zone.from + first as f32 * frame.cell);
        (point(left, px(top(row))), shaped)
    }

    fn written(&self, row: &Written, frame: &Frame) -> (String, Vec<TextRun>) {
        let mut text = String::new();
        let mut runs: Vec<TextRun> = Vec::new();
        let (Some(first), Some(last)) = (row.glyphs.first(), row.glyphs.last()) else {
            return (text, runs);
        };
        let mut pending = row.glyphs.iter().peekable();
        for column in first.column..=last.column {
            let (ch, color) = match pending.next_if(|glyph| glyph.column == column) {
                Some(glyph) => self.look(glyph, row, frame),
                None => (' ', transparent_black()),
            };
            text.push(ch);
            match runs.last_mut() {
                Some(run) if run.color == color => run.len += ch.len_utf8(),
                _ => runs.push(TextRun {
                    len: ch.len_utf8(),
                    font: self.face.clone(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }),
            }
        }
        (text, runs)
    }

    fn look(&self, glyph: &Glyph, at: &Written, frame: &Frame) -> (char, Hsla) {
        let left = at.zone.from + glyph.column as f32 * frame.cell;
        let fade = at.zone.ink_of_a_word(glyph.word, frame.cell);
        let center = point(
            frame.origin.x + px(left + frame.cell * HALF),
            frame.origin.y + px(top(at) + f32::from(field::LINE) * HALF),
        );
        let heat = self.heat(center);
        let wave = if self.live {
            let turn = TAU * self.seconds / (field::PERIOD.as_secs_f32() * glyph.period);
            1.0 - field::PULSE + field::PULSE * (HALF + HALF * (turn + glyph.phase).sin())
        } else {
            1.0 - field::PULSE * HALF
        };
        let alpha =
            (self.strength * glyph.base * wave + heat * self.glow).min(field::CEILING) * fade;
        if alpha < VISIBLE {
            return (glyph.ch, transparent_black());
        }
        let ch = if heat > field::SCRAMBLE {
            scrambled(at.line, at.zone.side, glyph.column, self.generation)
        } else {
            glyph.ch
        };
        let ink = match heat > 0.0 {
            true => mix(self.muted, self.accent, heat * field::TINT),
            false => frame.quiet,
        };
        (ch, ink.opacity(alpha))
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

#[cfg(test)]
mod tests;
