use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ade_terminal::{Command, GridSize, SpawnOptions, Terminal};

const CELL: usize = 24;
const WIDEST: usize = 512;
const HISTORY: usize = 3_000;
const ROWS: u16 = 24;
const HIDDEN: usize = 24;
const PATIENCE: Duration = Duration::from_secs(60);

struct Counting;

static ROWS_WITH_ROOM_FOR: [AtomicUsize; WIDEST] = [const { AtomicUsize::new(0) }; WIDEST];

fn counted(layout: Layout) -> Option<&'static AtomicUsize> {
    let is_a_row = layout.size().is_multiple_of(CELL);
    ROWS_WITH_ROOM_FOR
        .get(layout.size() / CELL)
        .filter(|_| is_a_row)
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if let Some(rows) = counted(layout) {
            rows.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if let Some(rows) = counted(layout) {
            rows.fetch_sub(1, Ordering::Relaxed);
        }
        unsafe { System.dealloc(block, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

fn rows_with_room_for(columns: u16) -> usize {
    ROWS_WITH_ROOM_FOR[usize::from(columns)].load(Ordering::Relaxed)
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !done() {
        assert!(Instant::now() < deadline, "it never came to this: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn full(columns: u16, then: &str) -> Terminal {
    let prints = format!("yes 'a line of the history' | head -n 4000; {then}");
    let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", &prints]))
        .with_size(GridSize::new(columns, ROWS))
        .with_scrollback(HISTORY);
    let (terminal, _) = Terminal::spawn(options).unwrap();
    until("the history is full", || terminal.history() == HISTORY);
    terminal
}

#[test]
fn a_history_gives_back_its_spare_room_after_the_width_has_changed() {
    for (from, spare, to) in [(83, 166, 131), (211, 211, 137)] {
        let terminal = full(from, "cat");
        assert!(rows_with_room_for(from) >= HISTORY);
        terminal.resize(GridSize::new(to, ROWS));
        until("every row is as wide as the screen", || {
            rows_with_room_for(to) >= HISTORY && rows_with_room_for(spare) <= HIDDEN
        });
        assert_eq!(terminal.history(), HISTORY);
        let shown = terminal.lines().join("\n");
        assert!(shown.contains("a line of the history"), "{shown}");
    }
}

#[test]
fn a_history_behind_a_full_screen_program_gives_its_room_back_afterwards() {
    let hides = "read go; printf '\\033[?1049h'; read go; printf '\\033[?1049lback'; cat";
    let terminal = full(89, hides);
    terminal.send_text("\n");
    until("the program takes the screen", || {
        terminal.modes().alt_screen
    });
    terminal.resize(GridSize::new(139, ROWS));
    thread::sleep(Duration::from_millis(700));
    assert!(rows_with_room_for(178) >= HISTORY, "it is out of reach");
    terminal.send_text("\n");
    until("every row is as wide as the screen", || {
        terminal.snapshot();
        rows_with_room_for(139) >= HISTORY && rows_with_room_for(178) <= HIDDEN
    });
}
