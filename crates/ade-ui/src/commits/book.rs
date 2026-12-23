use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_core::ProjectId;
use ade_git::{GitError, Log};
use gpui_kit::{AppContext as _, AsyncApp, WeakEntity};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use super::chronicle::{Chronicle, Page};
use crate::fault::{Doing, about_git};

const LOOKS_AGAIN: Duration = Duration::from_secs(3);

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

pub(super) fn trouble(error: &GitError, root: &Path) -> Page {
    if matches!(error, GitError::NotARepository(_)) {
        return Page::NoGit;
    }
    tracing::warn!(%error, root = %root.display(), "the history could not be read");
    Page::Failed(Box::new(about_git(error, &doing(root))))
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
        let read = match news {
            Told::First(log) => Ok(log),
            Told::Whole(Ok(log)) => {
                keep_watch(&this, project, &root, &tell, cx).await;
                Ok(log)
            }
            Told::Whole(Err(error)) => Err(error),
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
        let waits = read.is_err();
        let written = this.update(cx, |this, cx| match read {
            Ok(log) => this.read(project, log, cx),
            Err(error) => this.write(project, trouble(&error, &root), cx),
        });
        if written.is_err() {
            return;
        }
        if waits {
            wait_for_git(&root, cx).await;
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
            tracing::warn!(%error, root = %root.display(), "the history is not watched");
        }
    }
}

async fn wait_for_git(root: &Path, cx: &AsyncApp) {
    loop {
        cx.background_executor().timer(LOOKS_AGAIN).await;
        let folder = root.to_owned();
        let found = cx.background_spawn(async move { ade_git::is_repository(&folder) });
        if found.await {
            return;
        }
    }
}
