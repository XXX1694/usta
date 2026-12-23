use crate::figure::Face;
use crate::model::{Sequence, Step};
use crate::ruler::{Ruler, wrap};

use super::{BOX, PAD, SIGN, TURN};

const APART: f32 = 20.0;

pub(super) struct Columns {
    pub x: Vec<f32>,
    pub half: Vec<f32>,
    pub names: Vec<Vec<String>>,
    pub head: f32,
    pub texts: Vec<Vec<String>>,
    pub width: f32,
}

fn text_of(step: &Step) -> &str {
    match step {
        Step::Message { text, .. }
        | Step::Note { text, .. }
        | Step::Open { text, .. }
        | Step::Else { text } => text,
        Step::Close => "",
    }
}

pub(super) fn columns(sequence: &Sequence, across: f32, room: f32, ruler: &dyn Ruler) -> Columns {
    let names: Vec<Vec<String>> = sequence
        .actors
        .iter()
        .map(|actor| wrap(&actor.name, Face::Name, across, 2, ruler))
        .collect();
    let half: Vec<f32> = sequence
        .actors
        .iter()
        .zip(&names)
        .map(|(actor, name)| {
            let sign = if actor.kind.is_some() {
                SIGN + 8.0
            } else {
                0.0
            };
            let lines = name.iter().map(|line| ruler.width(line, Face::Name));
            ((lines.fold(0.0, f32::max) + sign) / 2.0 + PAD)
                .ceil()
                .max(28.0)
        })
        .collect();
    let texts: Vec<Vec<String>> = sequence
        .steps
        .iter()
        .map(|step| {
            let far = match step {
                Step::Message { from, to, .. } | Step::Note { from, to, .. } => from.abs_diff(*to),
                _ => 1,
            };
            wrap(
                text_of(step),
                Face::Label,
                across * far.max(1) as f32,
                3,
                ruler,
            )
        })
        .collect();
    let widest = |ix: usize| {
        let lines = texts[ix].iter().map(|line| ruler.width(line, Face::Label));
        lines.fold(0.0, f32::max)
    };
    let count = names.len();
    let lines = names.iter().map(Vec::len).max().unwrap_or(1);
    let head = BOX + Face::Name.line() * (lines.max(1) as f32 - 1.0);
    let mut x = vec![0.0f32; count];
    x[0] = half[0];
    let mut edge = 0.0f32;
    for column in 0..count {
        if column > 0 {
            x[column] = x[column].max(x[column - 1] + half[column - 1] + APART + half[column]);
        }
        for (ix, step) in sequence.steps.iter().enumerate() {
            let wide = widest(ix);
            match step {
                Step::Message { from, to, .. } if from == to && *from == column => {
                    let reach = x[column] + TURN + 8.0 + wide;
                    match x.get_mut(column + 1) {
                        Some(next) => *next = next.max(reach + 8.0),
                        None => edge = edge.max(reach),
                    }
                }
                Step::Message { from, to, .. } if *from.min(to) == column => {
                    let far = *from.max(to);
                    x[far] = x[far].max(x[column] + wide + 24.0);
                }
                Step::Note { from, to, .. } if *from.min(to) == column => {
                    let far = *from.max(to);
                    let need = wide + PAD * 2.0;
                    if far > column {
                        x[far] = x[far].max(x[column] + need - 40.0);
                        continue;
                    }
                    if column == 0 {
                        x[0] = x[0].max(need / 2.0);
                    } else {
                        x[column] = x[column].max(x[column - 1] + 10.0 + need / 2.0);
                    }
                    let reach = x[column] + need / 2.0;
                    match x.get_mut(column + 1) {
                        Some(next) => *next = next.max(reach + 10.0),
                        None => edge = edge.max(reach),
                    }
                }
                _ => {}
            }
        }
    }
    let width = edge.max(x[count - 1] + half[count - 1]);
    let widest = x
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(0.0, f32::max);
    let (first, last) = (x[0], x[count - 1]);
    let more = first + widest * (count - 1) as f32 - last;
    let is_even = width + more <= room;
    if is_even {
        for (ix, x) in x.iter_mut().enumerate() {
            *x = first + widest * ix as f32;
        }
    }
    let x: Vec<f32> = x.into_iter().map(f32::round).collect();
    Columns {
        width: if is_even { width + more } else { width }.ceil(),
        x,
        half,
        names,
        head,
        texts,
    }
}
