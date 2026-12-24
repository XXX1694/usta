use ade_core::SessionId;
use ade_git::{CommitId, GitError};
use gpui_kit::component::input::InputState;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{App, ClipboardItem, Context, Entity, Window};

use super::chronicle::Chronicle;
use crate::demo;
use crate::dialogs::{Naming, ask_for_name};
use crate::new_session;
use crate::toasts::{self, Toast};

pub(super) const COPY: &str = "Copy hash";
pub(super) const ON_GITHUB: &str = "Open on GitHub";
pub(super) const BRANCH: &str = "New branch here…";
pub(super) const SESSION: &str = "New session from here…";
pub(super) const MAKER: &str = "Go to its session";
const NAME_IT: &str = "New branch";
const CREATE: &str = "Create branch";
const COPIED: &str = "Hash copied";
const TAKEN: &str = "There is already a branch with this name";
const NOT_A_NAME: &str = "Git does not take this name";
const CREATED: &str = "created";
const NOT_MADE: &str = "The branch was not created";
const NOTE: &str = "commit-act";

pub(super) fn menu(
    chronicle: &Entity<Chronicle>,
    id: CommitId,
    maker: Option<SessionId>,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    let chronicle = chronicle.clone();
    move |menu, _, cx| {
        let entry =
            |label: &'static str, run: fn(&Entity<Chronicle>, CommitId, &mut Window, &mut App)| {
                let chronicle = chronicle.clone();
                PopupMenuItem::new(label)
                    .on_click(move |_, window, cx| run(&chronicle, id, window, cx))
            };
        let menu = menu.item(entry(COPY, copy_hash));
        let menu = if is_on_the_server(&chronicle, id, cx) {
            menu.item(entry(ON_GITHUB, open_page))
        } else {
            menu
        };
        let menu = menu
            .separator()
            .item(entry(BRANCH, name_a_branch))
            .item(entry(SESSION, begin_a_session));
        if maker.is_some() {
            menu.separator().item(entry(MAKER, go_to_maker))
        } else {
            menu
        }
    }
}

pub(super) fn is_on_the_server(chronicle: &Entity<Chronicle>, id: CommitId, cx: &App) -> bool {
    let chronicle = chronicle.read(cx);
    let Some(log) = chronicle.log().filter(|_| chronicle.is_on_github()) else {
        return false;
    };
    log.is_on_origin(id)
}

fn say(text: &'static str, failed: bool, window: &mut Window, cx: &mut App) {
    let toast = if failed {
        Toast::error(text)
    } else {
        Toast::info(text)
    };
    toasts::push(toast.key(NOTE), window, cx);
}

pub(super) fn copy_hash(_: &Entity<Chronicle>, id: CommitId, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(id.to_string()));
    say(COPIED, false, window, cx);
}

pub(super) fn open_page(chronicle: &Entity<Chronicle>, id: CommitId, _: &mut Window, cx: &mut App) {
    let Some(root) = chronicle.read(cx).root(cx) else {
        return;
    };
    let page = cx.background_spawn(async move { ade_git::commit_page(&root, id) });
    cx.spawn(async move |cx| {
        if let Some(page) = page.await {
            cx.update(|cx| cx.open_url(&page));
        }
    })
    .detach();
}

pub(super) fn name_a_branch(
    chronicle: &Entity<Chronicle>,
    id: CommitId,
    window: &mut Window,
    cx: &mut App,
) {
    if demo::refuses(window, cx) {
        return;
    }
    let field = cx.new(|cx| InputState::new(window, cx).placeholder("fix/login-button"));
    let naming = Naming {
        title: NAME_IT,
        field,
        answer: CREATE,
    };
    let chronicle = chronicle.clone();
    ask_for_name(naming, window, cx, move |name, window, cx| {
        create_branch(&chronicle, id, name, window, cx);
    });
}

fn create_branch(
    chronicle: &Entity<Chronicle>,
    id: CommitId,
    name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let known = chronicle.read(cx);
    let Some((project, root)) = known.project().zip(known.root(cx)) else {
        return;
    };
    let name = name.trim().to_owned();
    if name.is_empty() {
        return;
    }
    let chronicle = chronicle.clone();
    let wanted = name.clone();
    let made = cx.background_spawn(async move { ade_git::create_branch(&root, &wanted, id) });
    window
        .spawn(cx, async move |cx| {
            let Err(error) = made.await else {
                cx.update(|window, cx| {
                    let said = Toast::info(format!("{name} {CREATED}")).key(NOTE);
                    toasts::push(said, window, cx);
                    chronicle.update(cx, |chronicle, cx| {
                        chronicle.branch_was_made(project, name, cx);
                    });
                })
                .ok();
                return;
            };
            let said = match &error {
                GitError::BranchExists(_) => TAKEN,
                GitError::InvalidName(_) => NOT_A_NAME,
                _ => NOT_MADE,
            };
            tracing::warn!(kind = %error.in_short(), "a branch was not created");
            cx.update(|window, cx| say(said, true, window, cx)).ok();
        })
        .detach();
}

pub(super) fn begin_a_session(
    chronicle: &Entity<Chronicle>,
    id: CommitId,
    window: &mut Window,
    cx: &mut App,
) {
    let (cockpit, project) = {
        let chronicle = chronicle.read(cx);
        (chronicle.cockpit().clone(), chronicle.project())
    };
    if let Some(project) = project {
        new_session::open_from(&cockpit, project, id, window, cx);
    }
}

pub(super) fn go_to_maker(
    chronicle: &Entity<Chronicle>,
    id: CommitId,
    _: &mut Window,
    cx: &mut App,
) {
    let (cockpit, maker) = {
        let chronicle = chronicle.read(cx);
        (chronicle.cockpit().clone(), chronicle.maker_of(id))
    };
    if let Some(maker) = maker {
        cockpit.update(cx, |cockpit, cx| cockpit.reach_session(maker, cx));
    }
}
