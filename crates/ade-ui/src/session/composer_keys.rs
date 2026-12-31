use gpui_kit::component::input::{Enter, Escape, IndentInline, MoveDown, MoveUp};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Focusable, Stateful};

use super::SessionView;
use super::cards::Towards;

pub(super) fn bound(frame: Stateful<Div>, cx: &mut Context<SessionView>) -> Stateful<Div> {
    frame
        .capture_action(cx.listener(|view, _: &MoveUp, window, cx| {
            if view.slash_open(cx) {
                view.slash_move(-1, cx);
                cx.stop_propagation();
            } else if view.goes_to_the_answers(Towards::Last, window, cx)
                || view.recall_older(window, cx)
            {
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|view, _: &MoveDown, window, cx| {
            if view.slash_open(cx) {
                view.slash_move(1, cx);
                cx.stop_propagation();
            } else if view.goes_to_the_answers(Towards::First, window, cx)
                || view.recall_newer(window, cx)
            {
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|view, enter: &Enter, window, cx| {
            if !enter.shift && view.slash_enter_takes(cx) {
                view.slash_accept(window, cx);
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(SessionView::paste_files))
        .capture_action(cx.listener(SessionView::back_to_the_shelf))
        .capture_action(cx.listener(|view, _: &IndentInline, window, cx| {
            if view.slash_open(cx) {
                view.slash_accept(window, cx);
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|view, _: &Escape, window, cx| {
            if view.leaves_the_dictation(window, cx) {
                return cx.stop_propagation();
            }
            let typing = view.composer.read(cx).focus_handle(cx).is_focused(window);
            if view.slash_open(cx) {
                view.slash_close(cx);
                cx.stop_propagation();
            } else if view.goal.mode {
                view.leave_goal_mode(cx);
                cx.stop_propagation();
            } else if view.leaves_it_as_it_was(window, cx)
                || view.finds_no_more(window, cx)
                || typing && view.stop_agent(cx)
            {
                cx.stop_propagation();
            }
        }))
}
