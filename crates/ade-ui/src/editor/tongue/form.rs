use std::future::pending;
use std::time::Duration;

use ade_files::Spans;
use ade_lsp::{Answer, Standing, Tongue};
use ade_words as say;
use gpui_kit::component::input::Rope;
use gpui_kit::{Context, Entity, Window};

use crate::editor::document::Document;
use crate::editor::page::CodePage;
use crate::editor::typing::indent_in;
use crate::toasts::{self, Toast};

const PATIENCE: Duration = Duration::from_secs(1);

struct Asked {
    front: Entity<Document>,
    text: Rope,
    answer: Answer<Spans>,
}

impl CodePage {
    fn asks_for_a_form(&self, cx: &Context<Self>) -> Option<Asked> {
        let front = self.front()?.clone();
        let read = front.read(cx);
        let text = read.field()?.read(cx).text().clone();
        let indent = indent_in(&text, read.path());
        let servers = self.tongues.servers()?;
        let answer = servers.forms(read.path(), indent.tab_size, !indent.hard_tabs);
        Some(Asked {
            front,
            text,
            answer,
        })
    }

    pub fn forms(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(asked) = self.asks_for_a_form(cx) else {
            return;
        };
        self.takes_the_form(asked, None, window, cx);
    }

    fn takes_the_form(
        &self,
        asked: Asked,
        then_saves_after: Option<Duration>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Asked {
            front,
            text,
            answer,
        } = asked;
        cx.spawn_in(window, async move |_, cx| {
            let clock = cx.background_executor().clone();
            let is_late = async {
                match then_saves_after {
                    Some(patience) => clock.timer(patience).await,
                    None => pending().await,
                }
            };
            let formed = tokio::select! {
                biased;
                formed = answer => formed.ok(),
                () = is_late => None,
            };
            cx.update(|window, cx| {
                let now = front.read(cx).field().map(|field| field.read(cx).text());
                let formed = formed.filter(|_| now == Some(&text));
                let is_formed = formed.is_some();
                front.update(cx, |document, cx| {
                    if let Some(edits) = formed {
                        document.replaces(&edits, window, cx);
                    }
                    if then_saves_after.is_some() {
                        document.save(window, cx);
                    }
                });
                if !is_formed {
                    let words = match then_saves_after {
                        Some(_) => say::code::saved_without_a_form(),
                        None => say::code::not_formatted(),
                    };
                    toasts::push(Toast::info(words), window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub(in crate::editor) fn saves_in_form(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(front) = self.front().map(|front| front.read(cx)) else {
            return false;
        };
        let Some(tongue) = Tongue::of_path(front.path()) else {
            return false;
        };
        let is_ready = self.tongues.standing(front.path()) == Some(&Standing::Ready);
        let is_formed = self.tongues.formed.contains(tongue.name());
        let is_wanted = is_formed && is_ready && front.is_edited();
        let Some(asked) = is_wanted.then(|| self.asks_for_a_form(cx)).flatten() else {
            return false;
        };
        self.takes_the_form(asked, Some(PATIENCE), window, cx);
        true
    }

    pub fn turns_the_form_on_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let front = self.front().map(|front| front.read(cx));
        let Some(tongue) = front.and_then(|front| Tongue::of_path(front.path())) else {
            return;
        };
        let words = match self.turns_the_form_of(tongue, cx) {
            false => say::code::is_not_formed_on_save(tongue.name()),
            true => say::code::is_formed_on_save(tongue.name()),
        };
        toasts::push(Toast::info(words), window, cx);
    }

    pub(crate) fn is_formed_on_save(&self, tongue: Tongue) -> bool {
        self.tongues.formed.contains(tongue.name())
    }

    pub(crate) fn turns_the_form_of(&mut self, tongue: Tongue, cx: &mut Context<Self>) -> bool {
        let is_formed = !self.tongues.formed.remove(tongue.name());
        if is_formed {
            self.tongues.formed.insert(tongue.name().to_owned());
        }
        self.remembers_soon(cx);
        cx.notify();
        is_formed
    }
}
