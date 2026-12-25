use std::sync::Arc;
use std::time::Duration;

use ade_lsp::{Applying, LspError, PATIENCE, Remedy, Rewritten};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{AsyncWindowContext, Context, Task, Window};

use super::ask::Asker;
use super::rename::{Known, swept};
use crate::editor::page::CodePage;
use crate::toasts::{self, Toast};

const AFTER_A_COMMAND: Duration = Duration::from_secs(5);

fn says(words: &'static str, cx: &mut AsyncWindowContext) {
    cx.update(|window, cx| toasts::push(Toast::warning(words), window, cx))
        .ok();
}

async fn made_whole(asker: &Asker, remedy: Remedy) -> Result<Remedy, LspError> {
    if remedy.edits().is_some() {
        return Ok(remedy);
    }
    let whole = asker.servers.makes_whole(&asker.path, &remedy).await;
    match whole {
        Ok(whole) => Ok(whole.unwrap_or(remedy)),
        Err(_) if remedy.has_a_command() => Ok(remedy),
        Err(error) => Err(error),
    }
}

impl CodePage {
    pub(super) fn takes_a_remedy(
        &mut self,
        asker: Asker,
        remedy: Remedy,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.spawn_in(window, async move |page, cx| {
            let known = page.read_with(cx, |page, _| page.tongues.asked_of.clone());
            let known = known.ok().flatten();
            let Ok(whole) = made_whole(&asker, remedy).await else {
                return says(say::code::the_server_did_nothing(), cx);
            };
            let Ok(edits) = whole.edits().transpose() else {
                return says(say::code::moves_files(), cx);
            };
            let has_edits = edits.is_some();
            if let (Some(edits), Some(known)) = (edits, known) {
                let lands = cx.update(|window, cx| {
                    page.update(cx, |page, cx| {
                        page.takes_what_was_rewritten(edits, known, window, cx)
                    })
                });
                let Ok(Ok(lands)) = lands else {
                    return;
                };
                if !lands.await {
                    return;
                }
            }
            if !whole.has_a_command() {
                if !has_edits {
                    says(say::code::the_server_did_nothing(), cx);
                }
                return;
            }
            page.update(cx, |page, cx| page.awaits_edits(cx)).ok();
            let clock = cx.background_executor().clone();
            let is_done = match asker.servers.runs(&asker.path, &whole) {
                Ok(ran) => tokio::select! {
                    biased;
                    ran = ran => ran.is_ok(),
                    () = clock.timer(PATIENCE) => false,
                },
                Err(_) => false,
            };
            if !is_done && !has_edits {
                says(say::code::the_server_did_nothing(), cx);
            }
            clock.timer(AFTER_A_COMMAND).await;
            page.update(cx, |page, _| page.tongues.awaits_edits = None)
                .ok();
        })
        .detach();
    }

    fn awaits_edits(&mut self, cx: &mut Context<Self>) {
        let known = Known::now(self.opened_texts(cx));
        self.tongues.awaits_edits = Some(Arc::new(known));
    }

    pub(super) fn hears_what_was_rewritten(
        &mut self,
        rewritten: Result<Vec<Rewritten>, LspError>,
        applying: Applying,
        cx: &mut Context<Self>,
    ) {
        let Some(known) = self.tongues.awaits_edits.clone() else {
            tracing::warn!("a language server wanted to change files on its own");
            return;
        };
        let handle = self.window;
        cx.spawn(async move |page, cx| {
            let lands = handle.update(cx, |_, window, cx| {
                let Ok(rewritten) = rewritten else {
                    let told = Toast::warning(say::code::moves_files());
                    toasts::push(told, window, cx);
                    return None;
                };
                page.update(cx, |page, cx| {
                    page.takes_what_was_rewritten(rewritten, known, window, cx)
                })
                .ok()
            });
            if let Some(lands) = lands.ok().flatten() {
                applying.is_done(lands.await);
            }
        })
        .detach();
    }

    fn takes_what_was_rewritten(
        &mut self,
        rewritten: Vec<Rewritten>,
        known: Arc<Known>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        let count = rewritten.len();
        let made = cx.background_spawn(async move { swept(rewritten, &known) });
        cx.spawn_in(window, async move |page, cx| {
            let sweeps = made.await;
            let lands = cx.update(|window, cx| {
                if sweeps.len() < count {
                    let words = say::code::nothing_was_changed(count - sweeps.len());
                    toasts::push(Toast::warning(words), window, cx);
                    return None;
                }
                page.update(cx, |page, cx| page.sweeps(sweeps, window, cx))
                    .ok()
            });
            match lands.ok().flatten() {
                Some(lands) => lands.await,
                None => false,
            }
        })
    }
}
