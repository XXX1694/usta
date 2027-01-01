use std::fmt::Write as _;

use crate::figure::Face;
use crate::ruler::{Guess, Ruler};
use crate::write::safe;

pub const WIDE: f32 = 640.0;
pub const HIGH: f32 = 360.0;
pub const MOST_COUNTS: usize = 3;

const EDGE: f32 = 48.0;
const MARK: f32 = 32.0;
const MARK_TOP: f32 = 40.0;
const NAME_FROM: f32 = 92.0;
const HEAD_LINE: f32 = 64.0;
const NAME: f32 = 22.0;
const TITLE: f32 = 16.0;
const FIGURE_LINE: f32 = 204.0;
const FIGURES: [(f32, f32); 5] = [
    (60.0, 22.0),
    (54.0, 20.0),
    (48.0, 18.0),
    (42.0, 16.0),
    (36.0, 14.0),
];
const SMALLEST: (f32, f32) = FIGURES[FIGURES.len() - 1];
const DIGIT: f32 = 0.6;
const APART_LEAST: f32 = 24.0;
const APART_MOST: f32 = 56.0;
const SAYS_LINE: f32 = 235.0;
const SAYS: f32 = 15.0;
const RULE: f32 = 300.0;
const LINK_LINE: f32 = 327.0;
const LINK: f32 = 14.0;
const HEAVY: u16 = 600;
const PLAIN: u16 = 400;
const OF_ALL: char = '/';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Count {
    pub figure: String,
    pub says: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    pub title: String,
    pub counts: Vec<Count>,
    pub link: String,
}

pub struct Dress<'a> {
    pub ground: &'a str,
    pub text: &'a str,
    pub quiet: &'a str,
    pub accent: &'a str,
    pub hairline: &'a str,
    pub font: &'a str,
    pub mark: &'a str,
    pub mark_field: [f32; 4],
}

impl Card {
    fn shown(&self) -> impl Iterator<Item = &Count> {
        self.counts.iter().take(MOST_COUNTS)
    }

    pub fn words(&self) -> Vec<&str> {
        let counts = self.shown().flat_map(|count| [&count.figure, &count.says]);
        let all = [&self.name, &self.title].into_iter().chain(counts);
        all.chain([&self.link]).map(String::as_str).collect()
    }
}

pub fn runs(figure: &str) -> Vec<(bool, &str)> {
    let part = figure
        .find(OF_ALL)
        .map_or(figure, |at| figure[..at].trim_end());
    let (mut rest, of_all) = figure.split_at(part.len());
    let mut runs = Vec::new();
    while let Some(first) = rest.chars().next() {
        let is_a_digit = first.is_ascii_digit();
        let end = rest.find(|letter: char| letter.is_ascii_digit() != is_a_digit);
        let (run, after) = rest.split_at(end.unwrap_or(rest.len()));
        runs.push((is_a_digit, run));
        rest = after;
    }
    runs.extend((!of_all.is_empty()).then_some((false, of_all)));
    runs
}

fn long(text: &str, size: f32) -> f32 {
    Guess.width(text, Face::Note) / Face::Note.size() * size
}

fn wide(count: &Count, (large, small): (f32, f32)) -> f32 {
    let of_a_run = |(is_a_number, run): &(bool, &str)| match is_a_number {
        true => run.len() as f32 * large * DIGIT,
        false => long(run, small),
    };
    let figure: f32 = runs(&count.figure).iter().map(of_a_run).sum();
    figure.max(long(&count.says, SAYS))
}

struct Laid {
    sizes: (f32, f32),
    places: Vec<f32>,
}

fn laid(counts: &[&Count]) -> Laid {
    let room = WIDE - EDGE * 2.0;
    let between = counts.len().saturating_sub(1) as f32;
    let widths = |sizes: (f32, f32)| counts.iter().map(move |count| wide(count, sizes));
    let fits = |sizes: &(f32, f32)| widths(*sizes).sum::<f32>() + between * APART_LEAST <= room;
    let sizes = FIGURES.into_iter().find(fits).unwrap_or(SMALLEST);
    let spare = room - widths(sizes).sum::<f32>();
    let apart = (spare / between.max(1.0)).clamp(APART_LEAST, APART_MOST);
    let mut at = EDGE;
    let places = widths(sizes).map(|width| {
        let here = at.round();
        at += width + apart;
        here
    });
    Laid {
        sizes,
        places: places.collect(),
    }
}

fn figure(
    out: &mut String,
    (at, sizes): (f32, (f32, f32)),
    count: &Count,
    dress: &Dress<'_>,
) -> std::fmt::Result {
    write!(
        out,
        "<text xml:space=\"preserve\" x=\"{at}\" y=\"{FIGURE_LINE}\">"
    )?;
    for (is_a_number, run) in runs(&count.figure) {
        let (size, weight, ink) = match is_a_number {
            true => (sizes.0, HEAVY, dress.text),
            false => (sizes.1, PLAIN, dress.quiet),
        };
        write!(
            out,
            "<tspan font-size=\"{size}\" font-weight=\"{weight}\" fill=\"{ink}\">{}</tspan>",
            safe(run)
        )?;
    }
    write!(
        out,
        "</text><text x=\"{at}\" y=\"{SAYS_LINE}\" font-size=\"{SAYS}\" fill=\"{}\">{}</text>",
        dress.quiet,
        safe(&count.says)
    )
}

fn written(card: &Card, dress: &Dress<'_>) -> Result<String, std::fmt::Error> {
    let mut out = String::new();
    let [left, top, wide, high] = dress.mark_field;
    let far = WIDE - EDGE;
    write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDE}\" height=\"{HIGH}\" \
         viewBox=\"0 0 {WIDE} {HIGH}\" font-family=\"{}\"><rect width=\"{WIDE}\" \
         height=\"{HIGH}\" fill=\"{}\"/>",
        safe(dress.font),
        dress.ground
    )?;
    write!(
        out,
        "<svg x=\"{EDGE}\" y=\"{MARK_TOP}\" width=\"{MARK}\" height=\"{MARK}\" \
         viewBox=\"{left} {top} {wide} {high}\"><path d=\"{}\" fill=\"{}\" \
         fill-rule=\"evenodd\"/></svg>",
        safe(dress.mark),
        dress.accent
    )?;
    write!(
        out,
        "<text x=\"{NAME_FROM}\" y=\"{HEAD_LINE}\" font-size=\"{NAME}\" font-weight=\"{HEAVY}\" \
         fill=\"{}\">{}</text><text x=\"{far}\" y=\"{HEAD_LINE}\" font-size=\"{TITLE}\" \
         fill=\"{}\" text-anchor=\"end\">{}</text>",
        dress.text,
        safe(&card.name),
        dress.quiet,
        safe(&card.title)
    )?;
    let counts: Vec<&Count> = card.shown().collect();
    let Laid { sizes, places } = laid(&counts);
    for (at, count) in places.into_iter().zip(counts) {
        figure(&mut out, (at, sizes), count, dress)?;
    }
    writeln!(
        out,
        "<rect x=\"{EDGE}\" y=\"{RULE}\" width=\"{}\" height=\"1\" fill=\"{}\"/><text \
         x=\"{EDGE}\" y=\"{LINK_LINE}\" font-size=\"{LINK}\" fill=\"{}\">{}</text></svg>",
        far - EDGE,
        dress.hairline,
        dress.quiet,
        safe(&card.link)
    )?;
    Ok(out)
}

pub fn svg(card: &Card, dress: &Dress<'_>) -> String {
    written(card, dress).unwrap_or_default()
}
