use std::cell::RefCell;
use std::mem;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use ade_files::{Basis, Meeting, Opened, Spans};
use gpui_kit::component::input::EditorState;
use gpui_kit::{App, AppContext as _, Context, Entity, Window};

use super::bringing::shows;
use super::{Body, Document, Kind};
use crate::editor::bands::{Band, Bands};
use crate::editor::glow::rows_of;
use crate::editor::losing::Losses;
use crate::editor::parting::Parting;
use crate::editor::settle::Site;
use crate::editor::spot::Spot;

struct Side {
    field: Entity<EditorState>,
    bands: Rc<Bands>,
}

pub(super) struct Merge {
    parting: Arc<Parting>,
    ours: Side,
    theirs: Side,
    result: Rc<Bands>,
    shown: Option<usize>,
    weighed: RefCell<Option<Weighed>>,
}

struct Weighed {
    turn: u64,
    losses: Rc<Losses>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    pub at: usize,
    pub places: usize,
    pub settled: usize,
}

impl Side {
    fn of(name: &str, text: &str, window: &mut Window, cx: &mut Context<Document>) -> Self {
        let field = cx.new(|cx| crate::editor::field(name, text.to_owned(), window, cx));
        Self {
            bands: Bands::under(&field, cx),
            field,
        }
    }

    fn lights(
        &self,
        places: impl Iterator<Item = (Range<usize>, bool)>,
        cx: &mut Context<Document>,
    ) {
        lights(&self.bands, &self.field, places, cx);
    }
}

fn lights(
    bands: &Bands,
    field: &Entity<EditorState>,
    places: impl Iterator<Item = (Range<usize>, bool)>,
    cx: &mut Context<Document>,
) {
    let read = field.read(cx);
    let places = places.filter(|(place, _)| !place.is_empty());
    let all = places.map(|(place, is_front)| Band {
        rows: rows_of(read, &place),
        is_front,
    });
    let all = all.collect();
    bands.are(all, field, cx);
}

impl Document {
    pub fn is_of_a_merge(&self) -> bool {
        self.merge.is_some()
    }

    pub(in crate::editor) fn is_whole(&self, cx: &App) -> bool {
        let is_known = self.field().is_some() && !self.looking.is_under_way();
        let is_whole = is_known && !self.saving.is_under_way() && !self.waits_for_a_choice();
        is_whole && !self.has_marks(cx)
    }

    pub(in crate::editor) fn has_marks(&self, cx: &App) -> bool {
        let Some(field) = self.field() else {
            return false;
        };
        let known = self.marks.get().filter(|(turn, _)| *turn == self.turn);
        if let Some((_, has_marks)) = known {
            return has_marks;
        }
        let has_marks = ade_git::has_marks(&field.read(cx).text().to_string());
        self.marks.set(Some((self.turn, has_marks)));
        has_marks
    }

    pub(in crate::editor) fn shows_the_marks(&mut self, cx: &mut Context<Self>) {
        let text = self.field().map(|field| field.read(cx).text().to_string());
        let row = text.and_then(|text| text.lines().position(ade_git::has_marks));
        if let Some(row) = row {
            self.goes_to_a_spot(Spot::line(row + 1), cx);
        }
    }

    pub(super) fn parting(&self) -> Option<&Arc<Parting>> {
        self.merge.as_ref().map(|merge| &merge.parting)
    }

    pub(super) fn comes_nearer_to_a_merge(
        &mut self,
        texts: (&str, &str),
        mine: Opened,
        meeting: Meeting,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.contest.is_with(&mine) {
            return;
        }
        self.looking.keeps_the_cursor |= self.is_edited;
        let edits = match meeting {
            Meeting::Same => Spans::default(),
            Meeting::Theirs(edits) | Meeting::Both(edits) => edits,
            Meeting::Clash(clash) => {
                if let Body::Text(page) = &mut self.body {
                    page.trouble = None;
                }
                self.disputes(mine, &clash, texts.0, cx);
                self.contest.leads_to_a_merge();
                return cx.notify();
            }
        };
        if self.takes_in(texts, mine, edits, window, cx) {
            self.news.forgets_what_was_joined();
            self.looking.asks_again();
        }
        cx.notify();
    }

    pub(super) fn stands_in_the_merge(&mut self, on: Option<Basis>, cx: &mut Context<Self>) {
        let (Some(on), Some(page)) = (on, self.page()) else {
            return;
        };
        if on.stamp.same_text(&page.basis.stamp) {
            return;
        }
        let begins = *on.text != *page.basis.text;
        self.stands_on(on);
        if begins {
            self.contest.closes();
            self.changed(cx);
        }
    }

    pub fn merges_with(&self) -> Option<&str> {
        self.merge.as_ref().map(|merge| &*merge.parting.name)
    }

    pub fn sides(&self) -> Option<[&Entity<EditorState>; 2]> {
        let merge = self.merge.as_ref()?;
        Some([&merge.ours.field, &merge.theirs.field])
    }

    pub fn stage(&self) -> Option<Stage> {
        let merge = self.merge.as_ref()?;
        let (kind, sites) = self.sites()?;
        let site = sites.get(self.contest.at).filter(|_| kind == Kind::Clash)?;
        let places = merge.parting.places.len().max(sites.len());
        Some(Stage {
            at: merge.parting.at(site).unwrap_or(self.contest.at),
            settled: places - sites.len(),
            places,
        })
    }

    pub fn stands_at(&self) -> usize {
        self.contest.at
    }

    pub(super) fn begins_at_the_first_place(&mut self, cx: &mut Context<Self>) {
        let stays = mem::take(&mut self.looking.keeps_the_cursor);
        let first = self.site_place(0);
        let first = first.filter(|_| self.is_of_a_merge() && !stays);
        if let (Some(first), Some(field)) = (first, self.field().cloned()) {
            field.update(cx, |field, cx| {
                field.set_selected_range(first.start..first.start, cx);
            });
            self.going.shows = Some(first.start);
        }
    }

    pub fn has_nothing_here(&self) -> Option<[bool; 2]> {
        let merge = self.merge.as_ref()?;
        let place = merge.parting.places.get(self.stage()?.at)?;
        Some([place.ours.is_empty(), place.theirs.is_empty()])
    }

    pub fn losses(&self, cx: &App) -> Option<Rc<Losses>> {
        let merge = self.merge.as_ref()?;
        let (_, sites) = self.sites().filter(|(kind, _)| *kind == Kind::Clash)?;
        let mut weighed = merge.weighed.borrow_mut();
        let known = weighed
            .as_ref()
            .filter(|known| known.turn == self.turn && known.losses.places.len() == sites.len());
        if let Some(known) = known {
            return Some(Rc::clone(&known.losses));
        }
        let text = self.field()?.read(cx).text().to_string();
        let mine = |site: &Site| text.get(site.place.clone()).unwrap_or_default();
        let places = sites.iter().map(|site| (mine(site), &*site.other));
        let losses = Rc::new(Losses::of(places));
        *weighed = Some(Weighed {
            turn: self.turn,
            losses: Rc::clone(&losses),
        });
        Some(losses)
    }

    pub fn is_touched_here(&self) -> bool {
        let site = self
            .sites()
            .and_then(|(_, sites)| sites.get(self.contest.at));
        site.is_some_and(|site| site.is_touched)
    }

    pub(super) fn is_as_the_merge_left_it(&self, text: &str) -> bool {
        let merge = self.merge.as_ref();
        merge.is_some_and(|merge| *merge.parting.ours == *text)
    }

    pub(super) fn parts(
        &mut self,
        parting: Option<Arc<Parting>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let known = self.merge.as_ref().map(|merge| &merge.parting);
        if known == parting.as_ref() {
            return;
        }
        if parting.is_none() {
            return self.merges_no_more(cx);
        }
        let name = self.path.to_string_lossy().into_owned();
        let field = self.field().cloned();
        self.merge = parting.zip(field).map(|(parting, field)| Merge {
            ours: Side::of(&name, &parting.ours, window, cx),
            theirs: Side::of(&name, &parting.theirs, window, cx),
            result: Bands::under(&field, cx),
            shown: None,
            weighed: RefCell::default(),
            parting,
        });
    }

    pub fn merges_no_more(&mut self, cx: &mut Context<Self>) {
        let merge = self.merge.take();
        if let (Some(merge), Some(field)) = (merge, self.field().cloned()) {
            merge.result.are(Vec::new(), &field, cx);
            cx.notify();
        }
    }

    fn follows_the_cursor(&mut self, cx: &Context<Self>) {
        let cursor = self.field().map(|field| field.read(cx).cursor());
        let cursor = cursor.filter(|_| self.is_of_a_merge());
        if let Some(at) = cursor.and_then(|cursor| self.site_at_the_cursor(cursor)) {
            self.contest.at = at;
        }
    }

    pub(in crate::editor) fn lays_out_the_sides(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.follows_the_cursor(cx);
        let at = self.stage().map(|stage| stage.at);
        let left: Vec<(Range<usize>, bool)> = match self.sites() {
            Some((Kind::Clash, sites)) => {
                let all = sites.iter().enumerate();
                all.map(|(place, site)| (site.place.clone(), place == self.contest.at))
                    .collect()
            }
            _ => Vec::new(),
        };
        let (Some(merge), Some(field)) = (&mut self.merge, self.body.field().cloned()) else {
            return;
        };
        lights(&merge.result, &field, left.into_iter(), cx);
        let places = merge.parting.places.iter().enumerate();
        let ours = places
            .clone()
            .map(|(place, pair)| (pair.ours.clone(), Some(place) == at));
        let theirs = places.map(|(place, pair)| (pair.theirs.clone(), Some(place) == at));
        merge.ours.lights(ours, cx);
        merge.theirs.lights(theirs, cx);
        let Some(pair) = at.and_then(|at| merge.parting.places.get(at)) else {
            return;
        };
        if merge.shown == at {
            return;
        }
        let is_laid_out = |side: &Side| side.field.read(cx).line_height().is_some();
        if !is_laid_out(&merge.ours) || !is_laid_out(&merge.theirs) {
            return cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        merge.shown = at;
        shows(&merge.ours.field, pair.ours.start, cx);
        shows(&merge.theirs.field, pair.theirs.start, cx);
    }
}
