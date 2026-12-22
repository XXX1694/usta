use std::rc::{Rc, Weak};

use ade_core::AgentStatus;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::{App, Entity, Global, Styled as _, Window};

use crate::cockpit::Cockpit;
use crate::tokens::radius;

pub fn warning(working: usize, running: usize, queued: usize) -> Option<String> {
    let stopped = match running {
        0 => None,
        1 => Some("One terminal is still running and will be stopped.".to_owned()),
        many => Some(format!(
            "{many} terminals are still running and will be stopped."
        )),
    };
    let stopped = stopped.map(|stopped| match working {
        0 => stopped,
        1 => format!("One agent is still working. {stopped}"),
        many => format!("{many} agents are still working. {stopped}"),
    });
    let lost = match queued {
        0 => None,
        1 => Some("One queued message will be lost.".to_owned()),
        many => Some(format!("{many} queued messages will be lost.")),
    };
    let said: Vec<String> = stopped.into_iter().chain(lost).collect();
    (!said.is_empty()).then(|| said.join(" "))
}

pub fn blocker(cockpit: &Entity<Cockpit>, cx: &App) -> Option<String> {
    let view = cockpit.read(cx);
    let terminals = view.terminals().read(cx);
    let working = view
        .state()
        .sessions()
        .iter()
        .filter(|session| session.agent_status == AgentStatus::Working)
        .filter(|session| terminals.running_in(session.id, cx) > 0)
        .count();
    warning(working, terminals.running(cx), view.queued_messages())
}

#[derive(Default)]
struct Asked(Weak<()>);

impl Global for Asked {}

fn is_asking(window: &mut Window, cx: &mut App) -> bool {
    let asked = cx.default_global::<Asked>().0.strong_count() > 0;
    asked && window.has_active_dialog(cx)
}

pub fn request(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> bool {
    let Some(note) = blocker(cockpit, cx) else {
        cx.quit();
        return true;
    };
    if is_asking(window, cx) {
        return false;
    }
    let question = Rc::new(());
    cx.set_global(Asked(Rc::downgrade(&question)));
    window.open_alert_dialog(cx, move |alert, _, _| {
        let asked = Rc::clone(&question);
        alert
            .rounded(radius::XL)
            .confirm()
            .title("Quit Usta?")
            .description(note.clone())
            .ok_text("Quit")
            .ok_variant(ButtonVariant::Danger)
            .on_close(move |_, _, cx| {
                if cx.global::<Asked>().0.ptr_eq(&Rc::downgrade(&asked)) {
                    cx.set_global(Asked::default());
                }
            })
            .on_ok(|_, _, cx| {
                cx.quit();
                true
            })
    });
    false
}

#[cfg(test)]
mod tests {
    use super::warning;

    #[test]
    fn the_warning_counts_what_would_be_stopped() {
        assert_eq!(warning(0, 0, 0), None);
        assert_eq!(warning(3, 0, 0), None);
        assert_eq!(
            warning(0, 1, 0).as_deref(),
            Some("One terminal is still running and will be stopped.")
        );
        assert_eq!(
            warning(1, 2, 0).as_deref(),
            Some("One agent is still working. 2 terminals are still running and will be stopped.")
        );
        assert_eq!(
            warning(2, 3, 0).as_deref(),
            Some("2 agents are still working. 3 terminals are still running and will be stopped.")
        );
        assert_eq!(
            warning(0, 0, 1).as_deref(),
            Some("One queued message will be lost.")
        );
        assert_eq!(
            warning(0, 1, 2).as_deref(),
            Some(
                "One terminal is still running and will be stopped. 2 queued messages will be lost."
            )
        );
    }
}
