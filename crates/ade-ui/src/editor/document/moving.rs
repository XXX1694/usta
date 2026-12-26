use std::path::Path;
use std::sync::Arc;

use ade_files::real_name;
use gpui_kit::{AppContext as _, Context, Window};

use super::Document;
use crate::editor::is_private;

impl Document {
    pub fn turn(&self) -> u64 {
        self.turn
    }

    pub fn is_now_at(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.disk.leave(&self.path);
        self.forgets(cx);
        self.path = path.to_owned();
        self.real = None;
        self.is_private |= is_private(path);
        self.keeping.edited();
        if self.is_edited {
            self.keeps_soon(cx);
        }
        let stamp = self.page().map(|page| page.basis.stamp.clone());
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let known = cx.background_spawn(async move {
            disk.follow(&path, stamp.as_ref());
            (real_name(&path), path)
        });
        cx.spawn(async move |this, cx| {
            let (real, path) = known.await;
            this.update(cx, |this, cx| {
                if this.path == path {
                    this.real = Some(real);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        self.looks(window, cx);
        cx.notify();
    }
}
