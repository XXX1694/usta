use ade_draw::Picture;
use ade_draw::picture::{Change, Seen};
use gpui_kit::TestAppContext;

use super::super::at_the_trial;
use super::{Darkroom, drawn, kept};
use crate::drawing::measure::changed;
use crate::look;

const CAT: &str = "<path d=\"M180 300 L180 140 L210 80 L250 130 L350 130 L390 80 L420 140 L420 \
    300 Z\"/>";
const WHITE_EYES: &str = "<ellipse cx=\"255\" cy=\"190\" rx=\"22\" ry=\"14\" fill=\"#fff\"/>\
    <ellipse cx=\"345\" cy=\"190\" rx=\"22\" ry=\"14\" fill=\"#fff\"/><path d=\"M200 240H280M320 \
    240H400\" stroke=\"#fff\" stroke-width=\"3\"/>";
const LINE_ART: &str = "<svg viewBox=\"0 0 600 360\" fill=\"none\" color=\"black\" \
    stroke=\"currentColor\" stroke-width=\"3\" stroke-linecap=\"round\"><path d=\"M60 300 L160 180 \
    L260 230 L360 90 L460 150 L560 60\"/><rect x=\"40\" y=\"30\" width=\"540\" height=\"300\" \
    rx=\"12\"/><circle cx=\"360\" cy=\"90\" r=\"10\" fill=\"#ff8800\" stroke=\"none\"/></svg>";
const SUNSET: &str = "<circle cx=\"300\" cy=\"200\" r=\"90\" fill=\"#ff8800\"/><rect x=\"60\" \
    y=\"200\" width=\"480\" height=\"120\"/>";
const MARK: &str = "<path d=\"M120 300 L300 40 L480 300 Z\"/><circle cx=\"300\" cy=\"230\" \
    r=\"46\" fill=\"#ff8800\"/>";

fn black(inside: &str) -> Picture {
    kept(&format!(
        "<svg viewBox=\"0 0 600 360\" fill=\"#000\">{inside}</svg>"
    ))
}

fn shadows() -> String {
    let blocks = ["#2ddcc8", "#ff8800", "#7aa2ff"].iter().enumerate();
    let drawn = blocks.map(|(at, tint)| {
        let x = 50 + at * 180;
        format!(
            "<rect x=\"{}\" y=\"90\" width=\"160\" height=\"180\" rx=\"14\" \
             fill-opacity=\"0.5\"/><rect x=\"{x}\" y=\"100\" width=\"140\" height=\"160\" \
             rx=\"10\" fill=\"{tint}\"/>",
            x - 10
        )
    });
    drawn.collect()
}

fn strokes(x: usize, y: usize, lines: usize, each: usize) -> String {
    let stroke = |line: usize, at: usize| {
        format!(
            "<rect x=\"{}\" y=\"{}\" width=\"2\" height=\"14\"/>",
            x + at * 9,
            y + line * 24
        )
    };
    let all = (0..lines).flat_map(|line| (0..each).map(move |at| stroke(line, at)));
    all.collect()
}

fn chips(tints: [&str; 3]) -> String {
    let drawn = tints.iter().enumerate().map(|(at, tint)| {
        let y = 60 + at * 56;
        format!(
            "<rect x=\"40\" y=\"{y}\" width=\"190\" height=\"40\" rx=\"20\" fill=\"{tint}\"/>{}",
            strokes(62, y + 13, 1, 16)
        )
    });
    drawn.collect()
}

fn strokes_on_chips_beside_strokes_on_the_page() -> String {
    chips(["#00e5ff", "#c6ff00", "#ffd400"]) + &strokes(260, 64, 8, 34)
}

fn words_on_chips_beside_prose() -> String {
    let tints = [
        ("#00e5ff", "cache: warm"),
        ("#c6ff00", "tests: 2155"),
        ("#ffd400", "smoke: ok"),
    ];
    let chips = tints.iter().enumerate().map(|(at, (tint, word))| {
        format!(
            "<rect x=\"40\" y=\"{}\" width=\"190\" height=\"40\" rx=\"20\" fill=\"{tint}\"/><text \
             x=\"62\" y=\"{}\" font-size=\"17\">{word}</text>",
            60 + at * 56,
            86 + at * 56
        )
    });
    let prose = (0..8).map(|line| {
        format!(
            "<text x=\"260\" y=\"{}\" font-size=\"14\">The smoke run printed its line</text>",
            76 + line * 24
        )
    });
    chips.chain(prose).collect()
}

fn numerals_on_marks_on_tiles() -> String {
    let words = ["Deploy", "Verify", "Notify", "Archive"].iter().enumerate();
    let tiles = words.map(|(at, word)| {
        let x = 40 + at * 138;
        format!(
            "<rect x=\"{x}\" y=\"70\" width=\"110\" height=\"110\" rx=\"14\" fill=\"#ffd400\"/>\
             <path d=\"M{} 150 L{} 95 L{} 150 Z\"/><text x=\"{}\" y=\"140\" font-size=\"13\" \
             font-weight=\"700\" fill=\"#ffd400\">{}</text><text x=\"{x}\" y=\"210\" \
             font-size=\"17\">{word}</text><text x=\"{x}\" y=\"232\" font-size=\"12\">step {} of \
             four, at night</text>",
            x + 30,
            x + 55,
            x + 80,
            x + 38,
            at + 1,
            at + 1
        )
    });
    tiles.collect()
}

fn flags_on_a_line() -> String {
    let tints = [
        ("#ffd400", "v0.12"),
        ("#9ad14b", "v0.13"),
        ("#ffb3c7", "v0.14"),
        ("#00e5ff", "v0.15"),
    ];
    let flags = tints.iter().enumerate().map(|(at, (tint, word))| {
        let x = 80 + at * 140;
        format!(
            "<circle cx=\"{x}\" cy=\"220\" r=\"9\"/><path d=\"M{} 220V150h2v70z\"/><rect \
             x=\"{x}\" y=\"130\" width=\"84\" height=\"34\" rx=\"4\" fill=\"{tint}\"/><text \
             x=\"{}\" y=\"153\" font-size=\"16\">{word}</text>",
            x - 1,
            x + 12
        )
    });
    let line = "<rect x=\"40\" y=\"218\" width=\"520\" height=\"4\"/>";
    flags.chain([line.to_owned()]).collect()
}

fn change(picture: &Picture, cx: &mut TestAppContext) -> (Change, usize) {
    let renderer = cx.update(|cx| cx.svg_renderer());
    let (size, page) = (at_the_trial(picture), look::page_of_the_usual());
    let lit = picture.in_the_ink_of_the_page().unwrap();
    let own = drawn(&renderer, &picture.svg, size).unwrap();
    let lit = drawn(&renderer, &lit.svg, size).unwrap();
    let all = own.as_bytes(0).unwrap().len() / 4;
    (changed(&own, &lit, page), all)
}

fn is_black_and_shows_as_much_again(change: Change, all: usize) -> bool {
    let is_black = change.taken * 2_000 >= all && change.unseen * 10 >= change.taken * 9;
    is_black && change.gained >= change.edges && change.gained * 2_000 >= all
}

#[gpui_kit::test]
fn a_picture_whose_repaint_would_hide_what_is_seen_stays_as_written(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let decided_by_what_is_hidden = [
        ("a black cat with white eyes", format!("{CAT}{WHITE_EYES}")),
        ("coloured blocks on black shadows", shadows()),
        (
            "strokes on bright chips beside strokes on the page",
            strokes_on_chips_beside_strokes_on_the_page(),
        ),
    ];
    for (name, inside) in decided_by_what_is_hidden {
        let picture = black(&inside);
        let (change, all) = change(&picture, cx);
        assert!(
            is_black_and_shows_as_much_again(change, all),
            "{name}: {change:?}"
        );
        assert!(change.lost * 50 > change.edges, "{name}: {change:?}");
        let judged = room.settle(&picture).unwrap();
        assert_eq!(judged.sight.seen(), Seen::Well, "{name}");
        assert_eq!(judged.lit, None, "{name}");
        assert!(judged.is_black_in_parts, "{name}");
    }
    let with_words = [
        (
            "words on cyan, lime and yellow chips beside prose",
            words_on_chips_beside_prose(),
        ),
        (
            "yellow numerals on black marks on yellow tiles",
            numerals_on_marks_on_tiles(),
        ),
        ("words on pastel flags on a line", flags_on_a_line()),
    ];
    for (name, inside) in with_words {
        let judged = room.settle(&black(&inside)).unwrap();
        assert_eq!(judged.sight.seen(), Seen::Well, "{name}");
        assert_eq!(judged.lit, None, "{name}");
    }
}

#[gpui_kit::test]
fn a_brightness_that_falls_by_more_than_half_is_hidden_whatever_the_hue(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let on_orange = chips(["#ff8800", "#ff8800", "#e05577"]) + &strokes(260, 64, 8, 34);
    let lit = room.settle(&black(&on_orange)).unwrap().lit;
    assert!(lit.is_some(), "strokes on orange and red still stand apart");
    for tint in ["#ffd400", "#c6ff00", "#2ddcc8", "#ffffff"] {
        let picture = black(&(chips([tint; 3]) + &strokes(260, 64, 8, 34)));
        let (change, all) = change(&picture, cx);
        assert!(
            is_black_and_shows_as_much_again(change, all),
            "{tint}: {change:?}"
        );
        assert_eq!(room.settle(&picture).unwrap().lit, None, "{tint}");
    }
}

#[gpui_kit::test]
fn what_is_black_on_the_page_is_lit_when_nothing_seen_is_hidden(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let hills = "<circle cx=\"470\" cy=\"80\" r=\"34\" fill=\"#ffd54a\"/><path d=\"M0 360 L0 250 \
                 L120 170 L230 260 L340 150 L470 270 L600 200 L600 360 Z\"/>";
    let gained = [
        ("line art with an orange dot", kept(LINE_ART)),
        ("a sun behind a black ground", black(SUNSET)),
        ("black hills under a moon", black(hills)),
        ("a black mark with an orange dot", black(MARK)),
    ];
    for (name, picture) in gained {
        let (change, _) = change(&picture, cx);
        assert!(change.lost * 50 <= change.edges, "{name}: {change:?}");
        let judged = room.settle(&picture).unwrap();
        assert_eq!(judged.sight.seen(), Seen::Well, "{name}");
        assert_eq!(judged.lit, picture.in_the_ink_of_the_page(), "{name}");
        assert!(judged.lit.is_some() && !judged.is_black_in_parts, "{name}");
    }
}

#[gpui_kit::test]
fn a_dark_tone_of_the_palette_is_not_taken_for_black(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let picture = kept(&format!(
        "<svg viewBox=\"0 0 600 360\" fill=\"#141414\">{MARK}</svg>"
    ));
    let (change, all) = change(&picture, cx);
    assert!(change.taken * 10 > all, "{change:?}");
    assert!(change.unseen * 100 < change.taken, "{change:?}");
    assert!(
        change.lost * 50 <= change.edges && change.gained >= change.edges,
        "{change:?}"
    );
    let judged = room.settle(&picture).unwrap();
    assert_eq!(judged.sight.seen(), Seen::Well);
    assert_eq!(judged.lit, None);
    assert!(!judged.is_black_in_parts);
}
