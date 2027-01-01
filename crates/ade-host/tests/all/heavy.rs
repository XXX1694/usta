use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_core::TerminalId;
use ade_host::wire::{Size, Spawn, ToHost, ToWindow};

use crate::window::{PATIENCE, Room, Screen, Window, shell};

const MEGABYTE: u64 = 1024;
const MOST_MORE: u64 = 64 * MEGABYTE;
const LINES: &str = "i=0; while [ $i -lt 3000 ]; do i=$((i+1)); \
    echo \"$i aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"; done; echo THE-END; read x";

fn told(what: &str, process: u32) -> String {
    let told = Command::new("/bin/ps")
        .args(["-o", what, "-p", &process.to_string()])
        .output()
        .unwrap();
    String::from_utf8(told.stdout).unwrap().trim().to_owned()
}

fn weighs(host: u32) -> u64 {
    told("rss=", host).parse().unwrap()
}

fn told_in(written: &Path) -> impl FnMut() -> u64 + '_ {
    move || {
        let told = std::fs::read_to_string(written).unwrap_or_default();
        told.trim().parse().unwrap_or(0)
    }
}

fn files(host: u32) -> usize {
    let told = Command::new("/usr/sbin/lsof")
        .args(["-p", &host.to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&told.stdout).lines().count()
}

async fn filled(window: &mut Window) -> Screen {
    let mut screen = window.runs(LINES).await;
    window.until(&mut screen, "THE-END").await;
    screen
}

async fn answers(window: &mut Window) {
    let mut screen = window.runs("echo STILL-THERE; read x").await;
    window.until(&mut screen, "STILL-THERE").await;
}

#[tokio::test]
async fn a_window_that_asks_for_pictures_and_looks_at_none_costs_one() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let screen = filled(&mut window).await;
    let (host, terminal) = (window.welcome.pid, screen.shown.terminal);
    let before = weighs(host);
    let mut blind = Window::opens(&room).await;
    for _ in 0..5_000 {
        blind.says(ToHost::Attach(terminal)).await;
    }
    answers(&mut window).await;
    let after = weighs(host);
    assert!(after < before + MOST_MORE, "{before} -> {after} KB");
}

#[tokio::test]
async fn a_window_that_stands_still_costs_one_picture_whatever_the_other_does() {
    let room = Room::new();
    let (mut window, mut still) = (Window::opens(&room).await, Window::opens(&room).await);
    let screen = filled(&mut window).await;
    let (host, terminal) = (window.welcome.pid, screen.shown.terminal);
    still.says(ToHost::Attach(terminal)).await;
    let before = weighs(host);
    for number in 0..600 {
        let size = Size {
            columns: 60 + number % 40,
            rows: 24,
            cell_width: 0,
            cell_height: 0,
        };
        window.says(ToHost::Resize(terminal, size)).await;
    }
    answers(&mut window).await;
    let after = weighs(host);
    assert!(after < before + MOST_MORE, "{before} -> {after} KB");
}

#[tokio::test]
async fn a_program_that_asks_and_never_reads_the_answers_costs_a_megabyte() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let host = window.welcome.pid;
    answers(&mut window).await;
    let before = weighs(host);
    let beside = tempfile::tempdir().unwrap();
    let written = beside.path().join("pieces");
    let asks = format!(
        "stty raw -echo; i=0; while [ $i -lt 32 ]; do \
         yes \"$(printf '\\033[6n\\033[c\\033[6n\\033[c')\" | head -n 100000; \
         i=$((i+1)); echo $i > '{}'; done; printf THE-END; sleep 600",
        written.display()
    );
    let mut screen = window.runs(&asks).await;
    window
        .until_while(&mut screen, "THE-END", told_in(&written))
        .await;
    let after = weighs(host);
    assert!(after < before + MOST_MORE, "{before} -> {after} KB");
}

#[tokio::test]
async fn a_title_without_an_end_costs_nothing_and_the_terminal_goes_on() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let host = window.welcome.pid;
    answers(&mut window).await;
    let before = weighs(host);
    let beside = tempfile::tempdir().unwrap();
    let written = beside.path().join("megabytes");
    let title = format!(
        "printf 'before\\033]0;'; i=0; while [ $i -lt 80 ]; do \
         yes aaaaaaaaaaaaaaa | head -c 1000000; i=$((i+1)); echo $i > '{}'; done; \
         printf '\\007'; echo THE-END; read x",
        written.display()
    );
    let mut screen = window.runs(&title).await;
    window
        .until_while(&mut screen, "THE-END", told_in(&written))
        .await;
    let after = weighs(host);
    assert!(after < before + MOST_MORE, "{before} -> {after} KB");
    assert!(screen.text().contains("before"), "{}", screen.text());
}

#[tokio::test]
async fn what_is_typed_into_a_program_that_does_not_read_costs_a_megabyte() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let host = window.welcome.pid;
    let mut screen = window.runs("stty raw -echo; echo up; sleep 600").await;
    window.until(&mut screen, "up").await;
    let before = weighs(host);
    for _ in 0..200 {
        let typed = vec![b'x'; 1024 * 1024 - 1024];
        window
            .says(ToHost::Input(screen.shown.terminal, typed))
            .await;
    }
    answers(&mut window).await;
    let after = weighs(host);
    assert!(after < before + MOST_MORE, "{before} -> {after} KB");
}

#[tokio::test]
async fn a_large_paste_arrives_whole_and_the_window_hears_of_one_that_does_not() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let counts = "stty raw -echo; echo up; head -c 1500000 | wc -c; echo counted; sleep 600";
    let mut screen = window.runs(counts).await;
    window.until(&mut screen, "up").await;
    let terminal = screen.shown.terminal;
    window
        .says(ToHost::Input(terminal, vec![b'p'; 1_500_000]))
        .await;
    window.until(&mut screen, "1500000").await;
    for _ in 0..2 {
        window
            .says(ToHost::Input(terminal, vec![b'q'; 1_500_000]))
            .await;
    }
    loop {
        if let ToWindow::NotTyped(whose, count) = window.hears().await {
            assert_eq!((whose, count), (terminal, 1_500_000));
            return;
        }
    }
}

#[tokio::test]
async fn a_word_longer_than_any_window_says_is_not_even_read() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let host = window.welcome.pid;
    let mut screen = window.runs("stty raw -echo; echo up; sleep 600").await;
    window.until(&mut screen, "up").await;
    let before = weighs(host);
    for _ in 0..4 {
        let mut rude = Window::opens(&room).await;
        let typed = vec![b'x'; 32 * 1024 * 1024];
        rude.tries(ToHost::Input(screen.shown.terminal, typed))
            .await;
        rude.is_shown_out().await;
    }
    answers(&mut window).await;
    let after = weighs(host);
    assert!(after < before + MOST_MORE, "{before} -> {after} KB");
}

#[tokio::test]
async fn a_window_that_asks_for_nonsense_and_does_not_read_is_let_go() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let host = window.welcome.pid;
    let before = weighs(host);
    let mut rude = Window::opens(&room).await;
    let mut is_let_in = true;
    for _ in 0..200_000 {
        is_let_in = is_let_in && rude.tries(ToHost::Attach(TerminalId::new())).await;
    }
    assert!(!is_let_in, "it never reads what it is told");
    answers(&mut window).await;
    let after = weighs(host);
    assert!(after < before + MOST_MORE, "{before} -> {after} KB");
}

#[tokio::test]
async fn ended_programs_keep_no_file_open_and_only_the_last_are_remembered() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let host = window.welcome.pid;
    let before = files(host);
    let mut not_told_of_its_end = BTreeSet::new();
    for _ in 0..40 {
        let terminal = TerminalId::new();
        let spawn = Spawn::of(terminal, None, &shell("echo gone"));
        window.says(ToHost::Spawn(spawn)).await;
        not_told_of_its_end.insert(terminal);
    }
    while !not_told_of_its_end.is_empty() {
        if let ToWindow::Exited(terminal, _) = window.hears().await {
            not_told_of_its_end.remove(&terminal);
        }
    }
    let closes = async {
        while files(host) > before + 2 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let has_closed = tokio::time::timeout(PATIENCE, closes).await.is_ok();
    assert!(has_closed, "{before} -> {}", files(host));
    drop(window);
    let fewer = async {
        loop {
            let mut again = Window::opens(&room).await;
            let known = again.welcome.terminals.clone();
            if known.len() <= 32 {
                let mut screen = again.attaches(known[0].terminal).await;
                again.until(&mut screen, "gone").await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    tokio::time::timeout(PATIENCE, fewer).await.unwrap();
}
