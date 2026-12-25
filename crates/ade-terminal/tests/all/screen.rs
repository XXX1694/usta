use ade_terminal::{
    CellPoint, CellSide, Cursor, CursorShape, Emulator, GridSize, Palette, Rgb, RowRange, Scroll,
    SelectionKind,
};

fn screen(columns: u16, rows: u16) -> Emulator {
    Emulator::new(GridSize::new(columns, rows))
}

#[test]
fn printed_text_lands_in_rows_and_moves_the_cursor() {
    let mut emulator = screen(40, 6);
    emulator.feed("hello\r\nworld");

    let snapshot = emulator.snapshot();
    assert_eq!((snapshot.columns, snapshot.rows), (40, 6));
    assert_eq!(snapshot.row_text(0), "hello");
    assert_eq!(snapshot.row_text(1), "world");
    assert_eq!(snapshot.text(), "hello\nworld");
    assert_eq!(
        snapshot.cursor,
        Some(Cursor {
            row: 1,
            column: 5,
            shape: CursorShape::Block,
            wide: false,
        })
    );
    assert!(snapshot.lines[2].is_empty());
}

#[test]
fn colours_and_styles_split_a_row_into_spans() {
    let palette = Palette::default();
    let mut emulator = screen(60, 4);
    emulator.feed("\x1b[31mred\x1b[0m plain \x1b[1;3;4;9mloud\x1b[0m");

    let snapshot = emulator.snapshot();
    let red = snapshot.span_at(0, 0).unwrap();
    assert!(red.text.starts_with("red"));
    assert_eq!(red.foreground, palette.ansi[1]);
    assert_eq!(red.background, None);

    let plain = snapshot.span_at(0, 4).unwrap();
    assert!(plain.text.starts_with("plain"));
    assert_eq!(plain.foreground, palette.foreground);
    assert!(!plain.style.bold);

    let loud = snapshot.span_at(0, 10).unwrap();
    assert_eq!(loud.text, "loud");
    assert!(loud.style.bold && loud.style.italic && loud.style.underline && loud.style.strikeout);
    assert_eq!(snapshot.row_text(0), "red plain loud");
}

#[test]
fn indexed_true_colour_inverse_and_dim_resolve_to_rgb() {
    let palette = Palette::default();
    let mut emulator = screen(60, 4);
    emulator.feed(
        "\x1b[38;5;196mA\x1b[0m\x1b[48;2;10;20;30m  \x1b[0m\x1b[7mI\x1b[0m\x1b[2;32mD\x1b[0m",
    );

    let snapshot = emulator.snapshot();
    assert_eq!(
        snapshot.span_at(0, 0).unwrap().foreground,
        Rgb::new(255, 0, 0)
    );
    let filled = snapshot.span_at(0, 1).unwrap();
    assert_eq!(filled.background, Some(Rgb::new(10, 20, 30)));
    assert_eq!((filled.text.as_str(), filled.cells), ("  ", 2));

    let inverse = snapshot.span_at(0, 3).unwrap();
    assert_eq!(inverse.foreground, palette.background);
    assert_eq!(inverse.background, Some(palette.foreground));

    let dim = snapshot.span_at(0, 4).unwrap();
    assert_eq!(dim.foreground, palette.ansi[2].dim());
    assert_eq!(snapshot.background, palette.background);
}

#[test]
fn the_palette_covers_the_cube_the_grays_and_the_named_slots() {
    let palette = Palette::default();
    assert_eq!(palette.indexed(16), Rgb::new(0, 0, 0));
    assert_eq!(palette.indexed(21), Rgb::new(0, 0, 255));
    assert_eq!(palette.indexed(231), Rgb::new(255, 255, 255));
    assert_eq!(palette.indexed(232), Rgb::new(8, 8, 8));
    assert_eq!(palette.indexed(255), Rgb::new(238, 238, 238));
    assert_eq!(palette.by_index(256), palette.foreground);
    assert_eq!(palette.by_index(257), palette.background);
    assert_eq!(palette.by_index(258), palette.cursor);
    assert_eq!(palette.by_index(260), palette.ansi[1].dim());
    assert_eq!(Rgb::hex(0x10_20_30), Rgb::new(16, 32, 48));
}

#[test]
fn wide_and_combining_characters_keep_the_grid_aligned() {
    let mut emulator = screen(20, 3);
    emulator.feed("a你b\r\ne\u{301}x");

    let snapshot = emulator.snapshot();
    let wide = snapshot.span_at(0, 1).unwrap();
    assert_eq!((wide.text.as_str(), wide.column, wide.cells), ("你", 1, 2));
    assert!(!wide.monospace);
    assert_eq!(snapshot.span_at(0, 2).unwrap().text, "你");
    let after = snapshot.span_at(0, 3).unwrap();
    assert_eq!((after.text.as_str(), after.column), ("b", 3));
    assert!(after.monospace);
    assert_eq!(snapshot.row_text(0), "a你b");

    let accented = snapshot.span_at(1, 0).unwrap();
    assert_eq!((accented.text.as_str(), accented.cells), ("e\u{301}", 1));
    assert!(!accented.monospace);
    assert_eq!(snapshot.span_at(1, 1).unwrap().column, 1);
}

#[test]
fn the_lines_of_the_screen_keep_their_indent_wherever_the_view_is_scrolled_to() {
    let mut emulator = screen(20, 5);
    for line in 0..20 {
        emulator.feed(format!("line {line}\r\n"));
    }
    emulator.feed(" 1. Yes\r\n   2. No\r\n\r\nEsc to cancel");
    let lines = ["line 19", " 1. Yes", "   2. No", "", "Esc to cancel"];
    assert_eq!(emulator.lines(), lines);
    emulator.scroll(Scroll::Top);
    assert_eq!(emulator.snapshot().row_text(0), "line 0");
    assert_eq!(emulator.lines(), lines);
}

#[test]
fn old_lines_scroll_into_history_and_back() {
    let mut emulator = screen(20, 5);
    for line in 0..20 {
        emulator.feed(format!("line {line}\r\n"));
    }

    let bottom = emulator.snapshot();
    assert_eq!(bottom.row_text(0), "line 16");
    assert_eq!(bottom.row_text(3), "line 19");
    assert_eq!((bottom.display_offset, bottom.history), (0, 16));
    assert!(bottom.cursor.is_some());

    emulator.scroll(Scroll::Lines(3));
    let scrolled = emulator.snapshot();
    assert_eq!(scrolled.display_offset, 3);
    assert_eq!(scrolled.row_text(0), "line 13");
    assert_eq!(scrolled.cursor, None);

    emulator.scroll(Scroll::Top);
    assert_eq!(emulator.snapshot().row_text(0), "line 0");
    emulator.scroll(Scroll::PageDown);
    assert_eq!(emulator.snapshot().row_text(0), "line 5");
    emulator.scroll(Scroll::Bottom);
    assert_eq!(emulator.snapshot().display_offset, 0);

    let mut short = Emulator::with_scrollback(GridSize::new(20, 5), 4);
    for line in 0..20 {
        short.feed(format!("line {line}\r\n"));
    }
    short.scroll(Scroll::Top);
    let oldest = short.snapshot();
    assert_eq!(oldest.history, 4);
    assert_eq!(oldest.row_text(0), "line 12");
}

#[test]
fn a_selection_is_reported_per_row_and_copies_its_text() {
    let mut emulator = screen(20, 4);
    emulator.feed("hello world\r\nsecond row");
    assert_eq!(emulator.selection_text(), None);

    emulator.begin_selection(SelectionKind::Cells, CellPoint::new(0, 0));
    emulator.extend_selection(CellPoint::new(0, 4).on(CellSide::Right));
    assert_eq!(emulator.selection_text().as_deref(), Some("hello"));
    assert_eq!(
        emulator.snapshot().selection,
        [RowRange {
            row: 0,
            start: 0,
            end: 5,
        }]
    );

    emulator.extend_selection(CellPoint::new(1, 5).on(CellSide::Right));
    assert_eq!(
        emulator.selection_text().as_deref(),
        Some("hello world\nsecond")
    );
    assert_eq!(
        emulator.snapshot().selection,
        [
            RowRange {
                row: 0,
                start: 0,
                end: 20,
            },
            RowRange {
                row: 1,
                start: 0,
                end: 6,
            },
        ]
    );

    emulator.begin_selection(SelectionKind::Words, CellPoint::new(0, 8));
    assert_eq!(emulator.selection_text().as_deref(), Some("world"));
    emulator.begin_selection(SelectionKind::Lines, CellPoint::new(1, 2));
    assert_eq!(emulator.selection_text().as_deref(), Some("second row\n"));

    emulator.clear_selection();
    assert_eq!(emulator.selection_text(), None);
    assert!(emulator.snapshot().selection.is_empty());
}

#[test]
fn resizing_reflows_wrapped_lines() {
    let mut emulator = screen(10, 4);
    emulator.feed("abcdefghijklmno");
    let narrow = emulator.snapshot();
    assert_eq!(narrow.row_text(0), "abcdefghij");
    assert_eq!(narrow.row_text(1), "klmno");

    emulator.resize(GridSize::new(20, 4));
    let wide = emulator.snapshot();
    assert_eq!((wide.columns, wide.rows), (20, 4));
    assert_eq!(wide.row_text(0), "abcdefghijklmno");
    assert_eq!(wide.row_text(1), "");

    emulator.resize(GridSize::new(5, 4));
    assert_eq!(emulator.size(), GridSize::new(5, 4));
    emulator.scroll(Scroll::Top);
    let tiny = emulator.snapshot();
    assert_eq!(tiny.columns, 5);
    assert_eq!(tiny.row_text(0), "abcde");
    assert_eq!(tiny.row_text(1), "fghij");
    assert_eq!(tiny.row_text(2), "klmno");
}

#[test]
fn the_modes_follow_what_the_program_asks_for() {
    let mut emulator = screen(20, 4);
    let idle = emulator.modes();
    assert!(!idle.app_cursor && !idle.bracketed_paste && !idle.alt_screen);
    assert!(!idle.reports_mouse() && !idle.focus_events);
    assert!(idle.alternate_scroll);

    emulator.feed("\x1b[?1h\x1b[?2004h\x1b[?1004h\x1b[?1000h\x1b[?1006h\x1b[?1049h");
    let busy = emulator.modes();
    assert!(busy.app_cursor && busy.bracketed_paste && busy.focus_events);
    assert!(busy.mouse_click && busy.mouse_sgr && busy.alt_screen);
    assert!(!busy.mouse_drag && !busy.mouse_motion);

    emulator.feed("\x1b[?1002h");
    assert!(emulator.modes().mouse_drag && !emulator.modes().mouse_click);
    emulator.feed("\x1b[?1003h");
    assert!(emulator.modes().mouse_motion && !emulator.modes().mouse_drag);

    emulator.feed("\x1b[?1l\x1b[?2004l\x1b[?1004l\x1b[?1003l\x1b[?1006l\x1b[?1049l");
    assert_eq!(emulator.modes(), idle);
}

#[test]
fn the_cursor_can_change_shape_and_hide() {
    let mut emulator = screen(20, 4);
    emulator.feed("\x1b[5 q");
    assert_eq!(emulator.snapshot().cursor.unwrap().shape, CursorShape::Beam);
    emulator.feed("\x1b[3 q");
    assert_eq!(
        emulator.snapshot().cursor.unwrap().shape,
        CursorShape::Underline
    );
    emulator.feed("\x1b[?25l");
    assert_eq!(emulator.snapshot().cursor, None);
    emulator.feed("\x1b[?25h\x1b[2 q你\x08");
    let on_wide = emulator.snapshot().cursor.unwrap();
    assert_eq!(on_wide.shape, CursorShape::Block);
}

#[test]
fn a_full_screen_program_gets_its_own_screen_and_gives_the_old_one_back() {
    let mut emulator = screen(20, 4);
    emulator.feed("shell prompt");
    emulator.feed("\x1b[?1049h\x1b[2J\x1b[3;5Heditor");
    let inside = emulator.snapshot();
    assert_eq!(inside.row_text(0), "");
    assert_eq!(inside.row_text(2), "    editor");
    assert_eq!(inside.history, 0);

    emulator.feed("\x1b[?1049l");
    assert_eq!(emulator.snapshot().text(), "shell prompt");
}

#[test]
fn a_word_that_goes_on_in_the_next_row_is_read_whole() {
    let mut emulator = screen(20, 6);
    emulator.feed("at http://localhost:5173/shop\r\nready\r\n");
    assert_eq!(
        emulator.whole_text(),
        "at http://localhost:5173/shop\nready"
    );
}

#[test]
fn a_word_cut_at_the_edge_is_left_out() {
    let mut emulator = screen(20, 6);
    emulator.feed("\u{1b}[?7lat http://localhost:5173/shop\r\nready\r\n");
    assert_eq!(emulator.snapshot().row_text(0).chars().count(), 20);
    assert_eq!(emulator.whole_text(), "at\nready");
}

#[test]
fn dim_steps_back_towards_a_light_ground_and_stays_as_it_was_on_a_dark_one() {
    let night = Palette::default();
    assert_eq!(night.dimmed(night.foreground), night.foreground.dim());
    let day = Palette {
        foreground: Rgb::hex(0x1a1a1a),
        background: Rgb::hex(0xf5f5f5),
        ..night
    };
    assert_eq!(day.dimmed(day.foreground), Rgb::hex(0x626262));
}

#[test]
fn a_wrapped_line_is_told_whole_and_knows_its_cells() {
    let mut emulator = screen(12, 6);
    emulator.feed("see lib/total.dart:12 ok\r\n\u{65e5} a.rs");
    let snapshot = emulator.snapshot();

    for row in [0, 1] {
        assert_eq!(snapshot.whole_line(row).text(), "see lib/total.dart:12 ok");
    }
    let line = snapshot.whole_line(1);
    assert_eq!(line.byte_at(0, 4), Some(4));
    assert_eq!(line.byte_at(1, 0), Some(12));
    assert_eq!(line.byte_at(2, 0), None);
    let cells: Vec<_> = line
        .rows_of(&(4..21))
        .iter()
        .map(|cells| (cells.row, cells.start, cells.end))
        .collect();
    assert_eq!(cells, [(0, 4, 12), (1, 0, 9)]);

    let wide = snapshot.whole_line(2);
    assert_eq!(wide.text(), "\u{65e5} a.rs");
    assert_eq!((wide.byte_at(2, 0), wide.byte_at(2, 1)), (Some(0), Some(0)));
    assert_eq!(wide.byte_at(2, 3), Some(4));
}

#[test]
fn a_wrapped_name_of_two_byte_letters_keeps_its_cells() {
    let mut emulator = screen(12, 4);
    emulator.feed("see lib/\u{43a}\u{43e}\u{440}\u{437}\u{438}\u{43d}\u{430}.dart:3");
    let line = emulator.snapshot().whole_line(0);
    assert_eq!(line.byte_at(1, 0), Some(16));
    let cells = line.rows_of(&(4..line.text().len()));
    let cells: Vec<_> = cells
        .iter()
        .map(|cells| (cells.row, cells.start, cells.end))
        .collect();
    assert_eq!(cells, [(0, 4, 12), (1, 0, 10)]);
}
