use std::ops::Range;
use std::rc::Rc;

use ade_core::SessionId;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{App, ElementId, Entity, SharedString, WeakEntity, Window};

use crate::ids;

const ENDS_A_SENTENCE: [char; 5] = ['.', ',', '!', '?', '…'];

type Reads = Rc<dyn Fn(&App) -> Option<String>>;
type Stands = Rc<dyn Fn(&App) -> Range<usize>>;
type Swaps = Rc<dyn Fn(Range<usize>, &str, &mut Window, &mut App)>;
type Focuses = Rc<dyn Fn(&mut Window, &mut App)>;
pub(crate) type Stays = Rc<dyn Fn(&App) -> bool>;

#[derive(Clone)]
pub(crate) struct Page {
    reads: Reads,
    stands: Option<Stands>,
    swaps: Swaps,
    focuses: Option<Focuses>,
}

#[derive(Clone)]
pub(crate) struct Spot {
    place: ElementId,
    page: Page,
    stays: Option<Stays>,
    is_sought: bool,
    is_the_composer: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Mic,
    Mark,
    Strip,
    Cancel,
}

impl Part {
    fn of_the_composer(self) -> &'static str {
        match self {
            Part::Mic => ids::COMPOSER_MIC,
            Part::Mark => ids::COMPOSER_MIC_MARK,
            Part::Strip => ids::COMPOSER_VOICE,
            Part::Cancel => ids::COMPOSER_VOICE_CANCEL,
        }
    }
}

pub(crate) fn while_it_is(is_here: impl Fn(&App) -> bool + 'static) -> Stays {
    Rc::new(is_here)
}

macro_rules! page_of_a_field {
    ($name:ident, $field:ty) => {
        pub(crate) fn $name(field: &Entity<$field>) -> Page {
            let field = field.downgrade();
            let (stood, swapped, focused) = (field.clone(), field.clone(), field.clone());
            Page {
                reads: Rc::new(move |cx| text_of(&field, cx, |it| (it.is_editable(), it.value()))),
                stands: Some(Rc::new(move |cx| {
                    let stands = stood.read_with(cx, |field, _| field.selected_range());
                    stands.unwrap_or_default()
                })),
                swaps: Rc::new(move |range, words, window, cx| {
                    let swaps = swapped.update(cx, |field, cx| {
                        let stood = field.selected_range();
                        field.set_selected_range(range.clone(), cx);
                        field.replace(words.to_owned(), window, cx);
                        if let Some(back) = goes_back(&stood, &range, words.len()) {
                            field.set_selected_range(back, cx);
                        }
                    });
                    swaps.ok();
                }),
                focuses: Some(Rc::new(move |window, cx| {
                    focused.update(cx, |field, cx| field.focus(window, cx)).ok();
                })),
            }
        }
    };
}

page_of_a_field!(page_of_a_line, InputState);
page_of_a_field!(page_of_a_text, TextareaState);

fn text_of<T: 'static>(
    field: &WeakEntity<T>,
    cx: &App,
    reads: impl Fn(&T) -> (bool, SharedString),
) -> Option<String> {
    let (is_free, text) = field.read_with(cx, |field, _| reads(field)).ok()?;
    is_free.then(|| text.to_string())
}

fn goes_back(stood: &Range<usize>, words: &Range<usize>, now: usize) -> Option<Range<usize>> {
    let is_at_the_start = !words.is_empty() && stood.end == words.start;
    if stood.end < words.start || is_at_the_start {
        return Some(stood.clone());
    }
    let is_after = stood.start > words.end;
    let moved = |at: usize| at - words.len() + now;
    is_after.then(|| moved(stood.start)..moved(stood.end))
}

impl Page {
    pub(crate) fn new(
        reads: impl Fn(&App) -> Option<String> + 'static,
        swaps: impl Fn(Range<usize>, &str, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            reads: Rc::new(reads),
            stands: None,
            swaps: Rc::new(swaps),
            focuses: None,
        }
    }

    pub(crate) fn unless(self, elsewhere: impl Fn(&App) -> bool + 'static, kept: Page) -> Self {
        let elsewhere = Rc::new(elsewhere);
        let (reads, stands, swaps) = (elsewhere.clone(), elsewhere.clone(), elsewhere);
        let (here, there) = (self.clone(), kept);
        let (stands_here, swaps_here) = (self.clone(), self.clone());
        let swaps_there = there.clone();
        Self {
            reads: Rc::new(move |cx| match reads(cx) {
                true => (there.reads)(cx),
                false => (here.reads)(cx),
            }),
            stands: Some(Rc::new(move |cx| match (stands(cx), &stands_here.stands) {
                (false, Some(stands)) => stands(cx),
                _ => usize::MAX..usize::MAX,
            })),
            swaps: Rc::new(move |range, words, window, cx| match swaps(cx) {
                true => (swaps_there.swaps)(range, words, window, cx),
                false => (swaps_here.swaps)(range, words, window, cx),
            }),
            focuses: self.focuses,
        }
    }
}

impl Spot {
    pub(crate) fn of(place: impl Into<ElementId>, page: Page) -> Self {
        Self {
            place: place.into(),
            page,
            stays: None,
            is_sought: false,
            is_the_composer: false,
        }
    }

    pub(crate) fn line(place: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self::of(place, page_of_a_line(state))
    }

    pub(crate) fn text(place: impl Into<ElementId>, state: &Entity<TextareaState>) -> Self {
        Self::of(place, page_of_a_text(state))
    }

    pub(crate) fn of_a_session(session: SessionId, page: Page) -> Self {
        let place = SharedString::from(format!("{}-{session}", ids::COMPOSER));
        Self {
            is_the_composer: true,
            ..Self::of(place, page)
        }
    }

    pub(crate) fn sought(mut self) -> Self {
        self.is_sought = true;
        self
    }

    pub(crate) fn staying(mut self, stays: Stays) -> Self {
        self.stays = Some(stays);
        self
    }

    pub(super) fn place(&self) -> &ElementId {
        &self.place
    }

    pub(super) fn is_the_composer(&self) -> bool {
        self.is_the_composer
    }

    pub(super) fn part(&self, part: Part) -> ElementId {
        match self.is_the_composer {
            true => part.of_the_composer().into(),
            false => ids::voice_part(&self.place, part.of_the_composer()),
        }
    }

    pub(super) fn reads(&self, cx: &App) -> Option<String> {
        let is_here = self.stays.as_ref().is_none_or(|stays| stays(cx));
        is_here.then(|| (self.page.reads)(cx)).flatten()
    }

    pub(super) fn stands(&self, text: &str, cx: &App) -> Range<usize> {
        let stands = self.page.stands.as_ref().map(|stands| stands(cx));
        stands.unwrap_or(text.len()..text.len())
    }

    pub(super) fn swaps(&self, at: Range<usize>, words: &str, window: &mut Window, cx: &mut App) {
        (self.page.swaps)(at, words, window, cx);
    }

    pub(super) fn focuses(&self, window: &mut Window, cx: &mut App) {
        if let Some(focuses) = &self.page.focuses {
            focuses(window, cx);
        }
    }

    pub(super) fn as_it_wants<'h>(&self, heard: &'h str) -> &'h str {
        match self.is_sought {
            true => without_the_end_of_a_sentence(heard.trim()),
            false => heard.trim(),
        }
    }
}

fn without_the_end_of_a_sentence(heard: &str) -> &str {
    heard.trim_end_matches(ENDS_A_SENTENCE).trim_end()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_hears_no_end_of_a_sentence() {
        assert_eq!(without_the_end_of_a_sentence("Настройки."), "Настройки");
        assert_eq!(without_the_end_of_a_sentence("cart.rs"), "cart.rs");
    }

    #[test]
    fn a_cursor_elsewhere_stays_where_the_person_put_it() {
        assert_eq!(goes_back(&(2..2), &(4..8), 9), Some(2..2));
        assert_eq!(goes_back(&(12..13), &(4..8), 9), Some(17..18));
        assert_eq!(goes_back(&(4..4), &(4..8), 9), Some(4..4));
        assert_eq!(goes_back(&(8..8), &(4..8), 9), None);
        assert_eq!(goes_back(&(4..4), &(4..4), 9), None);
    }
}
