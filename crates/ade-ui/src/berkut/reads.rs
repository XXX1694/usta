use gpui_kit::{Bounds, Pixels, Point, Window, fill, size};

use super::shape::{Frame, Stance};
use super::{Ink, body, smooth};

const LINES: usize = 3;
const FROM: f32 = 506.0;
const ROWS: [f32; LINES] = [118.0, 186.0, 254.0];
const LONG: [f32; LINES] = [74.0, 74.0, 48.0];
const THICK: f32 = 34.0;
const CORNER: f32 = 10.0;
const TILTS: [f32; LINES] = [-3.3, -0.2, 2.9];
const TURNS: f32 = 0.05;
const UNREAD: f32 = 0.4;

fn line_of(at: f32) -> (usize, f32) {
    let now = at.rem_euclid(1.0) * LINES as f32;
    let line = (now as usize).min(LINES - 1);
    let turned = (now - line as f32) / (TURNS * LINES as f32);
    (line, smooth(turned))
}

fn tilt(at: f32) -> f32 {
    let (line, turned) = line_of(at);
    let before = TILTS[(line + LINES - 1) % LINES];
    before + (TILTS[line] - before) * turned
}

fn lit(row: usize, at: f32) -> f32 {
    let (line, turned) = line_of(at);
    let share = |is_read: bool| if is_read { 1.0 } else { UNREAD };
    let before = match line {
        0 => share(true),
        line => share(row < line),
    };
    before + (share(row <= line) - before) * turned
}

pub(super) fn reads(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let stance = Stance {
        tilt: tilt(at),
        ..Stance::default()
    };
    let frame = Frame::new(origin, side, stance);
    body(&frame, ink.body, window);
    for (row, (top, long)) in ROWS.into_iter().zip(LONG).enumerate() {
        let area = size(frame.long(long), frame.long(THICK));
        let bounds = Bounds::new(frame.level((FROM, top)), area);
        let color = ink.body.opacity(lit(row, at));
        window.paint_quad(fill(bounds, color).corner_radii(frame.long(CORNER)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_light_up_from_the_top_and_the_head_follows() {
        for (at, seen, leans) in [
            (0.2, [1.0, UNREAD, UNREAD], TILTS[0]),
            (0.5, [1.0, 1.0, UNREAD], TILTS[1]),
            (0.9, [1.0; 3], TILTS[2]),
        ] {
            let drawn: [f32; LINES] = std::array::from_fn(|row| lit(row, at));
            for (drawn, seen) in drawn.into_iter().zip(seen) {
                assert!((drawn - seen).abs() < 1e-4, "{at}");
            }
            assert!((tilt(at) - leans).abs() < 1e-4, "{at}");
        }
    }

    #[test]
    fn nothing_jumps_from_one_line_to_the_next() {
        let mut before = (tilt(0.0), lit(1, 0.0));
        for step in 1..=1000 {
            let at = step as f32 / 1000.0;
            let now = (tilt(at), lit(1, at));
            assert!((now.0 - before.0).abs() < 0.4, "{at}: {before:?} {now:?}");
            assert!((now.1 - before.1).abs() < 0.05, "{at}: {before:?} {now:?}");
            before = now;
        }
    }
}
