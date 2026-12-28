use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use ade_ui::editor::spot::Spot;
use gpui_kit::{Bounds, Pixels, ScrollDelta, ScrollEvent, TestAppContext, point, px, size};

use crate::editor_page::{Bench, bench};
use crate::support::repo::lines;
use crate::support::{frame, wait_until};

const LINES: usize = 400;
const IN_THE_MIDDLE: usize = 200;
const MOST_DRAWINGS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stand {
    scrolled: f64,
    room: Bounds<Pixels>,
    cursor: usize,
}

impl Bench<'_> {
    fn stand(&self) -> Stand {
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap().read(cx);
            Stand {
                scrolled: field.scroll_y_f64(),
                room: field.input_bounds(),
                cursor: field.cursor(),
            }
        })
    }

    fn stands_still(&mut self) -> Stand {
        let mut before = self.stand();
        for _ in 0..MOST_DRAWINGS {
            frame(self.cx);
            frame(self.cx);
            let now = self.stand();
            if now == before {
                return now;
            }
            before = now;
        }
        panic!("the page never stood still: {before:?}");
    }

    fn is_as_high_as(&mut self, height: f32) -> Stand {
        self.cx.simulate_resize(size(px(1000.), px(height)));
        self.stands_still()
    }

    fn sees_the_line(&self, line: usize) -> bool {
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap().read(cx);
            let (room, row) = (field.input_bounds(), field.row_bounds(line - 1));
            row.is_some_and(|row| row.top() >= room.top() && row.bottom() <= room.bottom())
        })
    }

    fn goes_to_the_line(&mut self, line: usize) -> Stand {
        self.cx.update(|_, cx| {
            let front = self.page.read(cx).front().unwrap().clone();
            front.update(cx, |document, cx| {
                document.goes_to_a_spot(Spot::line(line), cx)
            });
        });
        let stand = self.stands_still();
        assert!(
            self.sees_the_line(line),
            "line {line} was gone to: {stand:?}"
        );
        stand
    }

    fn wheels(&mut self, by: f32) -> Stand {
        let middle = self.stand().room.center();
        self.cx.simulate_event(ScrollEvent {
            position: middle,
            delta: ScrollDelta::Pixels(point(px(0.), px(by))),
            ..ScrollEvent::default()
        });
        self.stands_still()
    }
}

fn at_the_line(cx: &mut TestAppContext, line: usize) -> (Bench<'_>, PathBuf, Stand) {
    let (_, mut bench) = bench(cx);
    bench.cx.simulate_resize(size(px(1000.), px(700.)));
    let path = bench.file("notes.txt", &lines(LINES));
    bench.opens(&path);
    let page = bench.page.clone();
    wait_until(bench.cx, "the file to be read", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().and_then(|front| front.read(cx).field());
            field.is_some_and(|field| field.read(cx).text().len() > LINES)
        })
    });
    let stand = bench.goes_to_the_line(line);
    (bench, path, stand)
}

fn stays_where_it_was_left(bench: &mut Bench<'_>, left: Stand, by_what: &str) {
    for height in [900., 700.] {
        let now = bench.is_as_high_as(height);
        assert_eq!(now.scrolled, left.scrolled, "{by_what}, then {height}");
    }
}

#[gpui_kit::test]
fn who_turned_the_wheel_right_after_the_place_was_shown_again_is_not_brought_back(
    cx: &mut TestAppContext,
) {
    let (mut bench, ..) = at_the_line(cx, IN_THE_MIDDLE);
    bench.cx.simulate_resize(size(px(1000.), px(900.)));
    frame(bench.cx);
    let shown_again = bench.stand();
    let left = bench.wheels(900.);
    assert_ne!(
        left.scrolled, shown_again.scrolled,
        "the wheel moved the text"
    );
    let back = bench.is_as_high_as(700.);
    assert!(
        !bench.sees_the_line(IN_THE_MIDDLE),
        "brought back: {back:?}"
    );
    assert_eq!(back.scrolled, left.scrolled, "it moved after the hand");
}

#[gpui_kit::test]
fn who_moved_the_cursor_with_the_keys_is_not_brought_back(cx: &mut TestAppContext) {
    let (mut bench, _, shown) = at_the_line(cx, IN_THE_MIDDLE);
    bench.presses("cmd-up");
    let left = bench.stands_still();
    assert_ne!(left.cursor, shown.cursor, "the keys moved the cursor");
    assert!(bench.sees_the_line(1) && !bench.sees_the_line(IN_THE_MIDDLE));
    stays_where_it_was_left(&mut bench, left, "the keys");
}

#[gpui_kit::test]
fn who_moved_the_text_by_its_bar_is_not_brought_back(cx: &mut TestAppContext) {
    let (mut bench, _, shown) = at_the_line(cx, IN_THE_MIDDLE);
    bench.cx.update(|_, cx| {
        let field = bench
            .page
            .read(cx)
            .front()
            .unwrap()
            .read(cx)
            .field()
            .unwrap();
        let field = field.clone();
        field.update(cx, |field, cx| {
            field.set_scroll_y_f64(shown.scrolled + 900., cx)
        });
    });
    let left = bench.stands_still();
    assert_ne!(left.scrolled, shown.scrolled, "the bar moved the text");
    assert_eq!((left.cursor, left.room), (shown.cursor, shown.room));
    stays_where_it_was_left(&mut bench, left, "the bar at the side");
}

#[gpui_kit::test]
fn who_looked_for_a_word_is_not_brought_back(cx: &mut TestAppContext) {
    let (mut bench, _, shown) = at_the_line(cx, IN_THE_MIDDLE);
    bench.presses("cmd-f");
    bench.cx.simulate_input("line 350");
    for _ in 0..2 {
        bench
            .cx
            .executor()
            .advance_clock(Duration::from_millis(200));
        frame(bench.cx);
    }
    bench.presses("enter");
    let left = bench.stands_still();
    assert!(bench.sees_the_line(350), "the word was found: {left:?}");
    assert_ne!(left.scrolled, shown.scrolled);
    stays_where_it_was_left(&mut bench, left, "a search");
}

#[gpui_kit::test]
fn who_went_to_another_line_is_kept_there(cx: &mut TestAppContext) {
    let (mut bench, ..) = at_the_line(cx, IN_THE_MIDDLE);
    bench.goes_to_the_line(50);
    for height in [900., 700.] {
        let now = bench.is_as_high_as(height);
        assert!(bench.sees_the_line(50), "line 50 at {height}: {now:?}");
        assert!(
            !bench.sees_the_line(IN_THE_MIDDLE),
            "the older place is over"
        );
    }
}

#[gpui_kit::test]
fn a_file_the_agent_changed_is_not_shown_at_a_place_that_moved(cx: &mut TestAppContext) {
    let (mut bench, path, _) = at_the_line(cx, IN_THE_MIDDLE);
    let more = format!("{}{}", "above\n".repeat(60), lines(LINES));
    fs::write(&path, &more).unwrap();
    let page = bench.page.clone();
    wait_until(bench.cx, "the change of the agent to be read", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().len() == more.len()
        })
    });
    let left = bench.stands_still();
    assert!(
        bench.sees_the_line(IN_THE_MIDDLE + 60),
        "the text stayed: {left:?}"
    );
    stays_where_it_was_left(&mut bench, left, "a change of the agent");
}
