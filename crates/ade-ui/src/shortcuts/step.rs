use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, Window, actions};

use super::command::command;
use super::{Command, ShowChanges, on};
use crate::closed::{FOR_EVERYBODY, Part};
use crate::cockpit::{Cockpit, GitAction, GitView, PanelTab};
use crate::publish::{self, Sends};
use crate::session_menu;
use crate::shell::Shell;
use crate::toasts::{self, Toast};

actions!(usta, [Commit, Push, OpenPr, Merge, EndSession]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Commit,
    Push,
    OpenPr,
    Merge,
    End,
}

impl Step {
    fn command(self, is_to_github: bool) -> Command {
        match self {
            Self::Commit => command(
                FOR_EVERYBODY,
                say::commands::commit,
                IconName::GitCommitHorizontal,
                say::commands::commit_also,
                || Box::new(Commit),
            )
            .called(say::commands::commit_nick),
            Self::Push => command(
                FOR_EVERYBODY,
                match is_to_github {
                    true => say::commands::push_to_github,
                    false => say::commands::push,
                },
                IconName::ArrowUpToLine,
                say::commands::push_also,
                || Box::new(Push),
            )
            .called(say::commands::push_nick),
            Self::OpenPr => command(
                FOR_EVERYBODY,
                say::commands::open_pr,
                IconName::GitPullRequestArrow,
                say::commands::open_pr_also,
                || Box::new(OpenPr),
            ),
            Self::Merge => command(
                FOR_EVERYBODY,
                say::commands::merge,
                IconName::GitMerge,
                say::commands::merge_also,
                || Box::new(Merge),
            )
            .called(say::commands::merge_nick),
            Self::End => command(
                FOR_EVERYBODY,
                say::commands::end_session,
                IconName::CircleStop,
                say::commands::end_session_also,
                || Box::new(EndSession),
            ),
        }
    }
}

fn to_the_server(view: &GitView) -> (bool, bool) {
    let is_known = view.remote && view.snapshot.branch.is_some() && view.snapshot.head.is_some();
    if !is_known {
        return (false, false);
    }
    let is_sent = view.snapshot.upstream.is_some() && view.snapshot.ahead == 0;
    if view.base.is_none() || view.on_base() {
        return (!is_sent, false);
    }
    let has_work = view.unmerged > 0;
    (has_work && !is_sent, has_work)
}

fn possible(cockpit: &Cockpit, cx: &App) -> Vec<Step> {
    let state = cockpit.state();
    let Some(session) = cockpit.shown_session().and_then(|id| state.session(id)) else {
        return Vec::new();
    };
    let id = session.id;
    let rests = !cockpit.git_busy(id);
    let view = cockpit.git_of(session).filter(|_| rests);
    let (pushes, opens) = view.map_or((false, false), |view| to_the_server(view));
    [
        (Step::Commit, rests && cockpit.can_commit()),
        (Step::Push, pushes),
        (Step::OpenPr, opens),
        (Step::Merge, rests && cockpit.can_merge_slot(id)),
        (Step::End, cockpit.is_running(id, cx)),
    ]
    .into_iter()
    .filter_map(|(step, is_possible)| is_possible.then_some(step))
    .collect()
}

fn files_to_commit(cockpit: &Cockpit) -> Option<String> {
    let session = cockpit.state().session(cockpit.shown_session()?)?;
    let files = cockpit.git_of(session)?.files.len();
    Some(say::count::files(files))
}

pub fn steps(cockpit: &Cockpit, cx: &App) -> Vec<Command> {
    let steps = possible(cockpit, cx).into_iter();
    let shown = cockpit.shown_session();
    let shown = shown.and_then(|id| cockpit.git_of(cockpit.state().session(id)?));
    let is_to_github = shown.is_some_and(|view| view.goes_to_github());
    let told = |step: Step| {
        let mut command = step.command(is_to_github);
        command.aside = files_to_commit(cockpit).filter(|_| step == Step::Commit);
        command
    };
    steps.map(told).collect()
}

pub fn say_it_is_too_late(window: &mut Window, cx: &mut App) {
    let told = Toast::info(say::commands::not_any_more()).key("too-late");
    toasts::push(told, window, cx);
}

fn shown_if(
    step: Step,
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
) -> Option<SessionId> {
    let view = cockpit.read(cx);
    let shown = view.shown_session();
    let shown = shown.filter(|_| possible(view, cx).contains(&step));
    if shown.is_none() {
        say_it_is_too_late(window, cx);
    }
    shown
}

pub(crate) fn asks_where_it_pushes(
    cockpit: &Entity<Cockpit>,
    id: SessionId,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cockpit.read(cx);
    let git = view
        .state()
        .session(id)
        .and_then(|known| view.git_of(known));
    let may_push = git.is_some_and(|git| !view.git_busy(id) && to_the_server(git).0);
    let Some(sends) = git.filter(|_| may_push).map(|git| Sends::of(git)) else {
        return;
    };
    let cockpit = cockpit.clone();
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    publish::confirm(&sends, GitAction::Push, window, cx, move |action, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.git_act(id, action, cx));
    });
}

fn publishes(step: Step, shell: &Entity<Shell>, window: &mut Window, cx: &mut App) {
    let cockpit = shell.read(cx).cockpit().clone();
    let Some(id) = shown_if(step, &cockpit, window, cx) else {
        return;
    };
    if step != Step::OpenPr {
        return asks_where_it_pushes(&cockpit, id, window, cx);
    }
    let view = cockpit.read(cx);
    let session = view.state().session(id);
    let Some(sends) = session.and_then(|session| Some(Sends::of(view.git_of(session)?))) else {
        return;
    };
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    if Part::Links.is_open() {
        let panel = shell.read(cx).panel().clone();
        return panel.update(cx, |panel, cx| panel.draft_a_pr(id, sends, window, cx));
    }
    publish::confirm(&sends, GitAction::OpenPr, window, cx, move |action, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.git_act(id, action, cx));
    });
}

fn merges(shell: &Entity<Shell>, window: &mut Window, cx: &mut App) {
    let cockpit = shell.read(cx).cockpit().clone();
    let Some(id) = shown_if(Step::Merge, &cockpit, window, cx) else {
        return;
    };
    let view = cockpit.read(cx);
    let Some(git) = view
        .state()
        .session(id)
        .and_then(|known| view.git_of(known))
    else {
        return;
    };
    let base = git.base.as_deref().unwrap_or_default();
    let title = say::commands::merge_into(git.branch_label(), base).to_string();
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    let panel = shell.read(cx).panel().clone();
    panel.update(cx, |panel, cx| panel.confirm_merge(id, title, window, cx));
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on::<Commit>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        if shown_if(Step::Commit, &cockpit, window, cx).is_some() {
            window.dispatch_action(Box::new(ShowChanges), cx);
        }
    });
    on::<Push>(shell, handle, cx, |shell, window, cx| {
        publishes(Step::Push, shell, window, cx);
    });
    on::<OpenPr>(shell, handle, cx, |shell, window, cx| {
        publishes(Step::OpenPr, shell, window, cx);
    });
    on::<Merge>(shell, handle, cx, merges);
    on::<EndSession>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        if let Some(id) = shown_if(Step::End, &cockpit, window, cx) {
            session_menu::end_after_a_question(&cockpit, id, window, cx);
        }
    });
}
