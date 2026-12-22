use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::Duration;

use ade_core::AgentStatus;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, Entity, Global, Task, Window};

use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::storage::Stored;

const TITLE: &str = "Quit Usta?";
const QUIT: &str = "Quit Usta";
const LONGEST_SAVE: Duration = Duration::from_secs(3);
const TRY_AGAIN: Duration = Duration::from_millis(100);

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

struct Saving(Arc<Stored>);

impl Global for Saving {}

pub fn save_first(stored: Arc<Stored>, cx: &mut App) {
    cx.set_global(Saving(stored));
}

pub fn saved(stored: Arc<Stored>, cx: &App) -> Task<bool> {
    let executor = cx.background_executor().clone();
    let limit = executor.timer(LONGEST_SAVE);
    cx.background_spawn(async move {
        let written = async {
            while !stored.recorder.flush().await {
                executor.timer(TRY_AGAIN).await;
            }
        };
        tokio::select! {
            biased;
            () = written => true,
            () = limit => false,
        }
    })
}

fn leave(cx: &mut App) -> bool {
    let Some(stored) = cx.try_global::<Saving>().map(|it| Arc::clone(&it.0)) else {
        cx.quit();
        return true;
    };
    let saved = saved(stored, cx);
    cx.spawn(async move |cx| {
        if !saved.await {
            tracing::error!("Usta quits before everything was stored");
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
    false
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
        return leave(cx);
    };
    if is_asking(window, cx) {
        return false;
    }
    let asking = Rc::new(());
    cx.set_global(Asked(Rc::downgrade(&asking)));
    let question = Question {
        title: TITLE.into(),
        note: note.into(),
        answer: QUIT,
        weight: Weight::Destructive,
    };
    ask(question, window, cx, move |_, cx| {
        let _open = &asking;
        leave(cx);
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
