use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::{App, AppContext as _, Context, Entity, Global, Task, WeakEntity, Window};
use tokio::sync::oneshot;

use super::CodePage;
use crate::editor::desk::How;
use crate::editor::document::Document;

const SERVERS_END_WITHIN: Duration = Duration::from_secs(1);

struct Standing(WeakEntity<CodePage>);

impl Global for Standing {}

pub(super) fn stands(cx: &mut Context<CodePage>) {
    let page = cx.weak_entity();
    cx.set_global(Standing(page));
}

pub(crate) fn page(cx: &App) -> Option<Entity<CodePage>> {
    cx.try_global::<Standing>()?.0.upgrade()
}

pub(crate) fn would_be_lost(cx: &App) -> Vec<String> {
    let paths = page(cx).map(|page| page.read(cx).would_be_lost(cx));
    let name = |path: PathBuf| {
        let name = path.file_name().unwrap_or(path.as_os_str());
        name.to_string_lossy().into_owned()
    };
    paths.into_iter().flatten().map(name).collect()
}

pub(crate) fn has_unsaved_under(path: &Path, cx: &App) -> bool {
    page(cx).is_some_and(|page| page.read(cx).has_unsaved_under(path, cx))
}

pub(crate) fn gives_the_keyboard(window: &mut Window, cx: &mut App) {
    if let Some(page) = page(cx) {
        page.update(cx, |page, cx| page.takes_the_keyboard(window, cx));
    }
}

pub(crate) fn keeps_everything(cx: &mut App) -> Option<Task<()>> {
    let page = page(cx)?;
    let servers_end = servers_leave(Path::new("/"), cx);
    let settled = page.update(cx, |page, cx| page.settles(cx));
    if settled.is_empty() && servers_end.is_none() {
        return None;
    }
    Some(cx.background_spawn(async move {
        for settled in settled {
            if !settled.await {
                tracing::warn!("Usta quits with a text that was neither saved nor kept");
            }
        }
        if let Some(servers_end) = servers_end {
            servers_end.await.ok();
        }
    }))
}

pub(crate) fn servers_leave(root: &Path, cx: &App) -> Option<oneshot::Receiver<()>> {
    let page = page(cx)?.read(cx);
    Some(page.tongues().servers()?.leaves(root, SERVERS_END_WITHIN))
}

pub(crate) fn servers_leave_what_is_gone(cx: &App) {
    let page = page(cx);
    let servers = page.and_then(|page| page.read(cx).tongues().servers().cloned());
    if let Some(servers) = servers {
        servers.leaves_what_is_gone();
    }
}

pub(crate) fn saves_everything(window: &mut Window, cx: &mut App) -> Task<bool> {
    match page(cx) {
        Some(page) => page.update(cx, |page, cx| page.saves_what_would_be_lost(window, cx)),
        None => Task::ready(true),
    }
}

impl CodePage {
    fn would_be_lost(&self, cx: &App) -> Vec<PathBuf> {
        let is_at_stake = |path: &Path| {
            let document = self.document(path);
            document.is_some_and(|document| document.read(cx).would_be_lost())
        };
        let paths = self.desk.tabs().iter().map(|tab| tab.path.clone());
        paths.filter(|path| is_at_stake(path)).collect()
    }

    fn has_unsaved_under(&self, path: &Path, cx: &App) -> bool {
        let mut inside = self
            .opened
            .iter()
            .filter(|(open, _)| open.starts_with(path));
        inside.any(|(_, opened)| opened.document.read(cx).is_edited())
    }

    fn settles(&self, cx: &mut Context<Self>) -> Vec<Task<bool>> {
        let every = self.opened.values().chain(self.let_go.values());
        let unsettled: Vec<Entity<Document>> = every
            .map(|opened| opened.document.clone())
            .filter(|document| !document.read(cx).is_safe())
            .collect();
        unsettled
            .into_iter()
            .map(|document| document.update(cx, |document, cx| document.settles(cx)))
            .collect()
    }

    fn saves_what_would_be_lost(&self, window: &mut Window, cx: &mut Context<Self>) -> Task<bool> {
        let saving: Vec<(PathBuf, Task<bool>)> = self
            .would_be_lost(cx)
            .into_iter()
            .filter_map(|path| {
                let document = self.document(&path)?.clone();
                let saved = document.update(cx, |document, cx| document.saves(window, cx));
                Some((path, saved))
            })
            .collect();
        cx.spawn_in(window, async move |page, cx| {
            for (path, saved) in saving {
                if saved.await {
                    continue;
                }
                cx.update(|window, cx| {
                    page.update(cx, |page, cx| page.open(&path, How::ToStay, window, cx))
                        .ok();
                })
                .ok();
                return false;
            }
            true
        })
    }
}
