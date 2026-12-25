mod seed;
mod shape;

use std::rc::Rc;

use ade_release::Release;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Hsla, PathBuilder, Pixels, Point, Window, canvas, div, point,
};

use self::seed::Traits;
use self::shape::{Barb, HIGH, Shape, Spot, Tone};
use crate::fill;
use crate::look::ActiveLook as _;
use crate::pulse::in_time;
use crate::tokens::feather::OUTLINE;
use crate::tokens::motion::WAVE;

const BREAKS_AT: f32 = 0.6;
const BROKEN_OFF: Spot = (5.5, 1.5);
const QUILL: Spot = (14.0, 88.0);
const LEANS: f32 = 45.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mood {
    #[default]
    Whole,
    Filled(f32),
    Checked,
    Broken(f32),
    Falls(f32),
}

#[derive(Clone, Copy)]
struct Ink {
    bright: Hsla,
    quiet: Hsla,
    bare: Hsla,
}

#[derive(Clone, Copy)]
struct Look {
    grown: f32,
    lit: Option<f32>,
    is_broken: bool,
    tilt: f32,
}

impl Ink {
    fn of(cx: &App) -> Self {
        Self {
            bright: cx.theme().foreground,
            quiet: fill::idle(cx),
            bare: cx.look().drawn.edge,
        }
    }

    fn seen(self, share: f32) -> Self {
        Self {
            bright: self.bright.opacity(share),
            quiet: self.quiet.opacity(share),
            bare: self.bare.opacity(share),
        }
    }
}

impl From<Mood> for Look {
    fn from(mood: Mood) -> Self {
        let whole = Self {
            grown: 1.0,
            lit: None,
            is_broken: false,
            tilt: 0.0,
        };
        let filled = |share: f32| Self {
            grown: share.clamp(0.0, 1.0),
            ..whole
        };
        match mood {
            Mood::Whole | Mood::Checked => whole,
            Mood::Filled(share) => filled(share),
            Mood::Broken(share) => Self {
                is_broken: true,
                ..filled(share)
            },
            Mood::Falls(tilt) => Self { tilt, ..whole },
        }
    }
}

impl Look {
    fn tone(&self, barb: &Barb) -> Tone {
        match self.lit {
            Some(lit) if barb.middle() <= lit => Tone::Bright,
            Some(_) => Tone::Quiet,
            None => barb.tone,
        }
    }

    fn stands(&self, barb: &Barb, spot: Spot) -> Spot {
        match self.is_broken && barb.middle() > BREAKS_AT {
            true => (spot.0 + BROKEN_OFF.0, spot.1 + BROKEN_OFF.1),
            false => spot,
        }
    }
}

pub fn feather(release: &Release, extent: Pixels, mood: Mood, cx: &App) -> AnyElement {
    let shape = Rc::new(Shape::of(&Traits::of(release), f32::from(extent)));
    let (ink, look) = (Ink::of(cx), Look::from(mood));
    if mood != Mood::Checked || cx.reduce_motion() {
        return drawn(shape, extent, ink, look).into_any_element();
    }
    let waves = in_time(WAVE, move |at| {
        let look = Look {
            lit: Some(at),
            ..look
        };
        drawn(shape, extent, ink, look).into_any_element()
    });
    waves.into_any_element()
}

pub fn paint_at(
    release: &Release,
    bounds: Bounds<Pixels>,
    mood: Mood,
    seen: f32,
    window: &mut Window,
    cx: &App,
) {
    let shape = Shape::of(&Traits::of(release), f32::from(bounds.size.width));
    let ink = Ink::of(cx).seen(seen);
    paint(&shape, bounds, ink, Look::from(mood), window);
}

fn drawn(shape: Rc<Shape>, extent: Pixels, ink: Ink, look: Look) -> impl IntoElement + use<> {
    let painted = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint(&shape, bounds, ink, look, window),
    );
    div().flex_none().size(extent).child(painted.size(extent))
}

fn paint(shape: &Shape, bounds: Bounds<Pixels>, ink: Ink, look: Look, window: &mut Window) {
    Place::of(bounds, look.tilt).whole(shape, ink, look, window);
}

#[derive(Clone, Copy)]
pub struct Perched {
    pub root: Point<Pixels>,
    pub side: Pixels,
    pub points: f32,
    pub is_chosen: bool,
}

pub fn paint_perched(release: &Release, perched: Perched, window: &mut Window, cx: &App) {
    let shape = Shape::of(&Traits::of(release), f32::from(perched.side));
    let place = Place {
        stands: perched.root,
        pivot: QUILL,
        scale: f32::from(perched.side) / HIGH,
        turned: (LEANS - perched.points).to_radians().sin_cos(),
    };
    let ink = match perched.is_chosen {
        true => Ink::of(cx),
        false => Ink {
            bright: fill::idle(cx),
            quiet: fill::off(cx),
            bare: cx.look().drawn.edge,
        },
    };
    let barbs = shape.barbs.iter().map(|barb| barb.grown(1.0));
    let outlines = barbs.chain([shape.stem.clone()]).collect();
    place.outline(outlines, cx.theme().background, window);
    place.whole(&shape, ink, Look::from(Mood::Whole), window);
}

struct Place {
    stands: Point<Pixels>,
    pivot: Spot,
    scale: f32,
    turned: (f32, f32),
}

impl Place {
    fn of(bounds: Bounds<Pixels>, tilt: f32) -> Self {
        Self {
            stands: bounds.center(),
            pivot: (HIGH / 2.0, HIGH / 2.0),
            scale: f32::from(bounds.size.width) / HIGH,
            turned: tilt.to_radians().sin_cos(),
        }
    }

    fn at(&self, (x, y): Spot) -> Point<Pixels> {
        let (across, down) = (x - self.pivot.0, y - self.pivot.1);
        let (across, down) = (across * self.scale, down * self.scale);
        let (sin, cos) = self.turned;
        let turned = (across * cos - down * sin, across * sin + down * cos);
        self.stands + point(turned.0.into(), turned.1.into())
    }

    fn whole(&self, shape: &Shape, ink: Ink, look: Look, window: &mut Window) {
        let outlines = |tone: Option<Tone>, share: f32| -> Vec<Vec<Spot>> {
            let barbs = shape.barbs.iter();
            let meant = barbs.filter(|barb| tone.is_none_or(|tone| look.tone(barb) == tone));
            let stands = |barb: &Barb| {
                let spots = barb.grown(share).into_iter();
                spots.map(|spot| look.stands(barb, spot)).collect()
            };
            meant.map(stands).collect()
        };
        if look.grown < 1.0 {
            self.fill(outlines(None, 1.0), ink.bare, window);
        }
        if look.grown > 0.0 {
            self.fill(outlines(Some(Tone::Quiet), look.grown), ink.quiet, window);
            self.fill(outlines(Some(Tone::Bright), look.grown), ink.bright, window);
        }
        self.fill(vec![shape.stem.clone()], ink.bright, window);
    }

    fn outline(&self, outlines: Vec<Vec<Spot>>, ink: Hsla, window: &mut Window) {
        self.trace(outlines, || PathBuilder::stroke(OUTLINE), ink, window);
    }

    fn fill(&self, outlines: Vec<Vec<Spot>>, ink: Hsla, window: &mut Window) {
        self.trace(outlines, PathBuilder::fill, ink, window);
    }

    fn trace(
        &self,
        outlines: Vec<Vec<Spot>>,
        begun: impl Fn() -> PathBuilder,
        ink: Hsla,
        window: &mut Window,
    ) {
        for outline in outlines {
            let mut spots = outline.into_iter().map(|spot| self.at(spot));
            let Some(first) = spots.next() else { continue };
            let mut path = begun();
            path.move_to(first);
            spots.for_each(|spot| path.line_to(spot));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
    }
}
