use std::sync::Arc;

use crate::support::agent::{ready, settle};
use crate::support::pointer::bounds;
use crate::support::{agent_says, feed, open, use_fake_agent};
use ade_core::{AgentStatus, BusEvent, ContextUsage, Effort, PermissionMode, TaskSession};
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::{Pixels, TestAppContext, VisualTestContext, px, size};

const HANGING_PLUS: f32 = 9.4;
const FOUR_LETTERS_AND_A_SIGN: f32 = 44.;
const LEFT: [&str; 4] = [
    ids::COMPOSER_PLUS,
    ids::COMPOSER_MODE,
    ids::COMPOSER_MODEL,
    ids::COMPOSER_EFFORT,
];
const RIGHT: [&str; 5] = [
    ids::USAGE_COMPACT,
    ids::USAGE_CONTEXT,
    ids::COMPOSER_GOAL,
    ids::COMPOSER_STOP,
    ids::COMPOSER_SEND,
];
const ALWAYS: [&str; 5] = [
    ids::COMPOSER_PLUS,
    ids::COMPOSER_MODE,
    ids::COMPOSER_MODEL,
    ids::COMPOSER_EFFORT,
    ids::COMPOSER_STOP,
];

fn assert_in_a_row(told: &str, cx: &mut VisualTestContext) {
    let composer = bounds(cx, ids::COMPOSER).unwrap();
    let mut edge: Pixels = composer.left() - px(HANGING_PLUS);
    for id in LEFT.into_iter().chain(RIGHT) {
        let Some(control) = bounds(cx, id) else {
            assert!(!ALWAYS.contains(&id), "{told}: {id} is gone");
            continue;
        };
        assert!(
            control.left() >= edge - px(0.5),
            "{told}: {id} begins at {:?}, under what ends at {edge:?}",
            control.left()
        );
        assert!(control.size.width >= px(20.), "{told}: {id} is squeezed");
        edge = control.right();
    }
    assert!(edge <= composer.right(), "{told}: the row runs out");
}

#[gpui_kit::test]
fn no_control_of_the_message_box_is_cut_off(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (view, id) = ready(&shell, folder.path(), cx);
    for mode in [
        PermissionMode::Auto,
        PermissionMode::AcceptEdits,
        PermissionMode::Plan,
        PermissionMode::Default,
    ] {
        agent_says(&shell, cx, id, mode);
        for used_tokens in [20_000, 170_000] {
            let mut now = view.read_with(cx, |view, _| {
                TaskSession::clone(view.state().session(id).unwrap())
            });
            now.agent_status = AgentStatus::Working;
            now.context = Some(ContextUsage {
                used_tokens,
                window_tokens: 200_000,
            });
            now.touch();
            now.updated_at += chrono::Duration::milliseconds(5);
            feed(&shell, cx, vec![BusEvent::Session(Arc::new(now))]);
            for (wide, high) in [(880., 640.), (1_000., 700.), (1_100., 700.), (1_440., 900.)] {
                cx.simulate_resize(size(px(wide), px(high)));
                settle(cx);
                settle(cx);
                assert_in_a_row(
                    &format!("{mode:?}, {used_tokens} tokens, {wide}x{high}"),
                    cx,
                );
            }
        }
    }
}

#[gpui_kit::test]
fn the_mode_is_a_whole_word_in_russian_in_the_smallest_window(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (view, id) = ready(&shell, folder.path(), cx);
    agent_says(&shell, cx, id, PermissionMode::Auto);
    let mut now = view.read_with(cx, |view, _| {
        TaskSession::clone(view.state().session(id).unwrap())
    });
    now.agent_status = AgentStatus::Working;
    now.effort = Some(Effort::High);
    now.context = Some(ContextUsage {
        used_tokens: 86_000,
        window_tokens: 200_000,
    });
    now.touch();
    now.updated_at += chrono::Duration::milliseconds(5);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(now))]);
    cx.simulate_resize(size(px(880.), px(640.)));
    settle(cx);
    settle(cx);
    assert_in_a_row("in Russian", cx);
    let mode = bounds(cx, ids::COMPOSER_MODE).unwrap().size.width;
    assert!(mode >= px(FOUR_LETTERS_AND_A_SIGN), "{mode:?}");
}
