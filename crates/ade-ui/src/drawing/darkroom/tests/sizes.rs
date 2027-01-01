use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ade_draw::{Body, Drawing, picture};
use gpui_kit::TestAppContext;

use super::{Darkroom, Undrawn, inked, kept};
use crate::drawing::Sheet;
use crate::drawing::raster::{Painted, area, painted, pixels};
use crate::drawing::trial::Slow;
use crate::look;

const BEHIND_THREE_VEILS: &str = "<svg viewBox=\"0 0 600 600\"><defs><mask id=\"m\"><rect \
    x=\"-1200\" y=\"-1200\" width=\"3000\" height=\"3000\" fill=\"#fff\"/></mask><clipPath \
    id=\"c\"><rect x=\"-1200\" y=\"-1200\" width=\"3000\" height=\"3000\"/></clipPath></defs><g \
    opacity=\"0.9\" mask=\"url(#m)\" clip-path=\"url(#c)\"><g opacity=\"0.9\" mask=\"url(#m)\" \
    clip-path=\"url(#c)\"><g opacity=\"0.9\" mask=\"url(#m)\" clip-path=\"url(#c)\"><rect \
    x=\"-1200\" y=\"-1200\" width=\"3000\" height=\"3000\" fill=\"#2ddcc8\" \
    fill-opacity=\"0.02\"/><rect x=\"60\" y=\"60\" width=\"300\" height=\"200\" \
    fill=\"#ededed\"/><text x=\"60\" y=\"480\" font-size=\"50\" fill=\"#ededed\">A card behind \
    three veils</text></g></g></g></svg>";
const LARGEST: f32 = 40.0;

fn is_the_proven_size(painted: u64, proven: u64) -> bool {
    painted <= proven && painted * 100 > proven * 99
}

fn painted_on(painted: Result<Painted, Undrawn>) -> u64 {
    match painted {
        Ok(painted) => area(painted.pixels()),
        Err(why) => panic!("{why:?}"),
    }
}

fn dimmed(deep: usize) -> ade_draw::Picture {
    let (open, close) = ("<g opacity=\"0.9\">".repeat(deep), "</g>".repeat(deep));
    kept(&format!(
        "<svg viewBox=\"0 0 600 600\">{open}<rect x=\"60\" y=\"60\" width=\"300\" \
         height=\"200\"/><text x=\"60\" y=\"480\" font-size=\"50\">A card</text>{close}</svg>"
    ))
}

#[gpui_kit::test]
fn the_large_view_paints_a_veiled_picture_on_no_more_pixels_than_its_veils_allow(
    cx: &mut TestAppContext,
) {
    let heavy = kept(BEHIND_THREE_VEILS);
    assert_eq!(picture::painted_on_at_most(&heavy.svg), Ok(8_000_000 / 5));
    let room = cx.update(Darkroom::of);
    let look = look::usual().clone();
    let plain = inked("fill=\"#9b9b9b\"");
    let in_the_chat = room.develop(&look, plain.clone(), pixels(&plain, 2.0));
    assert_eq!(painted_on(in_the_chat), 1200 * 720);
    let whole = painted_on(room.develop(&look, plain.clone(), pixels(&plain, LARGEST)));
    assert!(is_the_proven_size(whole, 4096 * 2458), "{whole}");
    for (deep, most) in [(1, 8_000_000 / 3), (3, 8_000_000 / 5), (8, 800_000)] {
        let picture = dimmed(deep);
        let in_the_chat = room.develop(&look, picture.clone(), pixels(&picture, 1.0));
        assert_eq!(painted_on(in_the_chat), 600 * 600);
        let large = room.develop(&look, picture.clone(), pixels(&picture, LARGEST));
        let painted = painted_on(large);
        assert!(is_the_proven_size(painted, most), "{deep}: {painted}");
        let again = room.develop(&look, picture.clone(), pixels(&picture, LARGEST));
        assert_eq!(painted_on(again), painted, "{deep}");
    }
}

#[gpui_kit::test]
fn a_size_that_takes_too_long_is_left_for_the_size_that_was_drawn_in_time(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let look = look::usual().clone();
    let picture = inked("fill=\"#2ddcc8\"");
    assert!(room.judge(&picture).is_ok());
    let proven = 1200 * 720;
    let hasty = room.clone().waiting(Duration::ZERO);
    let larger = hasty.develop(&look, picture.clone(), pixels(&picture, 4.0));
    assert_eq!(painted_on(larger), proven);
    loop {
        match room.trial().of(Duration::from_secs(30), || ()) {
            Err(Slow::Held) => thread::yield_now(),
            other => break assert_eq!(other, Ok(())),
        }
    }
    let again = room.develop(&look, picture.clone(), pixels(&picture, 4.0));
    assert_eq!(painted_on(again), proven);
    let largest = painted_on(room.develop(&look, picture.clone(), pixels(&picture, LARGEST)));
    assert!(is_the_proven_size(largest, proven), "{largest}");
    let between = room.develop(&look, picture.clone(), pixels(&picture, 3.0));
    assert_eq!(painted_on(between), 1800 * 1080);
}

#[gpui_kit::test]
fn a_picture_beside_a_slow_one_waits_and_is_drawn_when_the_slow_one_has_ended(
    cx: &mut TestAppContext,
) {
    cx.executor().allow_parking();
    let room = cx.update(Darkroom::of);
    let look = look::usual().clone();
    let (proven, dark) = (
        inked("fill=\"#9b9b9b\""),
        inked("fill=\"#000\" color=\"#000\""),
    );
    assert!(room.judge(&proven).is_ok() && room.judge(&dark).is_ok());
    let (let_go, held) = mpsc::channel::<()>();
    let slow = room.trial().of(Duration::ZERO, move || {
        let _ = held.recv();
    });
    assert_eq!(slow, Err(Slow::TookTooLong));

    let good = inked("fill=\"#2ddcc8\"");
    assert_eq!(room.judge(&good), Err(Undrawn::Waits));
    assert_eq!(room.settle(&dark), Err(Undrawn::Waits));
    let sheet = Sheet::of(Drawing {
        title: String::new(),
        says: String::new(),
        body: Body::Picture(good.clone()),
    });
    assert_eq!(room.known(&sheet), None);
    let larger = room.develop(&look, proven.clone(), pixels(&proven, 4.0));
    assert_eq!(painted_on(larger), 1200 * 720);

    let drawn = Rc::new(Cell::new(None));
    let (tells, developed) = (drawn.clone(), cx.update(|cx| painted(&sheet, 2.0, cx)));
    let developed = developed.unwrap();
    cx.foreground_executor()
        .spawn(async move { tells.set(Some(developed.await.is_ok())) })
        .detach();
    cx.run_until_parked();
    assert_eq!(drawn.get(), None);
    assert_eq!(room.known(&sheet), None);

    let_go.send(()).unwrap();
    while drawn.get().is_none() {
        cx.run_until_parked();
        thread::yield_now();
    }
    assert_eq!(drawn.get(), Some(true));
    assert_eq!(room.known(&sheet), Some(Ok(())));
}
