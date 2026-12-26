use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Subscription, Window};

use super::CodePage;
use crate::editor::desk::{Desk, How, Tab};
use crate::editor::disk::Recall;
use crate::editor::memory::Memory;
use crate::toasts::{self, Toast};

const SOON: Duration = Duration::from_millis(500);

pub(super) fn ends_well(cx: &mut Context<CodePage>) -> Subscription {
    cx.on_app_quit(|page, cx| {
        let memory = page.memory(true);
        let disk = page.recalled.is_some().then(|| Arc::clone(&page.disk));
        cx.background_spawn(async move {
            if let Some(disk) = disk {
                disk.remembers(&memory);
            }
        })
    })
}

impl CodePage {
    pub(super) fn recalls_soon(&self, window: &Window, cx: &mut Context<Self>) {
        let disk = Arc::clone(&self.disk);
        let recall = cx.background_spawn(async move { disk.recall() });
        cx.spawn_in(window, async move |page, cx| {
            let recall = recall.await;
            cx.update(|window, cx| {
                page.update(cx, |page, cx| page.recalls(recall, window, cx))
                    .ok();
            })
            .ok();
        })
        .detach();
    }

    fn recalls(&mut self, recall: Recall, window: &mut Window, cx: &mut Context<Self>) {
        let torn: Vec<PathBuf> = recall.torn.iter().map(|torn| torn.path.clone()).collect();
        let Memory {
            tabs,
            front,
            recent,
            servers,
            formed,
            opens_in,
            areas,
            ..
        } = recall.memory.clone();
        self.tongues.consent = servers;
        self.tongues.formed = formed;
        self.opens_in = opens_in;
        let (now, front_now) = self.desk.memory();
        if now.is_empty() {
            self.areas = areas;
        }
        let forgotten = torn.iter().chain(&recall.unsaved).map(|path| Tab {
            path: path.clone(),
            is_preview: false,
        });
        let before = tabs.len();
        let tabs: Vec<Tab> = tabs.into_iter().chain(forgotten).collect();
        let front = match now.is_empty() {
            true => front.min(before.max(1) - 1),
            false => tabs.len() + front_now,
        };
        let recent = [self.desk.recent(), &recent].concat();
        self.desk = Desk::again([tabs, now].concat(), front);
        self.desk.recalls(recent);
        self.recalled = Some(recall);
        if let [first, ..] = torn.as_slice() {
            self.tells_of_a_torn_file(first, window, cx);
        }
        self.remembers_soon(cx);
        cx.notify();
    }

    fn tells_of_a_torn_file(&self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let name = path.file_name().unwrap_or(path.as_os_str());
        let (page, opened) = (cx.weak_entity(), path.to_owned());
        let toast = Toast::warning(say::code::torn())
            .title(name.to_string_lossy().into_owned())
            .on_click(move |window, cx| {
                page.update(cx, |page, cx| page.open(&opened, How::ToStay, window, cx))
                    .ok();
            });
        toasts::push(toast, window, cx);
    }

    fn memory(&self, is_over: bool) -> Memory {
        let (tabs, front) = self.desk.memory();
        Memory {
            tabs,
            front,
            recent: self.desk.recent().to_vec(),
            servers: self.tongues.consent.clone(),
            formed: self.tongues.formed.clone(),
            opens_in: self.opens_in.clone(),
            areas: self.areas.clone(),
            is_over,
        }
    }

    pub(in crate::editor) fn remembers_soon(&mut self, cx: &mut Context<Self>) {
        self.tells_what_is_unsaved(cx);
        if self.recalled.is_none() {
            return;
        }
        self.remembering = Some(cx.spawn(async move |page, cx| {
            cx.background_executor().timer(SOON).await;
            page.update(cx, |page, cx| {
                let (disk, memory) = (Arc::clone(&page.disk), page.memory(false));
                cx.background_spawn(async move { disk.remembers(&memory) })
                    .detach();
            })
            .ok();
        }));
    }

    pub(super) fn wakes_the_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(front) = self.desk.front().map(Path::to_owned) {
            self.wakes(&front, window, cx);
        }
    }

    pub(super) fn after_a_crash(&mut self, path: &Path, cx: &mut Context<Self>) {
        let fell = |recall: &&mut Recall| recall.was_cut_off || !recall.torn.is_empty();
        let Some(recall) = self.recalled.as_mut().filter(fell) else {
            return;
        };
        let at = recall.torn.iter().position(|torn| torn.path == path);
        let torn = at.map(|at| recall.torn.remove(at));
        if (torn.is_some() || recall.unsaved.iter().any(|unsaved| unsaved == path))
            && let Some(document) = self.document(path).cloned()
        {
            document.update(cx, |document, _| document.comes_after_a_crash(torn));
        }
    }

    pub(crate) fn is_left_unsaved(&self, path: &Path) -> bool {
        let recall = self.recalled.as_ref();
        self.document(path).is_none()
            && recall.is_some_and(|recall| recall.unsaved.iter().any(|unsaved| unsaved == path))
    }
}
