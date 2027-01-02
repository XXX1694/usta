use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_files::tree::read_folder;
use ade_files::{FileError, Watch};
use gpui_kit::{AppContext as _, Context};
use tokio::sync::mpsc::unbounded_channel;

use super::Files;
use super::model::Folder;

const SIGN_STANDS: Duration = Duration::from_millis(3_100);

fn read(root: &Path, folder: &Path) -> Folder {
    match read_folder(root, folder) {
        Ok(entries) => Folder::Read(entries.into()),
        Err(FileError::Read(error)) if is_missing(&error) => Folder::Gone,
        Err(_) => Folder::Shut,
    }
}

fn is_missing(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

impl Files {
    pub(super) fn begins_to_watch(&mut self, cx: &mut Context<Self>) {
        self.watch = None;
        if !self.has_a_folder() {
            self._listens = None;
            return;
        }
        let (tells, mut told) = unbounded_channel::<Vec<PathBuf>>();
        let begun = cx.background_spawn(async move {
            Watch::begin(move |folders| {
                tells.send(folders).ok();
            })
        });
        self._listens = Some(cx.spawn(async move |this, cx| {
            let Ok(watch) = begun.await else {
                return;
            };
            let kept = this.update(cx, |files, _| {
                files.watch = Some(Arc::new(watch));
                files.watches_the_seen();
            });
            if kept.is_err() {
                return;
            }
            while let Some(folders) = told.recv().await {
                let is_here = this.update(cx, |files, cx| files.reads(folders, cx));
                if is_here.is_err() {
                    return;
                }
            }
        }));
    }

    fn watches_the_seen(&self) {
        if let Some(watch) = &self.watch {
            for folder in self.model.seen_folders() {
                watch.follow(&folder, None);
            }
        }
    }

    pub(super) fn reads_what_is_wanted(&mut self, cx: &mut Context<Self>) {
        if !self.has_a_folder() {
            return;
        }
        let wanted = self.model.wanted();
        for folder in &wanted {
            self.model.is_reading(folder);
        }
        self.reads(wanted, cx);
    }

    pub(super) fn reads_again(&mut self, cx: &mut Context<Self>) {
        if self.has_a_folder() {
            self.reads(self.model.seen_folders(), cx);
        }
    }

    fn reads(&mut self, folders: Vec<PathBuf>, cx: &mut Context<Self>) {
        if folders.is_empty() {
            return;
        }
        let root = self.model.root().to_owned();
        let asked = root.clone();
        let project = self.root_of_the_project(cx);
        let read = cx.background_spawn(async move {
            let read = folders.into_iter().map(|folder| {
                let inside = read(&root, &folder);
                (folder, inside)
            });
            let read: Vec<_> = read.collect();
            let is_gone = read
                .iter()
                .any(|(folder, inside)| *folder == root && *inside == Folder::Gone);
            let lost = project.filter(|project| is_gone && !project.is_dir());
            (read, lost.is_some())
        });
        cx.spawn(async move |this, cx| {
            let (read, has_lost_the_project) = read.await;
            this.update(cx, |files, cx| {
                if *files.model.root() == *asked {
                    if has_lost_the_project != files.has_lost_the_project {
                        files.has_lost_the_project = has_lost_the_project;
                        cx.notify();
                    }
                    files.has_read(read, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn has_read(&mut self, read: Vec<(PathBuf, Folder)>, cx: &mut Context<Self>) {
        let mut is_new = false;
        for (folder, inside) in read {
            let known = self.model.folder(&folder);
            let is_first = matches!(known, None | Some(Folder::Reading));
            if known == Some(&inside) {
                continue;
            }
            is_new = true;
            if let Some(watch) = self.watch.as_ref().filter(|_| is_first) {
                watch.follow(&folder, None);
            }
            self.model.has_read(&folder, inside);
        }
        if is_new {
            self.filter.is_old();
            self.reads_what_is_wanted(cx);
            self.lays(cx);
            if self.waits_to_be_seen {
                self.brings_into_view();
            }
        }
    }

    pub(super) fn looks_when_a_sign_goes(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SIGN_STANDS).await;
            this.update(cx, |files, cx| files.follows(cx)).ok();
        })
        .detach();
    }
}
