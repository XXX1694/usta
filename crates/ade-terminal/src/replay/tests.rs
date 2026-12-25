use std::fmt::Write as _;

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Row;
use alacritty_terminal::index::Column;
use alacritty_terminal::term::Config;
use alacritty_terminal::vte::ansi::Processor;

use super::*;
use crate::{Emulator, GridSize};

const COLUMNS: u16 = 24;
const LINES: u16 = 7;
const HISTORY: usize = 40;

struct Stand {
    term: Term<VoidListener>,
    parser: Processor,
}

impl Stand {
    fn new(size: GridSize) -> Self {
        let config = Config {
            scrolling_history: HISTORY,
            ..Config::default()
        };
        Self {
            term: Term::new(config, &size, VoidListener),
            parser: Processor::new(),
        }
    }

    fn feed(&mut self, bytes: impl AsRef<[u8]>) {
        self.parser.advance(&mut self.term, bytes.as_ref());
    }
}

fn is_orphan(row: &Row<Cell>, column: usize) -> bool {
    let is = |column: usize, flag: Flags| row[Column(column)].flags.contains(flag);
    is(column, Flags::WIDE_CHAR_SPACER) && (column == 0 || !is(column - 1, Flags::WIDE_CHAR))
}

fn has_an_orphan(term: &Term<VoidListener>) -> bool {
    let grid = term.grid();
    (grid.topmost_line().0..=grid.bottommost_line().0).any(|line| {
        let row = &grid[Line(line)];
        let is_wide_at_the_edge = row[grid.last_column()].flags.contains(Flags::WIDE_CHAR);
        is_wide_at_the_edge || (0..row.len()).any(|column| is_orphan(row, column))
    })
}

fn cell(row: &Row<Cell>, column: usize, meant: Flags) -> String {
    let cell = &row[Column(column)];
    let is_unseen = column + 1 == row.len() || cell.flags.contains(Flags::WIDE_CHAR_SPACER);
    let is_cut_off = column + 1 == row.len() && cell.flags.contains(Flags::WIDE_CHAR);
    let meant = if is_cut_off {
        meant - Flags::WIDE_CHAR
    } else {
        meant
    };
    let sign = match cell.c {
        '\t' if is_unseen => ' ',
        _ if is_cut_off => ' ',
        sign => sign,
    };
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        sign,
        cell.fg,
        cell.bg,
        cell.flags & meant,
        cell.zerowidth().unwrap_or_default(),
        cell.underline_color(),
        cell.hyperlink().map(|link| link.uri().to_owned()),
    )
}

fn cursor(cursor: &Cursor<Cell>) -> String {
    let charsets = GROUPS.map(|(index, _)| cursor.charsets[index]);
    let look = &cursor.template;
    format!(
        "{:?} {} {:?} {:?} {:?} {:?} {charsets:?}",
        cursor.point, cursor.input_needs_wrap, look.fg, look.bg, look.flags, look.extra
    )
}

fn lines_of(term: &Term<VoidListener>, with_wraps: bool) -> Vec<String> {
    let grid = term.grid();
    let mut told = Vec::new();
    let mut line = grid.topmost_line();
    while line <= grid.bottommost_line() {
        let row = &grid[line];
        let is_overwritten = grid.cursor.input_needs_wrap && grid.cursor.point.line == line;
        let goes_on = with_wraps && line < grid.bottommost_line() && !is_overwritten;
        let begins_wide = line < grid.bottommost_line()
            && grid[line + Line(1)][Column(0)]
                .flags
                .contains(Flags::WIDE_CHAR);
        let mut at_the_edge = Flags::all();
        at_the_edge.set(Flags::WRAPLINE, goes_on);
        at_the_edge.set(Flags::LEADING_WIDE_CHAR_SPACER, goes_on && begins_wide);
        let inside = !(Flags::WRAPLINE | Flags::LEADING_WIDE_CHAR_SPACER);
        for column in 0..grid.columns() {
            let is_last = column + 1 == row.len();
            let flags = row[Column(column)].flags;
            if is_last
                && with_wraps
                && begins_wide
                && flags.contains(Flags::LEADING_WIDE_CHAR_SPACER)
            {
                told.push(format!("{} leaves room for a wide letter", line.0));
                continue;
            }
            let is_blank = matches!(row[Column(column)].c, ' ' | '\t');
            let is_cut_off = flags.contains(Flags::WIDE_CHAR);
            if is_last && !with_wraps && (is_blank || is_cut_off) {
                told.push(format!("{} ends in nothing", line.0));
                continue;
            }
            let mut meant = if is_last { at_the_edge } else { inside };
            meant.set(Flags::WIDE_CHAR_SPACER, !is_orphan(row, column));
            told.push(format!("{}:{column} {}", line.0, cell(row, column, meant)));
        }
        line += Line(1);
    }
    told.push(format!("cursor {}", cursor(&grid.cursor)));
    told.push(format!("saved {}", cursor(&grid.saved_cursor)));
    told
}

fn told(stand: &mut Stand, with_wraps: bool) -> Vec<String> {
    let term = &mut stand.term;
    let mut told = lines_of(term, with_wraps);
    told.push(format!("{:?} {:?}", term.mode(), term.cursor_style()));
    told.push(format!("region {:?}", probes::region(term)));
    let columns = term.columns();
    let stops = probes::tabs(term).into_iter();
    let stops: Vec<usize> = stops.filter(|column| column + 1 < columns).collect();
    told.push(format!("tabs {stops:?}"));
    told.push(format!("second {}", probes::is_second_charset_active(term)));
    for index in 0..259_usize {
        if let Some(color) = term.colors()[index] {
            told.push(format!("color {index} {color:?}"));
        }
    }
    if term.mode().contains(TermMode::ALT_SCREEN) {
        let shown = term.grid().clone();
        term.swap_alt();
        told.extend(
            lines_of(term, with_wraps)
                .into_iter()
                .map(|line| format!("under {line}")),
        );
        term.swap_alt();
        *term.grid_mut() = shown;
    }
    told
}

fn is_the_same(first: &[String], second: &[String], why: &str) {
    let other = first.iter().zip(second).find(|(one, two)| one != two);
    assert_eq!(other, None, "{why}");
    assert_eq!(first.len(), second.len(), "{why}");
}

fn stands_out_of_reach(stand: &mut Stand) -> bool {
    let region = probes::region(&mut stand.term);
    let line = stand.term.grid().cursor.point.line.0;
    stand.term.mode().contains(TermMode::ORIGIN) && !region.contains(&line)
}

struct Dice(u64);

impl Dice {
    fn up_to(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 11).unwrap() % most
    }

    fn one<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.up_to(of.len())]
    }
}

const LOOKS: [&str; 16] = [
    "0",
    "1",
    "2",
    "3",
    "4",
    "4:3",
    "7",
    "8",
    "9",
    "31",
    "94",
    "42",
    "103",
    "38;5;120",
    "48;2;9;8;7",
    "58;5;3",
];
const MODES: [&str; 13] = [
    "1", "7", "25", "1000", "1002", "1003", "1004", "1005", "1006", "1007", "1042", "2004", "6",
];
const WIDE: [&str; 4] = ["你好", "🦀", "e\u{301}", "字"];

fn step(dice: &mut Dice, has_wide: bool) -> String {
    let line = 1 + dice.up_to(usize::from(LINES) + 1);
    let column = 1 + dice.up_to(usize::from(COLUMNS) + 1);
    match dice.up_to(26) {
        0..=5 => "word ".repeat(1 + dice.up_to(9)),
        6 if has_wide => dice.one(&WIDE).repeat(1 + dice.up_to(9)),
        6 | 23 => format!("\x1b[{}P", 1 + dice.up_to(5)),
        7 => "\r\n".repeat(1 + dice.up_to(4)),
        8 => "\t".repeat(1 + dice.up_to(3)),
        9 | 10 => format!("\x1b[{}m", dice.one(&LOOKS)),
        11 => format!("\x1b[{line};{column}H"),
        12 => format!("\x1b[{}{}", dice.up_to(3), dice.one(&["J", "K", "X", "@"])),
        13 => format!("\x1b[{};{}r", 1 + dice.up_to(3), 4 + dice.up_to(4)),
        14 => dice
            .one(&["\x1b[2L", "\x1b[2M", "\x1b[S", "\x1b[T", "\x1bM"])
            .to_owned(),
        15 => dice.one(&["\x1b[?1049h\x1b7", "\x1b[?1049l"]).to_owned(),
        16 => format!("\x1b[?{}{}", dice.one(&MODES), dice.one(&["h", "l"])),
        17 => dice
            .one(&["\x1b7", "\x1b8", "\r", "\x08", "\x1b=", "\x1b>"])
            .to_owned(),
        18 => dice
            .one(&["\x1b(0", "\x1b)0", "\x1b(B", "\x0e", "\x0f"])
            .to_owned(),
        19 => dice.one(&["\x1b[3g", "\x1bH", "\x1b[g"]).to_owned(),
        20 => dice
            .one(&["\x1b]4;7;#112233\x07", "\x1b]11;#010203\x07", "\x1b[5 q"])
            .to_owned(),
        21 => dice
            .one(&["\x1b]8;id=1;https://usta.dev\x07", "\x1b]8;;\x07"])
            .to_owned(),
        22 if !has_wide => dice
            .one(&["\x1b[4h", "\x1b[4l", "\x1b[20h", "\x1b[20l"])
            .to_owned(),
        _ => "x".to_owned(),
    }
}

fn a_replay_goes_on_like_the_first(seed: u64, has_wide: bool) {
    let size = GridSize::new(COLUMNS, LINES);
    let mut dice = Dice(seed);
    let mut first = Stand::new(size);
    let mut written = String::new();
    for _ in 0..6 {
        for _ in 0..12 {
            let step = step(&mut dice, has_wide);
            let _ = write!(written, "{step}");
            first.feed(&step);
        }
        let before = told(&mut first, true);
        let replay = of(&mut first.term, usize::MAX);
        let looked = told(&mut first, true);
        is_the_same(
            &before,
            &looked,
            &format!("a look changes nothing: {written:?}"),
        );
        let mut second = Stand::new(size);
        second.feed(&replay);
        let why = format!(
            "seed {seed} {written:?}\n{:?}",
            String::from_utf8_lossy(&replay)
        );
        let mut after = told(&mut second, true);
        if stands_out_of_reach(&mut first) {
            let mut before = before;
            before.retain(|line| !line.starts_with("saved"));
            after.retain(|line| !line.starts_with("saved"));
            is_the_same(&before, &after, &why);
            return;
        }
        is_the_same(&before, &after, &why);
        if has_an_orphan(&first.term) {
            return;
        }
        for _ in 0..12 {
            let step = step(&mut dice, has_wide);
            let _ = write!(written, "{step}");
            first.feed(&step);
            second.feed(&step);
        }
        let later = (told(&mut first, false), told(&mut second, false));
        is_the_same(&later.0, &later.1, &format!("later, {why}"));
    }
}

#[test]
fn whatever_a_program_wrote_its_replay_goes_on_like_the_first() {
    for seed in 1..=200 {
        a_replay_goes_on_like_the_first(seed * 7_919, false);
    }
}

#[test]
fn half_a_wide_letter_stays_on_the_screen() {
    let size = GridSize::new(COLUMNS, LINES);
    for cut in [
        "\x1b[1;3H\x1b[X",
        "\x1b[1;3H\x1b[K",
        "\x1b[1;2H\x1b[2P\x1b[1;1H\x1b[@",
    ] {
        let mut first = Emulator::new(size);
        first.feed(format!("a你b{cut}"));
        let mut second = Emulator::new(size);
        second.feed(first.replay());
        assert_eq!(second.snapshot(), first.snapshot(), "{cut:?}");
        assert_eq!(second.whole_text(), first.whole_text(), "{cut:?}");
    }
}

#[test]
fn every_mode_is_written_down_or_named_as_left_out() {
    let written = PRIVATE_MODES
        .iter()
        .chain(&PLAIN_MODES)
        .map(|(flag, _)| *flag);
    let left_out = LEFT_OUT.iter().map(|(flag, _)| *flag);
    let known: Vec<TermMode> = written
        .chain(left_out)
        .chain([TermMode::APP_KEYPAD])
        .collect();
    for (name, flag) in TermMode::all().iter_names() {
        if flag.bits().is_power_of_two() {
            assert_eq!(known.iter().filter(|it| **it == flag).count(), 1, "{name}");
        }
    }
}

#[test]
fn letters_of_two_cells_come_back_whole() {
    for seed in 1..=200 {
        a_replay_goes_on_like_the_first(seed * 104_729, true);
    }
}

#[test]
fn a_replay_taken_in_the_middle_of_a_sequence_is_finished_by_the_next_bytes() {
    let whole = "plain \x1b[1;31mred ж你 \x1b]0;title\x1b\\ \x1b[?2026hframe\x1b[?2026l end\r\n";
    let size = GridSize::new(COLUMNS, LINES);
    let mut expected = Emulator::new(size);
    expected.feed(whole);
    for cut in 0..=whole.len() {
        let (begin, rest) = whole.as_bytes().split_at(cut);
        let mut first = Emulator::new(size);
        first.feed(begin);
        let mut second = Emulator::new(size);
        second.feed(first.replay());
        second.feed(first.takes(rest));
        assert_eq!(second.snapshot(), expected.snapshot(), "cut at {cut}");
        assert_eq!(second.whole_text(), expected.whole_text(), "cut at {cut}");
    }
}

#[test]
fn a_long_history_comes_back_whole_and_is_not_large() {
    let size = GridSize::new(200, 50);
    let mut first = Emulator::with_scrollback(size, 10_000);
    for line in 0..10_500 {
        first.feed(format!(
            "\x1b[3{}m{line} {}\r\n",
            line % 8,
            "word ".repeat(30)
        ));
    }
    let replay = first.replay();
    let mut second = Emulator::with_scrollback(size, 10_000);
    second.feed(&replay);
    assert_eq!(second.replay(), replay, "every line of the history");
    assert!(replay.len() < 4 * 1024 * 1024);
}

#[test]
fn a_history_too_large_for_a_frame_comes_back_with_its_newest_lines() {
    let size = GridSize::new(40, 5);
    let mut first = Emulator::with_scrollback(size, 2_000);
    for line in 0..3_000 {
        first.feed(format!("\x1b[3{}mline {line}\r\n", line % 8));
    }
    let whole = first.replay().len();
    for most in [whole / 2, whole / 20, 100] {
        let replay = first.replay_within(most);
        let mut second = Emulator::with_scrollback(size, 2_000);
        second.feed(&replay);
        assert_eq!(second.whole_text(), first.whole_text());
        assert!(
            replay.len() <= most || most == 100,
            "{} {most}",
            replay.len()
        );
        assert!(replay.len() * 3 > most, "as much as fits: {}", replay.len());
    }
    assert_eq!(first.replay_within(whole).len(), whole);
}
