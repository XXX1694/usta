use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ade_core::AgentStatus;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, BackgroundExecutor, Entity, Global, Task, Window};
use tokio::sync::oneshot;

use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask};
use crate::storage::Stored;

const TITLE: &str = "Quit Usta?";
const QUIT: &str = "Quit Usta";
const LONGEST_SAVE: Duration = Duration::from_secs(3);
const LONGEST_PUT_BACK: Duration = Duration::from_secs(16);
const LEAVING: &str = "usta-leaving";
const TRY_AGAIN: Duration = Duration::from_millis(100);

fn played(runs: &[&str]) -> Option<String> {
    let (what, them) = match runs {
        [] => return None,
        [only] => (format!("The scenario \u{201c}{only}\u{201d} is"), "it"),
        many => (format!("{} scenarios are", many.len()), "them"),
    };
    Some(format!(
        "{what} still running. Usta stops {them} and gives the devices their settings back first."
    ))
}

pub fn warning(working: usize, running: usize, queued: usize, runs: &[&str]) -> Option<String> {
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
    let said: Vec<String> = [stopped, played(runs), lost]
        .into_iter()
        .flatten()
        .collect();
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
    let going = view.desk().read(cx).scenarios_going();
    warning(
        working,
        terminals.running(cx),
        view.store().map_or_else(|| view.queued_messages(), |_| 0),
        &going,
    )
}

struct Saving(Arc<Stored>);

impl Global for Saving {}

pub fn save_first(stored: Arc<Stored>, cx: &mut App) {
    cx.set_global(Saving(stored));
}

pub fn at_once(work: impl FnOnce() + Send + 'static) -> impl Future<Output = ()> + 'static {
    let (done, over) = oneshot::channel();
    let started = thread::Builder::new()
        .name(LEAVING.to_owned())
        .spawn(move || {
            work();
            let _ = done.send(());
        });
    if let Err(error) = started {
        tracing::error!(%error, "the devices were not given back");
    }
    async move {
        let _ = over.await;
    }
}

type EndRuns = Arc<dyn Fn() -> bool + Send + Sync>;

struct Playing(EndRuns);

impl Global for Playing {}

pub fn end_runs_first(end: impl Fn() -> bool + Send + Sync + 'static, cx: &mut App) {
    cx.set_global(Playing(Arc::new(end)));
}

fn runs_ended(end: EndRuns, cx: &App) -> Task<bool> {
    let limit = cx.background_executor().timer(LONGEST_PUT_BACK);
    let ended = cx.background_spawn(async move { end() });
    cx.background_spawn(async move {
        tokio::select! {
            biased;
            ended = ended => ended,
            () = limit => false,
        }
    })
}

pub fn ready_to_leave(cx: &App) -> Option<Task<()>> {
    let saving = cx.try_global::<Saving>().map(|it| Arc::clone(&it.0));
    let playing = cx.try_global::<Playing>().map(|it| Arc::clone(&it.0));
    if saving.is_none() && playing.is_none() {
        return None;
    }
    let ended = playing.map(|end| runs_ended(end, cx));
    let executor = cx.background_executor().clone();
    Some(cx.background_spawn(async move {
        if let Some(ended) = ended
            && !ended.await
        {
            tracing::error!("Usta quits before a run gave its devices back");
        }
        if let Some(stored) = saving
            && !written(stored, executor).await
        {
            tracing::error!("Usta quits before everything was stored");
        }
    }))
}

async fn written(stored: Arc<Stored>, executor: BackgroundExecutor) -> bool {
    let limit = executor.timer(LONGEST_SAVE);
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
}

pub fn saved(stored: Arc<Stored>, cx: &App) -> Task<bool> {
    cx.background_spawn(written(stored, cx.background_executor().clone()))
}

fn leave(cx: &mut App) -> bool {
    let Some(ready) = ready_to_leave(cx) else {
        cx.quit();
        return true;
    };
    cx.spawn(async move |cx| {
        ready.await;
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
        assert_eq!(warning(0, 0, 0, &[]), None);
        assert_eq!(warning(3, 0, 0, &[]), None);
        assert_eq!(
            warning(0, 1, 0, &[]).as_deref(),
            Some("One terminal is still running and will be stopped.")
        );
        assert_eq!(
            warning(1, 2, 0, &[]).as_deref(),
            Some("One agent is still working. 2 terminals are still running and will be stopped.")
        );
        assert_eq!(
            warning(2, 3, 0, &[]).as_deref(),
            Some("2 agents are still working. 3 terminals are still running and will be stopped.")
        );
        assert_eq!(
            warning(0, 0, 1, &[]).as_deref(),
            Some("One queued message will be lost.")
        );
        assert_eq!(
            warning(0, 1, 2, &[]).as_deref(),
            Some(
                "One terminal is still running and will be stopped. 2 queued messages will be lost."
            )
        );
    }

    #[test]
    fn the_warning_names_the_scenario_that_plays() {
        assert_eq!(
            warning(0, 0, 0, &["Sign in"]).as_deref(),
            Some(
                "The scenario \u{201c}Sign in\u{201d} is still running. Usta stops it and gives \
                 the devices their settings back first."
            )
        );
        let both = warning(0, 1, 0, &["Sign in", "Pay"]).unwrap_or_default();
        assert!(both.starts_with("One terminal"), "{both}");
        assert!(
            both.contains("2 scenarios are still running. Usta stops them"),
            "{both}"
        );
    }
}
