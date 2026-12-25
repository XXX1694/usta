mod pen;
mod probes;
mod rows;

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Cursor, Dimensions as _};
use alacritty_terminal::index::Line;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::{Term, TermMode};
use alacritty_terminal::vte::ansi::{CharsetIndex, CursorShape, NamedColor, Rgb, StandardCharset};

use pen::Pen;

const EVERY_TAB: usize = 8;
const GROUPS: [(CharsetIndex, char); 4] = [
    (CharsetIndex::G0, '('),
    (CharsetIndex::G1, ')'),
    (CharsetIndex::G2, '*'),
    (CharsetIndex::G3, '+'),
];
const PRIVATE_MODES: [(TermMode, u16); 14] = [
    (TermMode::APP_CURSOR, 1),
    (TermMode::LINE_WRAP, 7),
    (TermMode::SHOW_CURSOR, 25),
    (TermMode::MOUSE_REPORT_CLICK, 1000),
    (TermMode::MOUSE_DRAG, 1002),
    (TermMode::MOUSE_MOTION, 1003),
    (TermMode::FOCUS_IN_OUT, 1004),
    (TermMode::UTF8_MOUSE, 1005),
    (TermMode::SGR_MOUSE, 1006),
    (TermMode::ALTERNATE_SCROLL, 1007),
    (TermMode::URGENCY_HINTS, 1042),
    (TermMode::BRACKETED_PASTE, 2004),
    (TermMode::ORIGIN, 6),
    (TermMode::ALT_SCREEN, 1049),
];
const PLAIN_MODES: [(TermMode, u16); 2] =
    [(TermMode::INSERT, 4), (TermMode::LINE_FEED_NEW_LINE, 20)];

#[cfg(test)]
const LEFT_OUT: [(TermMode, &str); 6] = [
    (TermMode::VI, "nobody moves through a held terminal"),
    (
        TermMode::DISAMBIGUATE_ESC_CODES,
        "the keyboard of kitty is off",
    ),
    (TermMode::REPORT_EVENT_TYPES, "the keyboard of kitty is off"),
    (
        TermMode::REPORT_ALTERNATE_KEYS,
        "the keyboard of kitty is off",
    ),
    (
        TermMode::REPORT_ALL_KEYS_AS_ESC,
        "the keyboard of kitty is off",
    ),
    (
        TermMode::REPORT_ASSOCIATED_TEXT,
        "the keyboard of kitty is off",
    ),
];

pub(crate) fn of<T: EventListener>(term: &mut Term<T>, history: usize) -> Vec<u8> {
    let mut pen = Pen::default();
    if term.mode().contains(TermMode::ALT_SCREEN) {
        let shown = term.grid().clone();
        term.swap_alt();
        screen(&mut pen, term, history);
        stand(&mut pen, term, &term.grid().cursor);
        term.swap_alt();
        *term.grid_mut() = shown;
        pen.say("\x1b[?1049h");
        pen.rests();
        plain_letters(&mut pen);
        pen.say("\x1b[2J\x1b[H");
    }
    screen(&mut pen, term, history);
    colors(&mut pen, term);
    let region = probes::region(term);
    let tabs = probes::tabs(term);
    let is_second = probes::is_second_charset_active(term);
    pen.say(&format!("\x1b[{};{}r", region.start + 1, region.end));
    stops(&mut pen, &tabs, term.columns());
    let cursor = &term.grid().cursor;
    let is_bound = term.mode().contains(TermMode::ORIGIN);
    if is_bound && !region.contains(&cursor.point.line.0) {
        stand(&mut pen, term, cursor);
        pen.say("\x1b7");
        modes(&mut pen, *term.mode());
        pen.say("\x1b8");
    } else {
        modes(&mut pen, *term.mode());
        let origin = if is_bound { region.start } else { 0 };
        stand_in(&mut pen, term, cursor, origin);
    }
    style(&mut pen, term);
    if is_second {
        pen.say("\x0e");
    }
    pen.done()
}

fn screen<T>(pen: &mut Pen, term: &Term<T>, history: usize) {
    rows::write(pen, term.grid(), history);
    let grid = term.grid();
    let saved = &grid.saved_cursor;
    stand(pen, term, saved);
    pen.say("\x1b7");
    let line = saved.point.line;
    let wrapped = grid[line][grid.last_column()]
        .flags
        .contains(Flags::WRAPLINE);
    if saved.input_needs_wrap && wrapped && line < grid.bottommost_line() {
        plain_letters(pen);
        rows::glyph(pen, &grid[line + 1], 0);
    }
}

fn plain_letters(pen: &mut Pen) {
    for (_, sign) in GROUPS {
        pen.say(&format!("\x1b{sign}B"));
    }
}

fn stand<T>(pen: &mut Pen, term: &Term<T>, cursor: &Cursor<Cell>) {
    stand_in(pen, term, cursor, 0);
}

fn stand_in<T>(pen: &mut Pen, term: &Term<T>, cursor: &Cursor<Cell>, origin: i32) {
    plain_letters(pen);
    let (line, column) = (cursor.point.line, cursor.point.column.0);
    let row = &term.grid()[line.max(Line(0))];
    let is_spacer = row[cursor.point.column]
        .flags
        .contains(Flags::WIDE_CHAR_SPACER);
    let begin = match cursor.input_needs_wrap && is_spacer {
        true => column.saturating_sub(1),
        false => column,
    };
    pen.say(&format!("\x1b[{};{}H", line.0 - origin + 1, begin + 1));
    if cursor.input_needs_wrap {
        rows::edge(pen, row, begin);
    }
    pen.looks_like(&cursor.template);
    for (index, sign) in GROUPS {
        if cursor.charsets[index] == StandardCharset::SpecialCharacterAndLineDrawing {
            pen.say(&format!("\x1b{sign}0"));
        }
    }
}

fn stops(pen: &mut Pen, tabs: &[usize], columns: usize) {
    let usual: Vec<usize> = (1..columns)
        .filter(|column| column.is_multiple_of(EVERY_TAB))
        .collect();
    let inner = |tabs: &[usize]| -> Vec<usize> {
        tabs.iter()
            .copied()
            .filter(|column| column + 1 < columns)
            .collect()
    };
    if inner(tabs) == inner(&usual) {
        return;
    }
    pen.say("\x1b[3g");
    for column in tabs {
        pen.say(&format!("\x1b[{}G\x1bH", column + 1));
    }
}

fn modes(pen: &mut Pen, mode: TermMode) {
    let usual = TermMode::default();
    let sign = |is_on: bool| if is_on { 'h' } else { 'l' };
    for (flag, number) in PLAIN_MODES {
        if mode.contains(flag) != usual.contains(flag) {
            pen.say(&format!("\x1b[{number}{}", sign(mode.contains(flag))));
        }
    }
    for (flag, number) in PRIVATE_MODES {
        let is_news = mode.contains(flag) != usual.contains(flag);
        if is_news && flag != TermMode::ALT_SCREEN {
            pen.say(&format!("\x1b[?{number}{}", sign(mode.contains(flag))));
        }
    }
    if mode.contains(TermMode::APP_KEYPAD) {
        pen.say("\x1b=");
    }
}

fn style<T>(pen: &mut Pen, term: &Term<T>) {
    let style = term.cursor_style();
    let shape = match style.shape {
        CursorShape::Underline => 4,
        CursorShape::Beam => 6,
        _ => 2,
    };
    let number = shape - u8::from(style.blinking);
    if number != 2 {
        pen.say(&format!("\x1b[{number} q"));
    }
}

fn colors<T>(pen: &mut Pen, term: &Term<T>) {
    let hex = |color: Rgb| format!("rgb:{:02x}/{:02x}/{:02x}", color.r, color.g, color.b);
    for index in 0..=u8::MAX {
        if let Some(color) = term.colors()[usize::from(index)] {
            pen.say(&format!("\x1b]4;{index};{}\x1b\\", hex(color)));
        }
    }
    let named = [
        (NamedColor::Foreground, 10),
        (NamedColor::Background, 11),
        (NamedColor::Cursor, 12),
    ];
    for (name, number) in named {
        if let Some(color) = term.colors()[name] {
            pen.say(&format!("\x1b]{number};{}\x1b\\", hex(color)));
        }
    }
}

#[cfg(test)]
mod tests;
