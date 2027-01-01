use std::time::Duration;

use ade_draw::picture::Seen;
use ade_draw::{Body, Picture};
use gpui_kit::{Rgba, TestAppContext};
use serde_json::json;

use super::{Darkroom, Undrawn, drawn, judge};
use crate::drawing::measure::seen;
use crate::drawing::raster::pixels;
use crate::look::{self, Placed};

mod hidden;
mod ink;
mod sizes;

const KEPT_BY_AN_OLDER_USTA: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" \
    height=\"40\" viewBox=\"0 0 90 40\" fill=\"#ededed\" fill=\"#9b9b9b\"><rect width=\"80\" \
    height=\"30\"/></svg>";
const SHAPES: &str = "<rect x=\"20\" y=\"20\" width=\"200\" height=\"90\"/><circle cx=\"400\" \
    cy=\"80\" r=\"50\"/><path d=\"M20 200H560\" stroke=\"currentColor\" stroke-width=\"6\"/>\
    <text x=\"20\" y=\"300\" font-size=\"40\">Night queue</text>";

fn kept(svg: &str) -> Picture {
    let asked = json!({ "id": "a", "title": "A", "svg": svg });
    let wish = ade_draw::ask::read("draw_picture", &asked, &|_| Err(String::new())).unwrap();
    match wish.drawing.body {
        Body::Picture(picture) => picture,
        other => panic!("a picture was asked for, not {other:?}"),
    }
}

fn inked(root: &str) -> Picture {
    kept(&format!(
        "<svg viewBox=\"0 0 600 360\" {root}>{SHAPES}</svg>"
    ))
}

#[gpui_kit::test]
fn the_renderer_of_the_window_says_why_it_refuses_a_picture(cx: &mut TestAppContext) {
    let judge = cx.update(judge);
    let plain = inked("fill=\"#9b9b9b\"");
    assert_eq!(judge(&plain).map(|it| it.sight.seen()), Ok(Seen::Well));
    let room = cx.update(Darkroom::of);
    let older = Picture {
        svg: KEPT_BY_AN_OLDER_USTA.to_owned(),
        width: 90.0,
        height: 40.0,
    };
    let refusal = judge(&older).unwrap_err();
    let why = &refusal.why;
    assert!(
        why.contains("'fill'") && why.contains("already defined") && !refusal.passes,
        "{why}"
    );
    assert_eq!(
        room.judge(&older),
        Err(Undrawn::Refused(why.clone().into()))
    );
    let aside =
        kept("<svg viewBox=\"0 0 90 40\"><rect x=\"900\" width=\"80\" height=\"30\"/></svg>");
    assert_eq!(judge(&aside).map(|it| it.sight.seen()), Ok(Seen::Nothing));
}

#[gpui_kit::test]
fn a_light_ink_stands_out_on_the_page_of_every_look(cx: &mut TestAppContext) {
    let renderer = cx.update(|cx| cx.svg_renderer());
    let bytes = |colour| {
        let colour = Rgba::from(colour);
        [colour.r, colour.g, colour.b].map(|part: f32| (part * 255.0).round() as u8)
    };
    let pictures = [
        inked("fill=\"#ededed\""),
        inked("fill=\"#fff\" color=\"white\""),
        inked("fill=\"#000\"").in_the_ink_of_the_page().unwrap(),
    ];
    for look in look::ready() {
        for picture in &pictures {
            let Placed { picture, ground } = look::place(look, picture.clone());
            let image = drawn(&renderer, &picture.svg, pixels(&picture, 2.0)).unwrap();
            let under = bytes(ground.unwrap_or(look.ground.page));
            let sight = seen(&image, under);
            assert_eq!(sight.seen(), Seen::Well, "{}: {sight:?}", look.id);
            assert!(
                sight.seen * 10 > sight.painted * 9,
                "{}: {sight:?}",
                look.id
            );
        }
    }
}

#[gpui_kit::test]
fn a_picture_that_takes_too_long_is_refused_and_never_begun_again(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let hasty = room.clone().waiting(Duration::ZERO);
    let (slow, quick) = (
        laid_over("clipPath", "clip-path", 24),
        inked("fill=\"#2ddcc8\""),
    );
    let Err(Undrawn::Refused(why)) = hasty.judge(&slow) else {
        panic!("a picture of seconds was drawn in no time");
    };
    assert!(why.contains("took longer than 0 seconds"), "{why}");
    assert_eq!(room.judge(&quick), Err(Undrawn::Waits));
    assert_eq!(room.judge(&slow), Err(Undrawn::Refused(why.clone())));
    let sheet = crate::drawing::Sheet::of(ade_draw::Drawing {
        title: String::new(),
        says: String::new(),
        body: Body::Picture(slow.clone()),
    });
    assert_eq!(room.known(&sheet), Some(Err(why.clone())));
    let look = look::usual().clone();
    let again = room.develop(&look, slow.clone(), pixels(&slow, 2.0));
    assert_eq!(again.err(), Some(Undrawn::Refused(why)));
}

#[gpui_kit::test]
fn a_picture_kept_beyond_the_limits_is_refused_in_the_window_too(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let words = "lantern queue ".repeat(200);
    let heavy = Picture {
        svg: format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" height=\"40\" viewBox=\"0 0 \
             90 40\" fill=\"#ededed\"><text y=\"20\">{words}</text></svg>"
        ),
        width: 90.0,
        height: 40.0,
    };
    let look = look::usual().clone();
    let Err(Undrawn::Refused(why)) = room.develop(&look, heavy.clone(), pixels(&heavy, 2.0)) else {
        panic!("a picture beyond the limits was drawn");
    };
    assert!(why.contains("One <text> holds over 2000 letters"), "{why}");
    let fine = inked("fill=\"#9b9b9b\"");
    assert!(
        room.develop(&look, fine.clone(), pixels(&fine, 2.0))
            .is_ok()
    );
    assert!(
        room.develop(&look, fine.clone(), pixels(&fine, 3.0))
            .is_ok()
    );
}

fn laid_over(kind: &str, named: &str, times: usize) -> Picture {
    let shapes: String = (0..times)
        .map(|x| format!("<rect x=\"{x}\" width=\"3900\" height=\"3900\" {named}=\"url(#c)\"/>"))
        .collect();
    kept(&format!(
        "<svg viewBox=\"0 0 4000 4000\"><{kind} id=\"c\"><circle cx=\"2000\" cy=\"2000\" \
         r=\"1900\" fill=\"#fff\"/></{kind}>{shapes}</svg>"
    ))
}

#[gpui_kit::test]
#[ignore = "a speed: run alone"]
fn sharp_a_picture_of_many_seconds_is_left_when_the_patience_ends_and_none_begins_beside_it(
    cx: &mut TestAppContext,
) {
    use std::time::Instant;
    let patience = Duration::from_millis(300);
    let room = cx.update(Darkroom::of).waiting(patience);
    let begun = Instant::now();
    let Err(Undrawn::Refused(why)) = room.judge(&laid_over("clipPath", "clip-path", 118)) else {
        panic!("a picture of many seconds was drawn in time");
    };
    let waited = begun.elapsed();
    assert!(why.contains("took longer than"), "{why}");
    assert!(waited >= patience && waited < patience * 3, "{waited:?}");
    let begun = Instant::now();
    let beside = room.judge(&laid_over("mask", "mask", 118));
    let at_once = begun.elapsed();
    assert_eq!(beside, Err(Undrawn::Waits));
    assert!(at_once < Duration::from_millis(100), "{at_once:?}");
    println!("left after {waited:?}, the next refused in {at_once:?}");
}
