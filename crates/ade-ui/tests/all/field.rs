use std::sync::Arc;
use std::time::Duration;

use crate::support::wakeups::{pass, watch};
use crate::support::{cockpit, feed, frame, open, open_session, project, session, trace};
use ade_core::{AgentStatus, BusEvent, TaskSession, TraceKind};
use ade_ui::craft::{VERBS, clock, verb};
use ade_ui::field::{Side, row, whole_lines};
use ade_ui::{Shell, ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};

const SETTLE: usize = 30;
const ONE_SECOND: usize = 60;
const FADED: usize = 60;
const SHARED_CLOCK_FRAMES: usize = 26;
const GUTTER: f32 = 288.;
const DEPTH: f32 = 240.;
const CELLS: usize = 30;
const LINES: usize = 200;

fn in_a_session(
    status: AgentStatus,
    cx: &mut TestAppContext,
) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (busy, mut events) = harbor_with(status);
    let asked = trace(&busy, TraceKind::Prompt, "Add the unlock").finished();
    events.push(BusEvent::Trace(Arc::new(asked)));
    feed(&shell, cx, events);
    open_session(&shell, cx, busy.id);
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
    frame(cx);
    (shell, cx)
}

fn harbor_with(status: AgentStatus) -> (TaskSession, Vec<BusEvent>) {
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Biometric unlock", status);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    (busy, events)
}

fn hover_gutter(cx: &mut VisualTestContext, nudge: f32) {
    let corner = cx.update(|window, _| window.find(ids::FIELD).bounds().origin);
    cx.simulate_mouse_move(
        point(corner.x + px(GUTTER + nudge), corner.y + px(DEPTH)),
        None,
        Modifiers::none(),
    );
}

fn frames_over(ticks: usize, shell: &Entity<Shell>, cx: &mut VisualTestContext) -> usize {
    let wakeups = watch(shell, cx);
    let mut frames = 0;
    for _ in 0..ticks {
        let before = wakeups.count();
        pass(1, cx);
        if wakeups.count() > before {
            frames += 1;
        }
    }
    frames
}

#[gpui_kit::test]
fn the_background_answers_the_mouse_and_then_rests(cx: &mut TestAppContext) {
    let (shell, cx) = in_a_session(AgentStatus::Idle, cx);
    pass(SETTLE, cx);

    let wakeups = watch(&shell, cx);
    hover_gutter(cx, 0.);
    hover_gutter(cx, 12.);
    pass(ONE_SECOND / 4, cx);
    assert!(wakeups.count() > 0, "moving the mouse lights the glyphs");

    pass(FADED, cx);
    assert_eq!(
        frames_over(ONE_SECOND, &shell, cx),
        0,
        "a resting mouse asks for no frames"
    );
}

#[gpui_kit::test]
fn with_reduced_motion_the_background_ignores_the_mouse(cx: &mut TestAppContext) {
    let (shell, cx) = in_a_session(AgentStatus::Idle, cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(cx);
    pass(SETTLE, cx);

    let wakeups = watch(&shell, cx);
    hover_gutter(cx, 0.);
    hover_gutter(cx, 12.);
    pass(ONE_SECOND, cx);
    assert_eq!(wakeups.count(), 0);
}

#[gpui_kit::test]
fn embers_background_and_shimmer_share_one_clock(cx: &mut TestAppContext) {
    let (shell, cx) = in_a_session(AgentStatus::Working, cx);
    pass(SETTLE, cx);

    let frames = frames_over(ONE_SECOND, &shell, cx);
    assert!(frames > 0, "a working agent keeps the window alive");
    assert!(
        frames <= SHARED_CLOCK_FRAMES,
        "every animation steps on the same 40 ms grid, so a second holds about 25 frames, not {frames}"
    );
}

#[test]
fn background_rows_are_stable_and_stay_in_their_gutter() {
    let mut filled = 0;
    for line in 0..LINES {
        for side in [Side::Left, Side::Right] {
            let first = row(line, side, CELLS);
            let again = row(line, side, CELLS);
            assert_eq!(first.len(), again.len());
            assert!(
                first
                    .iter()
                    .zip(&again)
                    .all(|(a, b)| a.column == b.column && a.ch == b.ch)
            );
            assert!(first.iter().all(|glyph| glyph.column < CELLS));
            assert!(first.windows(2).all(|pair| pair[0].column < pair[1].column));
            for glyph in &first {
                let (from, to) = glyph.word;
                assert!((from..to).contains(&glyph.column) && to <= CELLS);
                let letters = first.iter().filter(|other| other.word == glyph.word);
                assert_eq!(letters.count(), to - from, "a word is drawn whole");
                let mut letters = first.iter().filter(|other| other.word == glyph.word);
                assert!(
                    letters.all(|other| other.phase == glyph.phase && other.base == glyph.base),
                    "its letters light up together"
                );
            }
            filled += usize::from(!first.is_empty());
        }
    }
    let share = filled as f32 / (LINES * 2) as f32;
    assert!(
        (0.2..0.5).contains(&share),
        "about a third of the rows carry code, got {share}"
    );
    assert!(
        row(0, Side::Left, 2).is_empty(),
        "a gutter too narrow stays empty"
    );
}

#[test]
fn no_line_of_code_is_cut_by_the_head_or_the_foot() {
    for (height, foot) in [(900., 132.), (900., 206.), (640., 132.), (40., 0.)] {
        let lines = whole_lines(px(height), px(foot));
        assert!(lines.start as f32 * 20. >= 52.);
        assert!(lines.is_empty() || lines.end as f32 * 20. <= height - foot);
    }
}

#[test]
fn the_craft_verb_turns_every_few_seconds_and_comes_round_again() {
    assert_eq!(verb(Duration::ZERO), VERBS[0]());
    assert_eq!(verb(Duration::from_millis(3_199)), VERBS[0]());
    assert_eq!(verb(Duration::from_millis(3_200)), VERBS[1]());
    let round = Duration::from_millis(3_200 * VERBS.len() as u64);
    assert_eq!(verb(round), VERBS[0]());
}

#[test]
fn the_clock_reads_seconds_then_minutes() {
    assert_eq!(clock(Duration::from_secs(7)), "7s");
    assert_eq!(clock(Duration::from_secs(59)), "59s");
    assert_eq!(clock(Duration::from_secs(65)), "1m 05s");
}
