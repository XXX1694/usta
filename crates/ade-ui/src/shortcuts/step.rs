use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, Window, actions};

use super::command::command;
use super::{Command, ShowChanges, on};
use crate::cockpit::{Cockpit, GitAction, GitView, PanelTab};
use crate::shell::Shell;
use crate::{publish, session_menu};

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
    fn command(self) -> Command {
        match self {
            Self::Commit => command(
                say::commands::commit,
                IconName::GitCommitHorizontal,
                say::commands::commit_also,
                || Box::new(Commit),
            ),
            Self::Push => command(
                say::commands::push,
                IconName::ArrowUpToLine,
                say::commands::push_also,
                || Box::new(Push),
            ),
            Self::OpenPr => command(
                say::commands::open_pr,
                IconName::GitPullRequestArrow,
                say::commands::open_pr_also,
                || Box::new(OpenPr),
            ),
            Self::Merge => command(
                say::commands::merge,
                IconName::GitMerge,
                say::commands::merge_also,
                || Box::new(Merge),
            ),
            Self::End => command(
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

pub fn steps(cockpit: &Cockpit, cx: &App) -> Vec<Command> {
    let steps = possible(cockpit, cx).into_iter();
    steps.map(Step::command).collect()
}

fn shown_if(step: Step, cockpit: &Entity<Cockpit>, cx: &App) -> Option<SessionId> {
    let view = cockpit.read(cx);
    let shown = view.shown_session()?;
    possible(view, cx).contains(&step).then_some(shown)
}

fn publishes(step: Step, shell: &Entity<Shell>, window: &mut Window, cx: &mut App) {
    let cockpit = shell.read(cx).cockpit().clone();
    let Some(id) = shown_if(step, &cockpit, cx) else {
        return;
    };
    let view = cockpit.read(cx);
    let session = view.state().session(id);
    let Some(branch) = session.and_then(|session| Some(view.git_of(session)?.branch_label()))
    else {
        return;
    };
    let action = match step {
        Step::OpenPr => GitAction::OpenPr,
        _ => GitAction::Push,
    };
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    publish::confirm(&branch, action, window, cx, move |action, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.git_act(id, action, cx));
    });
}

fn merges(shell: &Entity<Shell>, window: &mut Window, cx: &mut App) {
    let cockpit = shell.read(cx).cockpit().clone();
    let Some(id) = shown_if(Step::Merge, &cockpit, cx) else {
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
    on::<Commit>(shell, handle, cx, |_, window, cx| {
        window.dispatch_action(Box::new(ShowChanges), cx);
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
        if let Some(id) = shown_if(Step::End, &cockpit, cx) {
            session_menu::end(&cockpit, id, window, cx);
        }
    });
}
