mod bar;
mod lit;
mod passages;
mod plainly;

pub(crate) use lit::ink;
pub(super) use lit::{Lit, Marks, holds_it, styled};
pub(super) use passages::is_counted;

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{EventId, SessionId};
use ade_files::search::{Ask, Search};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Focusable as _, Subscription, Task, Window};

use super::SessionView;
use crate::focus::Walk;
use crate::tokens::waits;
use passages::{Hit, Passage, hits, passages};

pub(crate) const IN_THE_CHAT: &str = "Chat || (Chat > Input)";
pub(crate) const WHILE_FINDING: &str = "Finding || (Finding > Input)";

type Stands = (EventId, usize);

pub(super) fn context(is_finding: bool) -> &'static str {
    match is_finding {
        true => "Chat Finding",
        false => "Chat",
    }
}

pub(super) struct Find {
    words: Entity<InputState>,
    session: SessionId,
    passages: Option<Arc<[Passage]>>,
    search: Option<Rc<Search>>,
    hits: Vec<Hit>,
    at: Option<usize>,
    revision: u64,
    sight: Walk<()>,
    reading: Option<Task<()>>,
    seeking: Option<Task<()>>,
    is_behind: bool,
    brings: Cell<bool>,
    _hears: Subscription,
}

fn ask(words: &str) -> Ask {
    Ask {
        words: words.to_owned(),
        ..Ask::default()
    }
}

fn searched(words: &str) -> Option<Search> {
    match words.trim().is_empty() {
        true => None,
        false => Search::new(Path::new(""), &ask(words)).ok(),
    }
}

fn nearest(hits: &[Hit], from: usize) -> Option<usize> {
    let below = hits.iter().position(|hit| hit.passage >= from);
    below.or_else(|| hits.len().checked_sub(1))
}

impl Find {
    pub(super) fn count(&self) -> (usize, usize) {
        (self.at.map_or(0, |at| at + 1), self.hits.len())
    }

    fn is_settled(&self) -> bool {
        self.passages.is_some() && self.seeking.is_none()
    }

    fn here(&self) -> Option<(&Passage, usize)> {
        let hit = self.hits.get(self.at?)?;
        Some((self.passages.as_ref()?.get(hit.passage)?, hit.nth))
    }

    fn stands(&self) -> Option<Stands> {
        self.here().map(|(passage, nth)| (passage.key, nth))
    }

    fn place_of(&self, stands: Stands) -> Option<usize> {
        let passages = self.passages.as_ref()?;
        self.hits.iter().position(|hit| {
            let passage = passages.get(hit.passage);
            hit.nth == stands.1 && passage.is_some_and(|passage| passage.key == stands.0)
        })
    }
}

impl SessionView {
    pub fn finds_in_the_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.shown else {
            return;
        };
        self.leaves_the_calls();
        if self
            .find
            .as_ref()
            .is_none_or(|find| find.session != session)
        {
            let words = cx.new(|cx| {
                let words = InputState::new(window, cx);
                words.placeholder(ade_words::composer::find_in_the_chat())
            });
            let hears =
                cx.subscribe_in(
                    &words,
                    window,
                    |view, _, event: &InputEvent, _, cx| match event {
                        InputEvent::Change => {
                            view.seeks_the_words(waits::FIND_AFTER_A_LETTER, true, cx)
                        }
                        InputEvent::PressEnter { shift, .. } => {
                            view.steps_through_the_found(if *shift { -1 } else { 1 }, cx);
                        }
                        InputEvent::Focus | InputEvent::Blur => {}
                    },
                );
            self.find = Some(Find {
                words,
                session,
                passages: None,
                search: None,
                hits: Vec::new(),
                at: None,
                revision: 0,
                sight: Walk::new(cx),
                reading: None,
                seeking: None,
                is_behind: false,
                brings: Cell::default(),
                _hears: hears,
            });
            self.reads_the_whole_chat(cx);
        }
        if let Some(find) = &self.find {
            find.words.update(cx, |words, cx| {
                words.focus(window, cx);
                let all = 0..words.value().len();
                words.set_selected_range(all, cx);
            });
        }
        cx.notify();
    }

    pub(super) fn finds_by_key(&self, window: &Window, cx: &App) -> bool {
        let find = self.find.as_ref();
        find.is_some_and(|find| find.words.read(cx).focus_handle(cx).is_focused(window))
    }

    pub fn is_finding(&self) -> bool {
        self.find.is_some()
    }

    pub fn found_count(&self) -> Option<(usize, usize)> {
        let find = self.find.as_ref().filter(|find| find.is_settled())?;
        Some(find.count())
    }

    pub fn finds_no_more(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(find) = self.find.take() else {
            return false;
        };
        let had_the_keyboard = find.words.read(cx).focus_handle(cx).is_focused(window);
        if had_the_keyboard {
            match find.here().is_some() {
                true => window.focus(self.walk.focus(), cx),
                false => self.focus_composer(window, cx),
            }
        }
        cx.notify();
        true
    }

    fn reads_the_whole_chat(&mut self, cx: &mut Context<Self>) {
        let Some(find) = &mut self.find else {
            return;
        };
        let session = find.session;
        let whole = self.cockpit.read(cx).whole_chat(session);
        find.is_behind = false;
        let read = cx.background_spawn(async move {
            let told = whole().told;
            Arc::<[Passage]>::from(passages(&told))
        });
        find.reading = Some(cx.spawn(async move |view, cx| {
            let read = read.await;
            view.update(cx, |view, cx| {
                let Some(find) = view.find.as_mut().filter(|find| find.session == session) else {
                    return;
                };
                let is_first = find.passages.is_none();
                let stood = find.stands();
                find.reading = None;
                find.passages = Some(read);
                view.has_new_passages(stood, is_first, cx);
            })
            .ok();
        }));
    }

    fn has_new_passages(&mut self, stood: Option<Stands>, goes: bool, cx: &mut Context<Self>) {
        let Some(find) = &mut self.find else {
            return;
        };
        if let (Some(search), Some(passages)) = (&find.search, &find.passages) {
            find.hits = hits(search, passages);
            find.at = stood.and_then(|stood| find.place_of(stood));
            find.revision += 1;
        }
        self.seeks_the_words(Duration::ZERO, goes, cx);
    }

    fn where_it_stands(&self, cx: &App) -> Option<(EventId, usize)> {
        let top = self.list.logical_scroll_top().item_ix;
        let cockpit = self.cockpit.read(cx);
        let timeline = cockpit.state().timeline(self.shown?)?;
        let last = timeline.len().checked_sub(1)?;
        Some((timeline.items().get(top.min(last))?.key(), top))
    }

    fn seeks_the_words(&mut self, pause: Duration, goes: bool, cx: &mut Context<Self>) {
        let from = self.where_it_stands(cx).map(|(key, _)| key);
        let Some(find) = &mut self.find else {
            return;
        };
        let words = find.words.read(cx).value().to_string();
        let Some(passages) = find.passages.clone() else {
            return;
        };
        let stood = find.stands().filter(|_| !goes);
        find.seeking = Some(cx.spawn(async move |view, cx| {
            if !pause.is_zero() {
                cx.background_executor().timer(pause).await;
            }
            let found = cx.background_spawn(async move {
                let search = searched(&words);
                let found = search.as_ref().map(|search| hits(search, &passages));
                let from = passages.iter().position(|it| Some(it.top) == from);
                (search, found.unwrap_or_default(), from)
            });
            let (search, found, from) = found.await;
            view.update(cx, |view, cx| {
                let Some(find) = &mut view.find else {
                    return;
                };
                find.seeking = None;
                find.search = search.map(Rc::new);
                find.hits = found;
                find.at = stood
                    .and_then(|stood| find.place_of(stood))
                    .or_else(|| nearest(&find.hits, from.unwrap_or(usize::MAX)));
                find.revision += 1;
                if goes {
                    view.shows_the_found(cx);
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    pub fn steps_through_the_found(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(find) = &mut self.find else {
            return;
        };
        let count = find.hits.len().cast_signed();
        let Some(at) = find.at.filter(|_| count > 0) else {
            return;
        };
        find.at = Some((at.cast_signed() + by).rem_euclid(count).cast_unsigned());
        find.revision += 1;
        self.shows_the_found(cx);
        cx.notify();
    }

    fn shows_the_found(&mut self, cx: &mut Context<Self>) {
        let Some(find) = &mut self.find else {
            return;
        };
        let here = find.here().map(|(passage, _)| passage.clone());
        let Some(passage) = here else {
            return;
        };
        find.sight.go(());
        find.brings.set(true);
        if passage.key != passage.top && self.expanded.insert(passage.key) {
            self.folds.turn(passage.key, true, cx);
        }
        self.arrive_at(passage.top, passage.at, cx);
    }

    pub(super) fn find_follows(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let Some(find) = self.find.as_mut().filter(|find| find.session == session) else {
            return;
        };
        if std::mem::replace(&mut find.is_behind, true) {
            return;
        }
        cx.spawn(async move |view, cx| {
            cx.background_executor()
                .timer(waits::FIND_AFTER_A_STEP)
                .await;
            view.update(cx, |view, cx| {
                if view.find.as_ref().is_some_and(|find| find.is_behind) {
                    view.reads_the_whole_chat(cx);
                }
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_place_is_the_nearest_one_below_or_the_last_one() {
        let hits = [(0, 0), (4, 0), (4, 1), (9, 0)];
        let hits = hits.map(|(passage, nth)| Hit { passage, nth });
        assert_eq!(nearest(&hits, 3), Some(1));
        assert_eq!(nearest(&hits, 4), Some(1));
        assert_eq!(nearest(&hits, 10), Some(3), "nothing stands below");
        assert_eq!(nearest(&[], 0), None);
    }
}
