use ade_core::{AgentKind, SessionId};
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Context, FocusHandle, Window};

use crate::cockpit::{CenterView, Cockpit};
use crate::toasts::{self, Toast};

pub(super) struct Vantage {
    view: CenterView,
    selected: Option<SessionId>,
    focus: Option<FocusHandle>,
    in_a_dialog: bool,
}

impl Cockpit {
    pub(super) fn vantage(&self, window: &mut Window, cx: &mut Context<Self>) -> Vantage {
        Vantage {
            view: self.view,
            selected: self.selected,
            focus: window.focused(cx),
            in_a_dialog: window.has_active_dialog(cx),
        }
    }

    pub(super) fn has_not_moved(
        &self,
        since: &Vantage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let now = self.vantage(window, cx);
        let still = if since.in_a_dialog {
            now.in_a_dialog
        } else {
            !now.in_a_dialog && now.focus == since.focus
        };
        still && now.view == since.view && now.selected == since.selected
    }

    pub(super) fn focus_after_dialogs(
        &self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_a_chat = self
            .state
            .session(session)
            .is_some_and(|known| known.agent == AgentKind::Claude);
        if is_a_chat {
            let cockpit = cx.weak_entity();
            window.defer(cx, move |_, cx| {
                cockpit
                    .update(cx, |cockpit, cx| cockpit.give_the_keyboard_to(session, cx))
                    .ok();
            });
            return;
        }
        let terminals = self.terminals.clone();
        window.defer(cx, move |window, cx| {
            terminals.update(cx, |terminals, cx| {
                terminals.focus_active(session, window, cx);
            });
        });
    }

    pub(super) fn say_it_started(
        &self,
        session: SessionId,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view == CenterView::Home {
            return;
        }
        let opener = cx.weak_entity();
        toasts::push(
            Toast::info(say::cockpit::started_in_its_worktree())
                .key(toasts::of_session(session))
                .title(title)
                .on_click(move |_, cx| {
                    opener
                        .update(cx, |cockpit, cx| cockpit.open_session(session, cx))
                        .ok();
                }),
            window,
            cx,
        );
    }
}
