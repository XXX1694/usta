use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::component::input::EditorState;
use gpui_kit::{AppContext as _, Context, Entity, Window};

use super::bringing::shows;
use super::{Document, Kind};
use crate::editor::bands::{Band, Bands};
use crate::editor::glow::rows_of;
use crate::editor::parting::Parting;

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
        let first = self.site_place(0).filter(|_| self.is_of_a_merge());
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
