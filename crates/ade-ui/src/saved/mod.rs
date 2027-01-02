mod form;
mod rows;

pub(crate) use form::choose;
pub(crate) use rows::offered;

use std::path::PathBuf;

use ade_core::{NotSaved, ProjectId, SavedPrompt, SavedPromptId, SavedPrompts};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Global, Hsla, Task, Window};

use crate::cockpit::{CenterView, Cockpit};
use crate::new_session;
use crate::outbox::Outbox;
use crate::toasts::{self, Toast};
use crate::tokens::waits;
use crate::widgets::row_icon;

const KEY: &str = "saved-prompt";

#[derive(Default)]
struct Shelf {
    all: SavedPrompts,
    file: Option<PathBuf>,
    outbox: Outbox<SavedPrompts>,
    saving: Option<Task<()>>,
}

impl Global for Shelf {}

pub fn install(file: Option<PathBuf>, cx: &mut App) {
    let all = file.as_deref().map(SavedPrompts::load);
    cx.set_global(Shelf {
        all: all.unwrap_or_default(),
        file,
        ..Shelf::default()
    });
    cx.on_app_quit(|cx| {
        let outbox = cx.default_global::<Shelf>().outbox.clone();
        cx.background_spawn(async move {
            if let Some(Err(error)) = outbox.write() {
                tracing::warn!(%error, "saved requests were not written at quit");
            }
        })
    })
    .detach();
}

pub fn all(cx: &App) -> SavedPrompts {
    let shelf = cx.try_global::<Shelf>();
    shelf.map(|shelf| shelf.all.clone()).unwrap_or_default()
}

pub(crate) fn for_a(project: Option<ProjectId>, cx: &App) -> Vec<SavedPrompt> {
    let shelf = cx.try_global::<Shelf>();
    let offered = shelf
        .into_iter()
        .flat_map(|shelf| shelf.all.offered(project));
    offered.cloned().collect()
}

fn writes(cx: &mut App) {
    cx.refresh_windows();
    let shelf = cx.default_global::<Shelf>();
    let Some(file) = shelf.file.clone() else {
        return;
    };
    let outbox = shelf.outbox.clone();
    outbox.put(file, shelf.all.clone());
    let saving = cx.background_spawn(async move {
        if let Some(Err(error)) = outbox.write() {
            tracing::warn!(%error, "saved requests were not written");
        }
    });
    cx.default_global::<Shelf>().saving = Some(saving);
}

fn refusal(why: NotSaved) -> &'static str {
    match why {
        NotSaved::Empty => say::saved::nothing_to_save(),
        NotSaved::HoldsAKey => say::saved::holds_a_key(),
        NotSaved::TooLong => say::saved::too_long(),
        NotSaved::TooMany => say::saved::too_many(),
    }
}

pub fn keep(
    text: &str,
    project: Option<ProjectId>,
    window: &mut Window,
    cx: &mut App,
) -> Option<SavedPromptId> {
    let kept = cx.default_global::<Shelf>().all.keep(text, project);
    let toast = match kept {
        Ok(_) => {
            writes(cx);
            Toast::info(say::saved::is_saved())
        }
        Err(why) => Toast::warning(refusal(why)).stays(waits::TOAST_PASSES),
    };
    toasts::push(toast.key(KEY), window, cx);
    kept.ok()
}

pub fn forget(id: SavedPromptId, window: &mut Window, cx: &mut App) {
    let Some((at, prompt)) = cx.default_global::<Shelf>().all.forget(id) else {
        return;
    };
    writes(cx);
    let toast = Toast::info(say::saved::is_removed())
        .key(KEY)
        .stays(waits::TASK_MAY_COME_BACK)
        .on_click(move |_, cx| {
            let shelf = cx.default_global::<Shelf>();
            shelf.all.put_back(at, prompt.clone());
            writes(cx);
        });
    toasts::push(toast, window, cx);
}

pub(crate) fn project_of(cockpit: &Cockpit) -> Option<ProjectId> {
    match cockpit.view() {
        CenterView::Project(project) => Some(project),
        _ => cockpit.selected_session()?.project_id,
    }
}

pub(crate) fn puts_in(
    cockpit: &Entity<Cockpit>,
    prompt: &SavedPrompt,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cockpit.read(cx);
    let shown = view.shown_session().and_then(|_| view.selected_session());
    let talks = shown.filter(|session| session.talks_in_the_chat());
    if let Some(id) = talks.map(|session| session.id) {
        let text = prompt.text.clone();
        return cockpit.update(cx, |cockpit, cx| cockpit.offer_draft(id, text, cx));
    }
    let project = prompt.project.or_else(|| project_of(view));
    new_session::open_with_a_task(cockpit, project, &prompt.text, window, cx);
}

pub(crate) fn menu_of(
    menu: PopupMenu,
    text: String,
    sign: Option<Hsla>,
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    if text.trim().is_empty() {
        return menu;
    }
    let view = cockpit.read(cx);
    let project = view.selected_session().and_then(|of| of.project_id);
    let project = project.and_then(|id| Some((id, view.state().project(id)?.name.clone())));
    let sign = sign.map(|ink| row_icon(IconName::Bookmark).text_color(ink));
    menu.submenu_with_icon(
        sign,
        say::saved::save_it(),
        window,
        cx,
        move |menu, _, _| {
            let everywhere = text.clone();
            let item = PopupMenuItem::new(say::saved::for_every_project());
            let menu = menu.item(item.on_click(move |_, window, cx| {
                keep(&everywhere, None, window, cx);
            }));
            let Some((id, name)) = project.clone() else {
                return menu;
            };
            let here = text.clone();
            let item = PopupMenuItem::new(say::saved::only_for(&name));
            menu.item(item.on_click(move |_, window, cx| {
                keep(&here, Some(id), window, cx);
            }))
        },
    )
}
