use std::collections::HashMap;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ade_files::{Access, Found, Spans, open};
use ade_lsp::{LspError, Rewritten};
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState, Rope};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, SharedString, Subscription, Task, Window};

use super::put::word_around;
use crate::editor::page::CodePage;
use crate::editor::page::sweeping::{Stood, Sweep};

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

fn whole_words<'a>(text: &'a str, place: &Range<usize>) -> &'a str {
    let is_of_a_word = |letter: char| letter.is_alphanumeric() || letter == '_';
    let (before, after) = (&text[..place.start], &text[place.end..]);
    let start = before.trim_end_matches(is_of_a_word).len();
    let end = text.len() - after.trim_start_matches(is_of_a_word).len();
    &text[start..end]
}

pub(super) struct Known {
    pub(super) open: HashMap<PathBuf, Rope>,
    pub(super) asked_at: SystemTime,
    pub(super) was: Option<String>,
}

impl Known {
    pub(super) fn now(open: HashMap<PathBuf, Rope>) -> Self {
        Self {
            open,
            asked_at: SystemTime::now(),
            was: None,
        }
    }

    fn is_younger(&self, path: &Path) -> bool {
        let changed_at = fs::metadata(path).and_then(|known| known.modified());
        changed_at.is_ok_and(|changed_at| changed_at > self.asked_at)
    }

    fn still_holds(&self, edits: &Spans, text: &str) -> bool {
        let Some(was) = &self.was else {
            return true;
        };
        let mut spans = edits.iter();
        spans.all(|span| whole_words(text, &span.old).contains(was.as_str()))
    }
}

pub(super) fn swept(rewritten: Vec<Rewritten>, known: &Known) -> Vec<Sweep> {
    let sweep = |rewritten: Rewritten| {
        let places = rewritten.edits.len();
        if let Some(text) = known.open.get(&rewritten.path) {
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
        let edits = rewritten.spans(&opened.text)?;
        let is_sound = opened.access == Access::Free
            && !known.is_younger(&rewritten.path)
            && known.still_holds(&edits, &opened.text);
        is_sound.then_some(Sweep {
            edits,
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
                self.sweeps(sweeps, window, cx).detach();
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
        let known = Known {
            was: Some(renaming.was.clone()),
            ..Known::now(texts)
        };
        let asked = servers.renames(&renaming.of, renaming.place.start, &name);
        let found = cx.background_spawn(async move {
            let rewritten = asked.await?;
            let count = rewritten.len();
            let sweeps = swept(rewritten, &known);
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
            Err(LspError::MovesFiles) => say::code::moves_files().into(),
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
}

#[cfg(test)]
mod tests {
    use ade_files::Span;

    use super::*;

    #[test]
    fn a_closed_file_that_moved_under_the_server_is_not_touched() {
        let room = tempfile::tempdir().unwrap();
        let path = room.path().join("cart.rs");
        fs::write(&path, "total();\n").unwrap();
        let known = |was: Option<&str>| Known {
            was: was.map(str::to_owned),
            ..Known::now(HashMap::new())
        };
        let edits = |old: Range<usize>, text: &str| {
            let new = "sum".to_owned();
            Spans::new(vec![Span { old, new }], text).unwrap()
        };
        let text = "total();\n";
        assert!(known(Some("total")).still_holds(&edits(0..5, text), text));
        let moved = "let a = 1;\ntotal();\n";
        assert!(!known(Some("total")).still_holds(&edits(0..5, moved), moved));
        assert!(known(Some("total")).still_holds(&edits(5..5, text), text));
        assert!(known(Some("total")).still_holds(&edits(2..3, text), text));
        assert!(!known(Some("total")).still_holds(&edits(8..8, text), text));
        assert!(known(None).still_holds(&edits(0..5, moved), moved));
        let earlier = Known {
            asked_at: SystemTime::UNIX_EPOCH,
            ..known(None)
        };
        assert!(earlier.is_younger(&path) && !known(None).is_younger(&path));
    }
}
