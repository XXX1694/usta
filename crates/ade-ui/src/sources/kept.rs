use ade_core::ProjectId;
use ade_project::{LogSource, LogSources, ProjectError};
use gpui_kit::Context;
use gpui_kit::prelude::*;

use super::{Place, Sources};

impl Sources {
    pub fn look(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(home) = self.home.clone() else {
            return;
        };
        if self.known.contains_key(&project) {
            return;
        }
        let reads = cx.background_spawn(async move { LogSources::at(&home).load(project) });
        cx.spawn(async move |this, cx| {
            let read = reads.await;
            let _ = this.update(cx, |this, cx| {
                let read = read.unwrap_or_else(|error| {
                    tracing::warn!(%error, "the logs of a project were not read");
                    this.unread.insert(project, error);
                    Vec::new()
                });
                let known = this.known.entry(project).or_default();
                for source in read {
                    if !known.iter().any(|known| known.name == source.name) {
                        known.push(source);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn unread(&self, project: ProjectId) -> Option<&ProjectError> {
        self.unread.get(&project)
    }

    pub(super) fn save(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(home) = self.home.clone() else {
            return;
        };
        if self.unread.contains_key(&project) {
            return;
        }
        let sources = self.of(project).to_vec();
        let before = self.saving.take();
        self.saving = Some(cx.background_spawn(async move {
            if let Some(before) = before {
                before.await;
            }
            if let Err(error) = LogSources::at(&home).save(project, &sources) {
                tracing::warn!(%error, "the logs of a project were not kept");
            }
        }));
    }

    pub fn keep(&mut self, project: ProjectId, source: LogSource, cx: &mut Context<Self>) {
        let known = self.known.entry(project).or_default();
        match known.iter_mut().find(|known| known.name == source.name) {
            Some(known) => known.command = source.command,
            None => known.push(source),
        }
        self.save(project, cx);
        cx.notify();
    }

    pub fn forget(&mut self, place: &Place, cx: &mut Context<Self>) {
        self.stop(place, cx);
        self.pages.remove(place);
        self.ended.remove(place);
        if let Some(known) = self.known.get_mut(&place.project) {
            known.retain(|known| known.name != place.name);
        }
        self.save(place.project, cx);
        cx.notify();
    }

    pub(super) fn is_on(&mut self, place: &Place, is_on: bool, cx: &mut Context<Self>) {
        let known = self.known.get_mut(&place.project);
        let known = known.and_then(|all| all.iter_mut().find(|known| known.name == place.name));
        if let Some(known) = known.filter(|known| known.was_on != is_on) {
            known.was_on = is_on;
            self.save(place.project, cx);
        }
    }
}
