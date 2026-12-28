use gpui_kit::Hsla;

use super::Look;
use super::shade::{over, ratio, readable};

pub(crate) const TEXT: f32 = 4.5;
pub(crate) const HIGH: f32 = 7.0;
pub(crate) const MARK: f32 = 3.0;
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

pub(super) fn lifted(look: &mut Look, sheets: &[Hsla], least: Option<f32>) {
    let text = least.unwrap_or(TEXT).max(least_of_text(look));
    let word: Ink = match look.is_dark {
        true => |look| &mut look.state.waits,
        false => |look| &mut look.state.waits_pressed,
    };
    let said = PAIRS.into_iter().chain([(word, all as Surfaces, TEXT)]);
    for (ink, surfaces, least) in said {
        let least = if least == TEXT { text } else { least };
        let places = surfaces(look, sheets);
        let ink = ink(look);
        *ink = readable(*ink, &places, least).unwrap_or(*ink);
    }
    let page = look.ground.page;
    let pale: [Ink; 2] = [|look| &mut look.ink.at_rest, |look| &mut look.ink.off];
    for ink in pale {
        let ink = ink(look);
        *ink = readable(*ink, sheets, ratio(*ink, page)).unwrap_or(*ink);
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
    let signs = look.agents.signs.iter_mut().map(|ink| (ink, &page, MARK));
    let blocks = look.drawn.series.iter_mut().map(|ink| (ink, &page, MARK));
    let letters = of_the_terminal.map(|ink| (ink, &screen, TEXT));
    for (ink, places, least) in letters.chain(signs).chain(blocks) {
        let better = readable(*ink, places, least)?;
        moved += usize::from(better != *ink);
        *ink = better;
    }
    Some(moved)
}
