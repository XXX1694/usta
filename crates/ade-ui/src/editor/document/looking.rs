use std::mem;
use std::ops::Range;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_files::{Basis, Meeting, Opened, Spans};
use gpui_kit::component::input::Rope;
use gpui_kit::{AppContext as _, Context, Task, Window};

use super::bringing::shows;
use super::{Body, Document, back_in};
use crate::editor::disk::{self, Came, Looked};
use crate::editor::reasons::{Reason, Unsaved};
use crate::motion::now;
use crate::tokens::motion;

const JOINED_STANDS: Duration = Duration::from_secs(10);
const IS_COMPOSING: Duration = Duration::from_millis(200);

#[derive(Default)]
pub(super) struct Looking {
    is_under_way: bool,
    is_asked_again: bool,
    pub(super) keeps_the_cursor: bool,
}

impl Looking {
    pub(super) fn is_under_way(&self) -> bool {
        self.is_under_way
    }

    pub(super) fn asks_again(&mut self) {
        self.is_asked_again = true;
    }
}

pub(super) struct Joined {
    before: Arc<str>,
    after: Arc<str>,
    places: usize,
    _goes: Task<()>,
}

pub struct Lit {
    pub places: Vec<Range<usize>>,
    pub since: Instant,
    text: Rope,
}

#[derive(Default)]
pub(super) struct News {
    joined: Option<Joined>,
    lit: Option<Lit>,
    changed_at: Option<Instant>,
}

impl News {
    pub(super) fn forgets_what_was_joined(&mut self) {
        self.joined = None;
    }

    pub(super) fn reason(&self) -> Option<Reason> {
        let joined = self.joined.as_ref()?;
        Some(Reason::Joined(joined.places))
    }

    pub(super) fn follows(&mut self, text: &Rope) {
        self.lit.take_if(|lit| lit.text != *text);
    }
}

fn places_of(edits: &Spans) -> Vec<Range<usize>> {
    let mut shift = 0_isize;
    let place = |span: &ade_files::Span| {
        let start = span.old.start.saturating_add_signed(shift);
        shift += span.new.len().cast_signed() - span.old.len().cast_signed();
        start..start + span.new.len()
    };
    edits.iter().map(place).collect()
}

impl Document {
    pub fn lit(&self) -> Option<&Lit> {
        self.news.lit.as_ref()
    }

    pub fn changed_there_at(&self) -> Option<Instant> {
        self.news.changed_at
    }

    pub fn looks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.looking.is_under_way || self.saving.is_under_way() {
            self.looking.is_asked_again = true;
            return;
        }
        let page = match &self.body {
            Body::Reading => return,
            Body::Shut(_) => return self.reads(window, cx),
            Body::Text(page) => page,
        };
        let field = page.field.read(cx);
        if field.is_composing() {
            return self.looks_later(window, cx);
        }
        let (text, basis) = (field.text().clone(), page.basis.clone());
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let (stands, known) = (self.stands, self.parting().cloned());
        self.looking.is_under_way = true;
        let looked = cx.background_spawn(async move {
            let ours: Arc<str> = text.to_string().into();
            let looked = disk.looks(&path, &ours, &basis, known.as_deref());
            (ours, looked)
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let (ours, looked) = looked.await;
            back_in(&this, handle, cx, |this, window, cx| {
                this.looking.is_under_way = false;
                let is_old = this.stands != stands || this.saving.is_under_way();
                if is_old {
                    this.looking.is_asked_again = true;
                } else {
                    this.looked(&ours, looked, window, cx);
                }
                this.looks_if_asked(window, cx);
                this.tells_whether_it_was_saved();
            });
        })
        .detach();
    }

    pub(super) fn looks_if_asked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.saving.is_under_way() && mem::take(&mut self.looking.is_asked_again) {
            self.looks(window, cx);
        }
    }

    fn looks_later(&self, window: &Window, cx: &mut Context<Self>) {
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(IS_COMPOSING).await;
            back_in(&this, handle, cx, Self::looks);
        })
        .detach();
    }

    fn has_gone_on(&self, ours: &str, cx: &Context<Self>) -> bool {
        self.field().is_some_and(|field| {
            let text = field.read(cx).text();
            let is_a_lot = disk::is_a_lot(ours) || disk::is_a_lot_of(text);
            is_a_lot && *text != *ours
        })
    }

    fn looked(&mut self, ours: &str, looked: Looked, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(looked, Looked::Came(_)) && self.has_gone_on(ours, cx) {
            return self.looks_later(window, cx);
        }
        let is_to_be_saved = !matches!(looked, Looked::Came(_)) && self.contest.was_asked_to_save();
        match looked {
            Looked::Came(came) => return self.meets(ours, *came, window, cx),
            Looked::AsItWas if is_to_be_saved => return self.save(window, cx),
            Looked::Became(shut) if !self.is_edited => self.body = Body::Shut(shut),
            Looked::AsItWas => self.is_troubled_no_more(Reason::Gone),
            Looked::Gone => self.is_in_trouble(Reason::Gone),
            Looked::Became(_) => self.is_in_trouble(Reason::NotSaved(Unsaved::ChangedThere)),
        }
        cx.notify();
    }

    fn is_in_trouble(&mut self, trouble: Reason) {
        if let Body::Text(page) = &mut self.body {
            page.trouble = Some(trouble);
        }
    }

    fn is_troubled_no_more(&mut self, by: Reason) {
        if let Body::Text(page) = &mut self.body {
            page.trouble = page.trouble.filter(|trouble| *trouble != by);
        }
    }

    fn meets(&mut self, ours: &str, came: Came, window: &mut Window, cx: &mut Context<Self>) {
        let Came {
            now: found,
            met,
            after,
            parting,
            stands_on,
            is_on_the_way,
        } = came;
        if is_on_the_way {
            return self.comes_nearer_to_a_merge((ours, &after), found, met.meeting, window, cx);
        }
        let was_merged_elsewhere = parting.is_none() && self.is_as_the_merge_left_it(ours);
        self.parts(parting, window, cx);
        if was_merged_elsewhere {
            return self.begins_anew(&found, window, cx);
        }
        if self.contest.is_with(&found) {
            self.contest.was_asked_to_save();
            return;
        }
        self.stands_in_the_merge(stands_on, cx);
        self.news.changed_at = Some(now(cx));
        let over = met.overwritten;
        let over = over.filter(|_| !self.contest.is_settled_in_part());
        match met.meeting {
            Meeting::Same => self.joined((ours, &after), found, Spans::default(), window, cx),
            Meeting::Theirs(edits) | Meeting::Both(edits) => {
                self.joined((ours, &after), found, edits, window, cx);
            }
            Meeting::Clash(clash) => {
                if let Body::Text(page) = &mut self.body {
                    page.trouble = None;
                    page.access = found.access;
                }
                self.disputes(found, &clash, ours, cx);
                self.begins_at_the_first_place(cx);
            }
        }
        if let Some(over) = over {
            self.loses(over, &after, cx);
        }
        cx.notify();
    }

    fn joined(
        &mut self,
        texts: (&str, &str),
        found: Opened,
        edits: Spans,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_chosen = self.is_of_a_merge() && self.contest.is_settled_in_part();
        if self.takes_in(texts, found, edits, window, cx)
            && (self.contest.was_asked_to_save() || is_chosen)
        {
            self.save(window, cx);
        }
    }

    pub(super) fn takes_in(
        &mut self,
        (ours, after): (&str, &str),
        found: Opened,
        edits: Spans,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(field) = self.field().cloned() else {
            return false;
        };
        let before = field.read(cx).text().to_string();
        let brought = match before == ours {
            true => Ok(Some(edits).filter(|edits| !edits.is_empty())),
            false => disk::catch_up(ours, &before, after),
        };
        let Ok(brought) = brought else {
            self.looks_later(window, cx);
            return false;
        };
        self.contest.closes();
        let was_edited = self.is_edited;
        if let Body::Text(page) = &mut self.body {
            page.trouble = None;
            page.access = found.access;
        }
        self.stands_on(Basis::found(&found));
        if let Some(brought) = brought {
            self.brings(&brought, window, cx);
            let places = places_of(&brought);
            if was_edited {
                self.joins(before.into(), places.len(), cx);
            }
            self.lights(places, cx);
        }
        self.changed(cx);
        true
    }

    fn joins(&mut self, before: Arc<str>, places: usize, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        let after = field.read(cx).text().to_string().into();
        let goes = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(JOINED_STANDS).await;
            this.update(cx, |this, cx| {
                this.news.joined = None;
                cx.notify();
            })
            .ok();
        });
        self.news.joined = Some(Joined {
            before,
            after,
            places,
            _goes: goes,
        });
    }

    pub(super) fn lights(&mut self, places: Vec<Range<usize>>, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        self.news.lit = Some(Lit {
            places,
            since: now(cx),
            text: field.read(cx).text().clone(),
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::FOUND).await;
            this.update(cx, |this, cx| {
                let is_over = |lit: &mut Lit| now(cx) >= lit.since + motion::FOUND;
                if this.news.lit.take_if(is_over).is_some() {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn shows_what_was_joined(&mut self, cx: &mut Context<Self>) {
        let (Some(joined), Some(field)) = (self.news.joined.take(), self.field().cloned()) else {
            return;
        };
        let text = field.read(cx).text().to_string();
        let brought = Spans::between(&joined.before, &joined.after);
        let since = Spans::between(&joined.after, &text);
        let places = places_of(&brought).into_iter();
        let places: Vec<Range<usize>> = places
            .map(|place| since.carry(place.start)..since.carry(place.end))
            .collect();
        if let Some(first) = places.first() {
            shows(&field, first.start, cx);
        }
        self.lights(places, cx);
        cx.notify();
    }

    pub fn takes_back_what_was_joined(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(joined), Some(field)) = (self.news.joined.take(), self.field().cloned()) else {
            return;
        };
        let text = field.read(cx).text().to_string();
        match disk::catch_up(&joined.after, &text, &joined.before) {
            Ok(Some(edits)) => self.brings(&edits, window, cx),
            Ok(None) => {}
            Err(_) => self.news.joined = Some(joined),
        }
        cx.notify();
    }
}
