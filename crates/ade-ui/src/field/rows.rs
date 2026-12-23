use std::f32::consts::TAU;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::tokens::field;

const TOKENS: [&str; 44] = [
    "fn", "let", "mut", "impl", "pub", "struct", "match", "=>", "->", "::", "{", "}", "(", ")",
    "[", "]", "<", ">", "=", ";", "&", "|", "?", "async", "await", "self", "Ok", "Some", "use",
    "mod", "if", "else", "for", "in", "0", "1", "42", "forge()", "temper", "chisel", "λ", "→",
    "Vec<u8>", "&str",
];
const SCRAMBLE: [char; 21] = [
    '{', '}', '<', '>', '=', ';', '(', ')', '[', ']', '&', '|', '#', '*', '+', '~', '/', 'λ', '→',
    '0', '1',
];
const SALT: u64 = 0x5553_5441;
const UNIT_SHIFT: u32 = 40;
const UNIT_SCALE: f32 = 16_777_216.0;
const HALF: f32 = 0.5;
const MIN_CELLS: usize = 4;
const INDENT_STEPS: usize = 8;
const INDENT_WIDTH: usize = 2;
const MIN_LENGTH: f32 = 0.25;
const GAP_CHANCE: f32 = 0.2;
const GAP_MIN: usize = 2;
const GAP_SPREAD: usize = 4;
const BASE_MIN: f32 = 0.55;
const PHASE_JITTER: f32 = 1.6;
const PERIOD_MIN: f32 = 0.6;
const PERIOD_SPREAD: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

pub struct Glyph {
    pub column: usize,
    pub word: (usize, usize),
    pub ch: char,
    pub base: f32,
    pub phase: f32,
    pub period: f32,
}

fn hash(parts: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    parts.hash(&mut hasher);
    hasher.finish()
}

fn unit(bits: u64) -> f32 {
    (bits >> UNIT_SHIFT) as f32 / UNIT_SCALE
}

fn index(bits: u64, len: usize) -> usize {
    usize::try_from(bits % len.max(1) as u64).unwrap_or(0)
}

pub fn row(line: usize, side: Side, cells: usize) -> Vec<Glyph> {
    let seed = hash((SALT, line, side));
    if cells < MIN_CELLS || unit(seed) >= field::DENSITY {
        return Vec::new();
    }
    let indent = index(hash((seed, 1)), INDENT_STEPS) * INDENT_WIDTH;
    let share = MIN_LENGTH + (1.0 - MIN_LENGTH) * unit(hash((seed, 2)));
    let end = cells.min(indent + (share * cells as f32) as usize);
    written(seed, indent, end, cells)
}

fn written(seed: u64, indent: usize, end: usize, cells: usize) -> Vec<Glyph> {
    let mut glyphs = Vec::new();
    let mut at = indent;
    let mut word = 0_usize;
    while at < end {
        let token = TOKENS[index(hash((seed, 3, word)), TOKENS.len())];
        if at + token.chars().count() > cells {
            break;
        }
        let phase = unit(hash((seed, 4, word))) * TAU;
        let whole = (at, at + token.chars().count());
        for ch in token.chars() {
            glyphs.push(Glyph {
                column: at,
                word: whole,
                ch,
                base: BASE_MIN + (1.0 - BASE_MIN) * unit(hash((seed, 5, at))),
                phase: phase + (unit(hash((seed, 6, at))) - HALF) * PHASE_JITTER,
                period: PERIOD_MIN + PERIOD_SPREAD * unit(hash((seed, 7, at))),
            });
            at += 1;
        }
        at += if unit(hash((seed, 8, word))) < GAP_CHANCE {
            GAP_MIN + index(hash((seed, 9, word)), GAP_SPREAD)
        } else {
            1
        };
        word += 1;
    }
    glyphs
}

pub fn scrambled(line: usize, side: Side, column: usize, generation: u64) -> char {
    SCRAMBLE[index(hash((SALT, line, side, column, generation)), SCRAMBLE.len())]
}
