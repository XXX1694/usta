use std::sync::Arc;

use ade_git::CommitDetail;
use gpui_kit::{AppContext as _, Context};

use super::book::doing;
use super::chronicle::Chronicle;
use crate::cockpit::ReadCommit;
use crate::fault::{Fault, about_git};

pub(crate) struct Opened {
    pub(crate) read: ReadCommit,
    pub(crate) detail: Option<Result<Arc<CommitDetail>, Box<Fault>>>,
}

impl Chronicle {
    pub(super) fn follow_opened(&mut self, cx: &mut Context<Self>) {
        let read = self.cockpit.read(cx).commit_read();
        if self.opened.as_ref().map(|opened| opened.read) == read {
            return;
        }
        self.opened = read.map(|read| Opened { read, detail: None });
        cx.notify();
        let Some(read) = read else {
            return;
        };
        let Some(root) = self.root_of(read.project, cx) else {
            return;
        };
        let told = cx.background_spawn(async move {
            ade_git::commit_detail(&root, read.id)
                .map(Arc::new)
                .map_err(|error| Box::new(about_git(&error, &doing(&root))))
        });
        cx.spawn(async move |this, cx| {
            let detail = told.await;
            this.update(cx, |this, cx| {
                let opened = this.opened.as_mut().filter(|opened| opened.read == read);
                if let Some(opened) = opened {
                    opened.detail = Some(detail);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
