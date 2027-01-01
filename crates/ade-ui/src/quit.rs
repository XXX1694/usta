mod apart;
mod half_done;
mod holding;
#[cfg(target_os = "macos")]
mod native;
mod system;
mod typed;
mod words;

use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, BackgroundExecutor, Entity, Global, Task, Window};
use tokio::sync::oneshot;

use crate::cockpit::{Cockpit, GitWork};
use crate::dialogs::{Question, Weight, ask, ask_out_of_the_blue};
use crate::editor::page::leaving;
use crate::release;
use crate::storage::{self, Stored};
use holding::Counted;

pub use apart::{Staying, agents_live_at, plays_a_host};
pub use holding::Holding;
pub use system::{PATIENCE, heed, may_go};
pub use words::{Parting, Work, warning};

pub(crate) const LAST_WORDS: Duration = Duration::from_secs(1);
const LONGEST_SAVE: Duration = Duration::from_secs(3);
const LONGEST_PUT_BACK: Duration = Duration::from_secs(16);
const LEAVING: &str = "usta-leaving";
const TRY_AGAIN: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Asked,
    LogOut,
    Restart,
    ShutDown,
}

pub fn stand_at_the_door() {
    #[cfg(target_os = "macos")]
    match native::stands_at_the_door() {
        true => native::opens(),
        false => tracing::error!("macOS can end Usta without a question"),
    }
}

pub fn parting_of(cockpit: &Entity<Cockpit>, why: Why, cx: &App) -> Option<Parting> {
    let git = match why {
        Why::Asked => Vec::new(),
        Why::LogOut | Why::Restart | Why::ShutDown => cockpit.read(cx).git_at_work(),
    };
    parting_beside(cockpit, why, &git, &leaving::would_be_lost(cx), cx)
}

fn only_git_is_at_work(cockpit: &Entity<Cockpit>, why: Why, cx: &App) -> bool {
    let is_git = why != Why::Asked && !cockpit.read(cx).git_at_work().is_empty();
    is_git && parting_beside(cockpit, why, &[], &leaving::would_be_lost(cx), cx).is_none()
}

fn only_files_are_at_stake(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Vec<String>> {
    let files = Some(leaving::would_be_lost(cx)).filter(|files| !files.is_empty())?;
    let is_alone = parting_beside(cockpit, Why::Asked, &[], &[], cx).is_none();
    is_alone.then_some(files)
}

fn parting_beside(
    cockpit: &Entity<Cockpit>,
    why: Why,
    git: &[GitWork],
    files: &[String],
    cx: &App,
) -> Option<Parting> {
    let view = cockpit.read(cx);
    let counted = Counted::of(cockpit, why, cx);
    let going = view.desk().read(cx).scenarios_going();
    let is_kept = view.store().is_some();
    let work = Work {
        working: counted.working,
        left_running: counted.left_running,
        running: counted.running,
        queued: if is_kept { 0 } else { view.queued_messages() },
        unsaved: unsaved(cx),
        is_kept,
        runs: &going,
        git,
        files,
    };
    words::parting(why, &work)
}

fn unsaved(cx: &App) -> usize {
    let saving = cx.try_global::<Saving>();
    saving.map_or(0, |saving| saving.0.recorder.unsaved())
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

struct Hearing(Arc<dyn Fn() + Send + Sync>);

impl Global for Hearing {}

pub fn hear_out_first(hears_out: impl Fn() + Send + Sync + 'static, cx: &mut App) {
    cx.set_global(Hearing(Arc::new(hears_out)));
}

fn runs_ended(end: EndRuns, longest: Duration, cx: &App) -> Task<bool> {
    let limit = cx.background_executor().timer(longest);
    let ended = cx.background_spawn(async move { end() });
    cx.background_spawn(async move {
        tokio::select! {
            biased;
            ended = ended => ended,
            () = limit => false,
        }
    })
}

pub fn ready_to_leave(cx: &mut App) -> Option<Task<bool>> {
    ready_within(LONGEST_PUT_BACK, cx)
}

fn ready_within(longest: Duration, cx: &mut App) -> Option<Task<bool>> {
    let texts = leaving::keeps_everything(cx);
    let others = others_ready_within(longest, cx);
    let Some(texts) = texts else {
        return others;
    };
    let limit = cx.background_executor().timer(longest.min(LONGEST_SAVE));
    Some(cx.background_spawn(async move {
        let are_kept = tokio::select! {
            biased;
            () = texts => true,
            () = limit => false,
        };
        if !are_kept {
            tracing::error!("Usta quits before every open text was kept");
        }
        let are_ready = match others {
            Some(others) => others.await,
            None => true,
        };
        are_kept && are_ready
    }))
}

fn others_ready_within(longest: Duration, cx: &App) -> Option<Task<bool>> {
    let saving = cx.try_global::<Saving>().map(|it| Arc::clone(&it.0));
    let playing = cx.try_global::<Playing>().map(|it| Arc::clone(&it.0));
    let stops = apart::stops(cx);
    if saving.is_none() && playing.is_none() && stops.is_none() {
        return None;
    }
    let ended = playing.map(|end| runs_ended(end, longest.min(LONGEST_PUT_BACK), cx));
    let saved = saving.map(|stored| {
        let hears = cx.try_global::<Hearing>().map(|it| Arc::clone(&it.0));
        let executor = cx.background_executor().clone();
        cx.background_spawn(async move {
            stored.store.tidies_no_more();
            if let Some(hears_out) = hears {
                hears_out();
            }
            written(stored, executor).await
        })
    });
    Some(cx.background_spawn(async move {
        let mut is_whole = true;
        if let Some(ended) = ended
            && !ended.await
        {
            is_whole = false;
            tracing::error!("Usta quits before a run gave its devices back");
        }
        if let Some(saved) = saved
            && !saved.await
        {
            is_whole = false;
            tracing::error!("Usta quits before everything was stored");
        }
        if let Some(stops) = stops
            && !stops.await
        {
            is_whole = false;
            tracing::error!("Usta quits before every agent was stopped");
        }
        is_whole
    }))
}

async fn written(stored: Arc<Stored>, executor: BackgroundExecutor) -> bool {
    let limit = executor.timer(LONGEST_SAVE);
    let written = async {
        while !storage::put_away(Arc::clone(&stored)).await {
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

pub(crate) fn leave(cx: &mut App) -> bool {
    let Some(ready) = ready_to_leave(cx) else {
        makes_room_for_the_new_one(true, cx);
        cx.quit();
        return true;
    };
    cx.spawn(async move |cx| {
        let is_whole = ready.await;
        cx.update(|cx| {
            makes_room_for_the_new_one(is_whole, cx);
            cx.quit();
        });
    })
    .detach();
    false
}

fn makes_room_for_the_new_one(is_whole: bool, cx: &mut App) {
    if is_whole && apart::nobody_stays(cx) {
        release::goes_in_at_the_end(cx);
    }
}

pub(crate) fn leave_for_the_new_one(cx: &mut App) {
    apart::stops_all_at_the_end(false, cx);
    leave(cx);
}

#[derive(Default)]
struct Asked(Weak<()>);

impl Global for Asked {}

fn is_asking(window: &mut Window, cx: &mut App) -> bool {
    let asked = cx.default_global::<Asked>().0.strong_count() > 0;
    asked && window.has_active_dialog(cx)
}

fn note_the_question(cx: &mut App) -> Rc<()> {
    let asking = Rc::new(());
    cx.set_global(Asked(Rc::downgrade(&asking)));
    asking
}

pub fn request(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> bool {
    asks_in_sight(cockpit, unfolds, window, cx)
}

pub(crate) fn unfolds(window: &Window) {
    #[cfg(target_os = "macos")]
    native::unfolds(window);
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

fn asks_in_sight(
    cockpit: &Entity<Cockpit>,
    unfolds: fn(&Window),
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let leaves = requested(cockpit, false, window, cx);
    if !leaves && window.has_active_dialog(cx) {
        unfolds(window);
    }
    leaves
}

fn requested(
    cockpit: &Entity<Cockpit>,
    is_out_of_the_blue: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if let Some(leaves) = apart::asked(cockpit, is_out_of_the_blue, window, cx) {
        return leaves;
    }
    let Some(parting) = parting_of(cockpit, Why::Asked, cx) else {
        return leave(cx);
    };
    if is_asking(window, cx) {
        return false;
    }
    let asking = note_the_question(cx);
    if let Some(files) = only_files_are_at_stake(cockpit, cx) {
        let leaves = |_: &mut Window, cx: &mut App| {
            leave(cx);
        };
        typed::asks_to_save(&files, asking, is_out_of_the_blue, leaves, window, cx);
        return false;
    }
    let question = Question {
        title: parting.title.into(),
        note: parting.note.into(),
        answer: parting.answer,
        weight: Weight::Destructive,
    };
    let answered = move |_: &mut Window, cx: &mut App| {
        let _open = &asking;
        leave(cx);
    };
    match is_out_of_the_blue {
        true => ask_out_of_the_blue(question, window, cx, answered),
        false => ask(question, window, cx, answered),
    }
    false
}
