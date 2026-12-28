use gpui_kit::Hsla;

use super::Look;
use super::material::Sheets;
use super::shade::{
    apart, moved_until, of_the_same_hue, over, ratio, readable, reads_in_a_pill, reads_on, tinted,
};

pub(crate) const TEXT: f32 = 4.5;
pub(crate) const HIGH: f32 = 7.0;
pub(crate) const MARK: f32 = 3.0;
pub(crate) const LEVELS: f32 = 5.0;
const CONTRAST: &str = "contrast";

pub(crate) fn least_of_text(look: &Look) -> f32 {
    match look.id == CONTRAST {
        true => HIGH,
        false => TEXT,
    }
}

pub(crate) fn everywhere(look: &Look) -> Vec<Hsla> {
    let ground = &look.ground;
    vec![
        ground.page,
        ground.inset,
        ground.card,
        ground.popover,
        ground.hover,
        ground.selected,
        ground.menu,
    ]
}

type Ink = fn(&mut Look) -> &mut Hsla;
type Surfaces = fn(&Look, &[Hsla]) -> Vec<Hsla>;

fn with(mut places: Vec<Hsla>, sheets: &[Hsla]) -> Vec<Hsla> {
    places.extend_from_slice(sheets);
    places
}

fn all(look: &Look, sheets: &[Hsla]) -> Vec<Hsla> {
    with(everywhere(look), sheets)
}

fn at_rest(look: &Look, sheets: &[Hsla]) -> Vec<Hsla> {
    with(vec![look.ground.page, look.ground.card], sheets)
}

fn stands(look: &Look, sheets: &[Hsla]) -> Vec<Hsla> {
    let ground = &look.ground;
    with(vec![ground.page, ground.inset, ground.card], sheets)
}

fn under_code(look: &Look, sheets: &[Hsla]) -> Vec<Hsla> {
    let bands = [look.diff.added, look.diff.removed];
    let under = |stand: Hsla| {
        [stand]
            .into_iter()
            .chain(bands.map(|band| over(band, stand)))
    };
    stands(look, sheets).into_iter().flat_map(under).collect()
}

fn added(look: &Look, sheets: &[Hsla]) -> Vec<Hsla> {
    let stands = stands(look, sheets).into_iter();
    stands.map(|stand| over(look.diff.added, stand)).collect()
}

fn removed(look: &Look, sheets: &[Hsla]) -> Vec<Hsla> {
    let stands = stands(look, sheets).into_iter();
    stands.map(|stand| over(look.diff.removed, stand)).collect()
}

fn page(look: &Look, sheets: &[Hsla]) -> Vec<Hsla> {
    with(vec![look.ground.page, look.ground.popover], sheets)
}

fn terminal(look: &Look, _: &[Hsla]) -> Vec<Hsla> {
    vec![look.terminal.ground]
}

const PAIRS: [(Ink, Surfaces, f32); 31] = [
    (|look| &mut look.ink.text, all, TEXT),
    (|look| &mut look.ink.soft, all, TEXT),
    (|look| &mut look.ink.quiet, all, TEXT),
    (|look| &mut look.ink.idle, at_rest, TEXT),
    (|look| &mut look.line.field, at_rest, MARK),
    (|look| &mut look.line.switch, at_rest, MARK),
    (|look| &mut look.accent.agent, all, TEXT),
    (|look| &mut look.accent.mark, all, MARK),
    (|look| &mut look.state.waits, all, MARK),
    (|look| &mut look.state.waits_pressed, all, MARK),
    (|look| &mut look.state.failed, all, TEXT),
    (|look| &mut look.state.passed, all, TEXT),
    (|look| &mut look.code.text, under_code, TEXT),
    (|look| &mut look.code.keyword, under_code, TEXT),
    (|look| &mut look.code.string, under_code, TEXT),
    (|look| &mut look.code.number, under_code, TEXT),
    (|look| &mut look.code.function, under_code, TEXT),
    (|look| &mut look.code.kind, under_code, TEXT),
    (|look| &mut look.code.property, under_code, TEXT),
    (|look| &mut look.code.tag, under_code, TEXT),
    (|look| &mut look.code.comment, under_code, TEXT),
    (|look| &mut look.code.operator, under_code, TEXT),
    (|look| &mut look.code.added, added, TEXT),
    (|look| &mut look.code.removed, removed, TEXT),
    (|look| &mut look.drawn.note, page, TEXT),
    (|look| &mut look.terminal.text, terminal, TEXT),
    (|look| &mut look.terminal.cursor, terminal, MARK),
    (|look| &mut look.terminal.white, terminal, TEXT),
    (|look| &mut look.terminal.bright_black, terminal, TEXT),
    (|look| &mut look.terminal.bright_white, terminal, TEXT),
    (|look| &mut look.ink.control, at_rest, MARK),
];

pub(super) fn lifted(look: &mut Look, sheets: &Sheets, least: Option<f32>) {
    let text = least.unwrap_or(TEXT).max(least_of_text(look));
    let page = look.ground.page;
    let scale: [Ink; 5] = [
        |look| &mut look.ink.off,
        |look| &mut look.ink.at_rest,
        |look| &mut look.ink.idle,
        |look| &mut look.ink.quiet,
        |look| &mut look.ink.soft,
    ];
    let as_read = scale.map(|ink| ratio(*ink(look), page));
    let word: Ink = match look.is_dark {
        true => |look| &mut look.state.waits,
        false => |look| &mut look.state.waits_pressed,
    };
    let said = PAIRS.into_iter().chain([(word, all as Surfaces, TEXT)]);
    let stood = sheets.under_a_pill();
    for (ink, surfaces, least) in said {
        let least = if least == TEXT { text } else { least };
        let places = surfaces(look, &stood);
        let ink = ink(look);
        *ink = readable(*ink, &places, least).unwrap_or(*ink);
    }
    let (plated, every) = (sheets.plated(), sheets.every());
    let on_plates: [(Ink, &[Hsla], f32); 12] = [
        (|look| &mut look.ink.text, &plated, text),
        (|look| &mut look.ink.soft, &plated, text),
        (|look| &mut look.ink.quiet, &plated, text),
        (|look| &mut look.ink.idle, &sheets.hovered, text),
        (|look| &mut look.ink.idle, &sheets.held, MARK),
        (|look| &mut look.accent.agent, &plated, MARK),
        (|look| &mut look.accent.mark, &plated, MARK),
        (|look| &mut look.state.waits, &plated, MARK),
        (|look| &mut look.state.waits_pressed, &plated, MARK),
        (|look| &mut look.state.failed, &plated, MARK),
        (|look| &mut look.state.passed, &plated, MARK),
        (|look| &mut look.ink.control, &plated, MARK),
    ];
    for (ink, places, least) in on_plates {
        let ink = ink(look);
        *ink = readable(*ink, places, least).unwrap_or(*ink);
    }
    let on_held: [(Ink, f32); 9] = [
        (|look| &mut look.ink.text, text),
        (|look| &mut look.ink.soft, text),
        (|look| &mut look.ink.quiet, MARK),
        (|look| &mut look.ink.idle, MARK),
        (|look| &mut look.accent.agent, MARK),
        (word, MARK),
        (|look| &mut look.state.failed, MARK),
        (|look| &mut look.state.passed, MARK),
        (|look| &mut look.ink.control, MARK),
    ];
    for (ink, least) in on_held {
        let ink = ink(look);
        *ink = readable(*ink, &sheets.lit_held, least).unwrap_or(*ink);
    }
    marked(look, &sheets.under_a_sign(), &sheets.under_a_pill(), text);
    for pale in &scale[..2] {
        let ink = pale(look);
        *ink = readable(*ink, &every, ratio(*ink, page)).unwrap_or(*ink);
    }
    for at in 1..scale.len() {
        let paler = *scale[at - 1](look);
        let ink = scale[at](look);
        let was_paler = as_read[at - 1] <= as_read[at];
        if was_paler && ratio(paler, page) > ratio(*ink, page) {
            *ink = paler;
        }
    }
    if !sheets.plain.is_empty() {
        held_apart(look);
    }
}

fn held_apart(look: &mut Look) {
    let (text, quiet, page) = (look.ink.text, look.ink.quiet, look.ground.page);
    let stands = |soft: Hsla| {
        let is_between = ratio(soft, page) >= ratio(quiet, page);
        is_between && apart(text, soft) >= LEVELS && apart(soft, quiet) >= LEVELS
    };
    look.ink.soft = moved_until(look.ink.soft, stands).unwrap_or(look.ink.soft);
}

pub(super) fn marked(look: &mut Look, under_a_sign: &[Hsla], sheets: &[Hsla], text: f32) {
    let share = look.pills.share;
    let under_a_pill = all(look, sheets);
    for (ink, word) in look.sessions.inks.iter_mut().zip(&mut look.session_words) {
        let reads = |ink: Hsla| reads_on(ink, under_a_sign, MARK);
        *ink = of_the_same_hue(*ink, reads).unwrap_or(*ink);
        let fills = under_a_pill.iter().map(|sheet| tinted(*ink, share, *sheet));
        let fills: Vec<Hsla> = fills.collect();
        let reads = |word: Hsla| reads_on(word, &fills, text);
        *word = of_the_same_hue(*ink, reads).unwrap_or(*ink);
    }
    let in_a_pill = |ink: Hsla| reads_in_a_pill(ink, share, &under_a_pill, text);
    let pills = &mut look.pills;
    for ink in [&mut pills.waits, &mut pills.failed, &mut pills.passed] {
        *ink = of_the_same_hue(*ink, in_a_pill).unwrap_or(*ink);
    }
}

pub(super) fn mended(look: &mut Look) -> Option<usize> {
    let mut moved = 0;
    for (ink, surfaces, least) in PAIRS {
        let places = surfaces(look, &[]);
        let ink = ink(look);
        let better = readable(*ink, &places, least)?;
        moved += usize::from(better != *ink);
        *ink = better;
    }
    let (screen, page) = (terminal(look, &[]), page(look, &[]));
    let of_the_terminal = look.terminal.normal.iter_mut();
    let of_the_terminal = of_the_terminal.chain(&mut look.terminal.bright);
    let signs = look.agents.signs.iter_mut().chain(&mut look.sessions.inks);
    let signs = signs.map(|ink| (ink, &page, MARK));
    let blocks = look.drawn.series.iter_mut().map(|ink| (ink, &page, MARK));
    let letters = of_the_terminal.map(|ink| (ink, &screen, TEXT));
    for (ink, places, least) in letters.chain(signs).chain(blocks) {
        let better = readable(*ink, places, least)?;
        moved += usize::from(better != *ink);
        *ink = better;
    }
    Some(moved)
}
