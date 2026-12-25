use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;

use ade_files::{Access, Found, open};
use ade_lsp::{LspError, Rewritten};
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState, Rope};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, SharedString, Subscription, Task, Window};

use super::put::word_around;
use crate::editor::page::CodePage;
use crate::editor::page::sweeping::{Stood, Sweep};
use crate::editor::typing::indent_in;
use crate::toasts::{self, Toast};

pub enum Stands {
    Naming,
    Asking,
    Shown(Vec<Sweep>),
    Refused(SharedString),
}

pub struct Renaming {
    of: PathBuf,
    was: String,
    text: Rope,
    pub(super) place: Range<usize>,
    pub(super) field: Entity<InputState>,
    pub(super) stands: Stands,
    asking: Option<Task<()>>,
    _hears: Subscription,
}

fn swept(rewritten: Vec<Rewritten>, open_texts: &HashMap<PathBuf, Rope>) -> Vec<Sweep> {
    let sweep = |rewritten: Rewritten| {
        let places = rewritten.edits.len();
        if let Some(text) = open_texts.get(&rewritten.path) {
            return Some(Sweep {
                edits: rewritten.spans(&text.to_string())?,
                stood: Stood::Open(text.clone()),
                path: rewritten.path,
                places,
            });
        }
        let Ok(Found::Text(opened)) = open(&rewritten.path) else {
            return None;
        };
        (opened.access == Access::Free).then_some(())?;
        Some(Sweep {
            edits: rewritten.spans(&opened.text)?,
            stood: Stood::Closed(Box::new(opened)),
            path: rewritten.path,
            places,
        })
    };
    rewritten.into_iter().filter_map(sweep).collect()
}

impl Renaming {
    pub fn sweeps(&self) -> &[Sweep] {
        match &self.stands {
            Stands::Shown(sweeps) => sweeps,
            _ => &[],
        }
    }

    pub fn field(&self) -> &Entity<InputState> {
        &self.field
    }
}

impl CodePage {
    pub fn renaming(&self) -> Option<&Renaming> {
        self.renaming.as_ref()
    }

    pub fn starts_to_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(front) = self.front().cloned() else {
            return;
        };
        let read = front.read(cx);
        let Some(field) = read.field().filter(|_| !read.is_only_read()) else {
            return;
        };
        if self.tongues.servers().is_none() {
            return;
        }
        let state = field.read(cx);
        let (text, cursor) = (state.text().clone(), state.cursor());
        let place = word_around(&text, cursor);
        if place.is_empty() {
            return;
        }
        let (of, was) = (
            read.path().to_owned(),
            text.slice(place.clone()).to_string(),
        );
        let field = cx.new(|cx| InputState::new(window, cx));
        field.update(cx, |field, cx| {
            field.set_value(was.clone(), window, cx);
            field.focus(window, cx);
            field.set_selected_range(0..was.len(), cx);
        });
        let hears =
            cx.subscribe_in(
                &field,
                window,
                |page, _, event: &InputEvent, window, cx| match event {
                    InputEvent::PressEnter { .. } => page.goes_on_renaming(window, cx),
                    InputEvent::Change => page.names_again(cx),
                    _ => {}
                },
            );
        self.offers_no_more(cx);
        self.renaming = Some(Renaming {
            of,
            was,
            text,
            place,
            field,
            stands: Stands::Naming,
            asking: None,
            _hears: hears,
        });
        cx.notify();
    }

    fn names_again(&mut self, cx: &mut Context<Self>) {
        if let Some(renaming) = &mut self.renaming {
            renaming.asking = None;
            renaming.stands = Stands::Naming;
            cx.notify();
        }
    }

    pub fn renames_no_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.renaming.take().is_some() {
            self.takes_the_keyboard(window, cx);
            cx.notify();
        }
    }

    pub fn goes_on_renaming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(renaming) = &mut self.renaming else {
            return;
        };
        match &mut renaming.stands {
            Stands::Asking | Stands::Refused(_) => {}
            Stands::Shown(sweeps) => {
                let sweeps = std::mem::take(sweeps);
                self.renames_no_more(window, cx);
                self.sweeps(sweeps, window, cx);
            }
            Stands::Naming => self.asks_to_rename(window, cx),
        }
    }

    fn asks_to_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let texts = self.opened_texts(cx);
        let Some(renaming) = &mut self.renaming else {
            return;
        };
        let name = renaming.field.read(cx).value().trim().to_owned();
        let is_still_there = texts.get(&renaming.of) == Some(&renaming.text);
        if name.is_empty() || name == renaming.was || !is_still_there {
            return self.renames_no_more(window, cx);
        }
        let Some(servers) = self.tongues.servers() else {
            return;
        };
        let asked = servers.renames(&renaming.of, renaming.place.start, &name);
        let found = cx.background_spawn(async move {
            let rewritten = asked.await?;
            let count = rewritten.len();
            let sweeps = swept(rewritten, &texts);
            Ok((count, sweeps))
        });
        renaming.stands = Stands::Asking;
        renaming.asking = Some(cx.spawn_in(window, async move |page, cx| {
            let found = found.await;
            cx.update(|window, cx| {
                page.update(cx, |page, cx| page.has_a_rename(found, window, cx))
                    .ok();
            })
            .ok();
        }));
        cx.notify();
    }

    fn has_a_rename(
        &mut self,
        found: Result<(usize, Vec<Sweep>), LspError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(renaming) = &mut self.renaming else {
            return;
        };
        cx.notify();
        let refused = match found {
            Err(LspError::Refused { words, .. }) => words.into(),
            Err(_) | Ok((0, _)) => say::code::nothing_to_rename().into(),
            Ok((count, sweeps)) if sweeps.len() < count => {
                say::code::not_every_file_can_change(count - sweeps.len()).into()
            }
            Ok((_, sweeps)) => {
                let is_only_here = sweeps.iter().all(|sweep| sweep.path == renaming.of);
                renaming.stands = Stands::Shown(sweeps);
                if is_only_here {
                    self.goes_on_renaming(window, cx);
                }
                return;
            }
        };
        renaming.stands = Stands::Refused(refused);
    }

    pub fn forms(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(front) = self.front().cloned() else {
            return;
        };
        let read = front.read(cx);
        let (Some(field), Some(servers)) = (read.field(), self.tongues.servers()) else {
            return;
        };
        let text = field.read(cx).text().clone();
        let indent = indent_in(&text, read.path());
        let asked = servers.forms(read.path(), indent.tab_size, !indent.hard_tabs);
        cx.spawn_in(window, async move |_, cx| {
            let formed = asked.await;
            cx.update(|window, cx| {
                let now = front.read(cx).field().map(|field| field.read(cx).text());
                let is_the_same = now == Some(&text);
                match formed.ok().filter(|_| is_the_same) {
                    Some(edits) => front.update(cx, |document, cx| {
                        document.replaces(&edits, window, cx);
                    }),
                    None => {
                        let words = say::code::not_formatted();
                        toasts::push(Toast::info(words), window, cx);
                    }
                }
            })
            .ok();
        })
        .detach();
    }
}
