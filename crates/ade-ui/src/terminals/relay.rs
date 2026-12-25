use ade_core::SessionId;
use gpui_kit::Context;

use super::{TabId, Terminals, TerminalsEvent};
use crate::terminal::TerminalViewEvent;

impl Terminals {
    pub(super) fn relay(
        &mut self,
        session: SessionId,
        tab: TabId,
        event: TerminalViewEvent,
        cx: &mut Context<Self>,
    ) {
        let is_the_agents = self.tab(session, tab).is_some_and(|tab| tab.agent);
        if event == TerminalViewEvent::Typed && is_the_agents {
            cx.emit(TerminalsEvent::AgentTypedTo(session));
        }
        if event == TerminalViewEvent::Moved && is_the_agents {
            cx.emit(TerminalsEvent::AgentMoved(session));
        }
        if let TerminalViewEvent::NotTyped(bytes) = event {
            return cx.emit(TerminalsEvent::NotTyped(session, bytes));
        }
        if matches!(
            event,
            TerminalViewEvent::Typed | TerminalViewEvent::TitleChanged | TerminalViewEvent::Moved
        ) {
            return;
        }
        if !is_the_agents && matches!(event, TerminalViewEvent::Exited(_)) {
            self.starts_again(session, tab, cx);
        }
        if is_the_agents {
            match event {
                TerminalViewEvent::Started => cx.emit(TerminalsEvent::AgentStarted(session)),
                TerminalViewEvent::Found => cx.emit(TerminalsEvent::AgentFound(session)),
                TerminalViewEvent::Printed => cx.emit(TerminalsEvent::AgentPrinted(session)),
                TerminalViewEvent::Exited(code) => {
                    cx.emit(TerminalsEvent::AgentExited { session, code });
                }
                TerminalViewEvent::Failed => cx.emit(TerminalsEvent::AgentFailed(session)),
                TerminalViewEvent::Typed
                | TerminalViewEvent::TitleChanged
                | TerminalViewEvent::NotTyped(_)
                | TerminalViewEvent::Moved => {}
            }
        }
        cx.notify();
    }
}
