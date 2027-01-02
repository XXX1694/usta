use std::sync::Arc;

use crate::support::agent::{ready, settle};
use crate::support::pointer::bounds;
use crate::support::{agent_says, feed, open, use_fake_agent};
use ade_core::{AgentStatus, BusEvent, ContextUsage, Effort, PermissionMode, TaskSession};
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, TestAppContext, VisualTestContext, px, size};

const HANGING_PLUS: f32 = 9.4;
const THREE_WORDS_AND_A_SIGN: f32 = 120.;
const A_LONG_MODE: f32 = 104.;
const LEFT: [&str; 2] = [ids::COMPOSER_PLUS, ids::COMPOSER_CHOICES];
const RIGHT: [&str; 2] = [ids::COMPOSER_STOP, ids::COMPOSER_SEND];
const ALWAYS: [&str; 3] = [
    ids::COMPOSER_PLUS,
    ids::COMPOSER_CHOICES,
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
fn the_choices_are_whole_in_russian_in_the_smallest_window(cx: &mut TestAppContext) {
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
    let said = bounds(cx, ids::COMPOSER_CHOICES).unwrap().size.width;
    assert!(said >= px(THREE_WORDS_AND_A_SIGN), "{said:?}");
}

fn seen_on_the_choices(cx: &mut VisualTestContext) -> String {
    let at = bounds(cx, ids::COMPOSER_CHOICES).unwrap().center();
    cx.update(|window, _| {
        let drawn = texts(window);
        let seen = drawn.iter().find(|text| text.bounds().contains(&at));
        seen.expect("the choices say something").text().to_owned()
    })
}

#[gpui_kit::test]
fn the_permissions_stay_in_sight_when_the_row_gets_tight(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (view, id) = ready(&shell, folder.path(), cx);
    agent_says(&shell, cx, id, PermissionMode::AcceptEdits);
    let mut now = view.read_with(cx, |view, _| {
        TaskSession::clone(view.state().session(id).unwrap())
    });
    now.agent_status = AgentStatus::Working;
    now.effort = Some(Effort::High);
    now.touch();
    now.updated_at += chrono::Duration::milliseconds(5);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(now))]);
    cx.simulate_resize(size(px(880.), px(684.)));
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("and then", cx);
    });
    settle(cx);
    settle(cx);
    let said = seen_on_the_choices(cx);
    assert!(said.contains(PermissionMode::AcceptEdits.label()), "{said}");
    assert!(
        !said.contains(Effort::High.label()),
        "nothing is tight: {said}"
    );
    let wide = bounds(cx, ids::COMPOSER_CHOICES).unwrap().size.width;
    assert!(wide >= px(A_LONG_MODE), "{wide:?}");
    let choices = bounds(cx, ids::COMPOSER_CHOICES).unwrap();
    let send = bounds(cx, ids::COMPOSER_SEND).unwrap();
    assert!(choices.right() <= send.left(), "{choices:?} {send:?}");
}
