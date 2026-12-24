use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

use ade_ui::ids;
use gpui_kit::TestAppContext;

use super::{FRAMES, Frames, memory, wheel, within_budget};
use crate::support::history::{history, set_commits, show_commits, told};
use crate::support::repo::Repo;
use crate::support::{frame, open, wait_until};

const COMMITS: usize = 50_000;
const LANES: usize = 6;

fn long_history(repo: &Repo) {
    let mut child = Command::new("/usr/bin/git")
        .arg("-C")
        .arg(&repo.root)
        .args(["fast-import", "--quiet", "--force"])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stream = String::new();
    let mut tips = [1usize; LANES];
    for mark in 1..=COMMITS {
        let lane = if mark % 3 == 0 { mark / 3 % LANES } else { 0 };
        let subject = format!("feat(ui): step {mark} of a long story that goes on and on");
        stream.push_str(&format!(
            "commit refs/heads/lane-{lane}\nmark :{mark}\ncommitter Usta <u@example.invalid> {} +0000\ndata {}\n{subject}\n",
            1_600_000_000 + mark * 60,
            subject.len(),
        ));
        if mark > 1 {
            stream.push_str(&format!("from :{}\n", tips[lane]));
        }
        if lane == 0 && mark % 7 == 1 && mark > LANES * 9 {
            let side = mark / 7 % (LANES - 1) + 1;
            stream.push_str(&format!("merge :{}\n", tips[side]));
            tips[side] = mark;
        }
        stream.push('\n');
        tips[lane] = mark;
    }
    stream.push_str(&format!("reset refs/heads/main\nfrom :{}\n\n", tips[0]));
    let mut pipe = child.stdin.take().unwrap();
    pipe.write_all(stream.as_bytes()).unwrap();
    drop(pipe);
    assert!(child.wait().unwrap().success());
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_history_of_50000_commits_scrolls_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let repo = Repo::new();
    long_history(&repo);
    set_commits(&shell, false, cx);
    let _told = told(&shell, repo, cx);
    memory("before_the_history");
    let began = Instant::now();
    show_commits(&shell, cx);
    wait_until(cx, "the first screen", |cx| history(&shell, cx).is_some());
    let first = began.elapsed();
    wait_until(cx, "the whole history", |cx| {
        history(&shell, cx).is_some_and(|told| told.is_whole())
    });
    let ms = |took: std::time::Duration| took.as_secs_f64() * 1_000.;
    println!(
        "PERF commits_{COMMITS} first_screen_ms={:.0} whole_ms={:.0} lanes={}",
        ms(first),
        ms(began.elapsed()),
        history(&shell, cx).unwrap().width()
    );
    memory("after_50000_commits");
    frame(cx);
    let mut scroll = Frames::new("commits_50000_scroll_240_px_a_frame");
    for at in 0..FRAMES {
        let by = if at < FRAMES / 2 { -240. } else { 240. };
        scroll.frame(cx, |cx| wheel(cx, ids::COMMITS_SCROLL, by));
    }
    within_budget(scroll.report(), "a scrolled history");
    let mut jump = Frames::new("commits_50000_scroll_90000_px_a_frame");
    for at in 0..FRAMES {
        let by = if at % 30 < 15 { -90_000. } else { 90_000. };
        jump.frame(cx, |cx| wheel(cx, ids::COMMITS_SCROLL, by));
    }
    within_budget(jump.report(), "a history dragged from end to end");
}
