use ade_core::ProjectId;
use ade_git::{GitError, Log};
use ade_project::Ground;
use gpui_kit::{AppContext as _, AsyncApp, WeakEntity};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use super::chronicle::{Chronicle, Page};
use crate::fault::{Doing, about_git, about_ground};
use crate::tokens::waits;

enum Told {
    First(Arc<Log>),
    Whole(Result<Arc<Log>, GitError>),
    Moved,
}

pub(super) fn doing(root: &Path) -> Doing {
    Doing {
        root: root.to_owned(),
        session: None,
        action: None,
    }
}

fn is_without_git(error: &GitError) -> bool {
    matches!(error, GitError::NotARepository(_))
}

pub(super) fn trouble(project: ProjectId, error: &GitError, root: &Path) -> Page {
    if is_without_git(error) {
        return Page::NoGit;
    }
    tracing::warn!(kind = %error.in_short(), root = %root.display(), "the history could not be read");
    Page::Failed(Box::new(match error {
        GitError::NoFolder(_) => about_ground(&Ground::Gone, project, root),
        _ => about_git(error, &doing(root)),
    }))
}

pub(super) async fn listen(
    this: WeakEntity<Chronicle>,
    project: ProjectId,
    root: PathBuf,
    cx: &mut AsyncApp,
) {
    let (tell, mut told) = unbounded_channel();
    read_whole(&root, &tell, cx);
    while let Some(news) = told.recv().await {
        let mut is_whole = false;
        let read = match news {
            Told::First(log) => Ok(log),
            Told::Whole(read) => {
                is_whole = read.is_ok();
                read
            }
            Told::Moved => {
                while matches!(told.try_recv(), Ok(Told::Moved)) {}
                let Ok(before) = this.read_with(cx, |this, _| this.log_of(project)) else {
                    return;
                };
                let Some(before) = before else {
                    continue;
                };
                let folder = root.clone();
                let read = cx.background_spawn(async move { ade_git::log_after(&folder, &before) });
                match read.await {
                    Ok(None) => continue,
                    Ok(Some(log)) => Ok(Arc::new(log)),
                    Err(error) => Err(error),
                }
            }
        };
        let failed = read.as_ref().err().map(is_without_git);
        let written = this.update(cx, |this, cx| match read {
            Ok(log) => this.read(project, log, cx),
            Err(error) => this.write(project, trouble(project, &error, &root), cx),
        });
        if written.is_err() {
            return;
        }
        if is_whole {
            keep_watch(&this, project, &root, &tell, cx).await;
        }
        if let Some(without_git) = failed {
            if without_git {
                wait_for_git(&root, cx).await;
            } else if !wait_to_be_looked_at(&this, project, cx).await {
                return;
            }
            read_whole(&root, &tell, cx);
        }
    }
}

fn read_whole(root: &Path, tell: &UnboundedSender<Told>, cx: &AsyncApp) {
    let (root, tell) = (root.to_owned(), tell.clone());
    cx.background_spawn(async move {
        let first = tell.clone();
        let read = ade_git::read_log(&root, move |part| {
            let _ = first.send(Told::First(part));
        });
        let _ = tell.send(Told::Whole(read));
    })
    .detach();
}

async fn keep_watch(
    this: &WeakEntity<Chronicle>,
    project: ProjectId,
    root: &Path,
    tell: &UnboundedSender<Told>,
    cx: &mut AsyncApp,
) {
    let (folder, moved) = (root.to_owned(), tell.clone());
    let watch = cx.background_spawn(async move {
        ade_git::watch_history(&folder, move || {
            let _ = moved.send(Told::Moved);
        })
    });
    match watch.await {
        Ok(watch) => {
            this.update(cx, |this, _| this.keep(project, watch)).ok();
            let _ = tell.send(Told::Moved);
        }
        Err(error) => {
            tracing::warn!(kind = %error.in_short(), root = %root.display(), "the history is not watched");
        }
    }
}

async fn wait_to_be_looked_at(
    this: &WeakEntity<Chronicle>,
    project: ProjectId,
    cx: &AsyncApp,
) -> bool {
    loop {
        cx.background_executor().timer(waits::SERVER_AGAIN).await;
        match this.read_with(cx, |this, _| this.is_looked_at(project)) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(_) => return false,
        }
    }
}

async fn wait_for_git(root: &Path, cx: &AsyncApp) {
    let (tell, mut born) = unbounded_channel();
    let folder = root.to_owned();
    let watch = cx.background_spawn(async move {
        ade_git::watch_for_git(&folder, move || {
            let _ = tell.send(());
        })
    });
    let watch = watch.await.ok();
    loop {
        let folder = root.to_owned();
        let found = cx.background_spawn(async move { ade_git::is_repository(&folder) });
        if found.await {
            return;
        }
        if watch.is_none() || born.recv().await.is_none() {
            cx.background_executor().timer(waits::SERVER_AGAIN).await;
        }
    }
}
