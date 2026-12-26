use std::ops::Range;
use std::rc::Rc;

use gpui_kit::{Font, Hsla, Pixels, Point, ShapedLine};

use super::rows::{Glyph, row};
use super::zones::Zone;

pub(super) type Lines = Rc<Vec<(Point<Pixels>, ShapedLine)>>;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Ground {
    pub lines: Range<usize>,
    pub zones: Vec<Zone>,
    pub cell: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Inks {
    pub muted: Hsla,
    pub accent: Hsla,
    pub face: Font,
    pub strength: f32,
    pub glow: f32,
}

pub(super) struct Written {
    pub line: usize,
    pub zone: Zone,
    pub glyphs: Vec<Glyph>,
}

#[derive(Default)]
pub(super) struct Page {
    ground: Option<Ground>,
    rows: Vec<Written>,
    still: Option<(Inks, Lines)>,
}

impl Page {
    pub fn turns_to(&mut self, ground: Ground) {
        if self.ground.as_ref() == Some(&ground) {
            return;
        }
        self.still = None;
        self.rows.clear();
        for line in ground.lines.clone() {
            for zone in &ground.zones {
                let cells = ((zone.to - zone.from) / ground.cell).max(0.0) as usize;
                let glyphs = row(line, zone.side, cells);
                if !glyphs.is_empty() {
                    let zone = *zone;
                    self.rows.push(Written { line, zone, glyphs });
                }
            }
        }
        self.ground = Some(ground);
    }

    pub fn rows(&self) -> &[Written] {
        &self.rows
    }

    pub fn at_rest(&mut self, inks: Inks, shaped: impl FnOnce(&[Written]) -> Lines) -> Lines {
        if let Some((known, lines)) = &self.still
            && *known == inks
        {
            return Rc::clone(lines);
        }
        let lines = shaped(&self.rows);
        self.still = Some((inks, Rc::clone(&lines)));
        lines
    }
}
