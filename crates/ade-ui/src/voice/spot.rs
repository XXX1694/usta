use std::rc::Rc;

use ade_core::SessionId;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{App, ElementId, Entity, SharedString, WeakEntity, Window};

use crate::ids;

const ENDS_A_SENTENCE: [char; 5] = ['.', ',', '!', '?', '…'];

type Puts = Rc<dyn Fn(&str, &mut Window, &mut App)>;
pub(crate) type Stays = Rc<dyn Fn(&str, &mut App) -> bool>;

#[derive(Clone)]
enum Goes {
    Line(WeakEntity<InputState>),
    Text(WeakEntity<TextareaState>),
    Own(Puts),
}

#[derive(Clone)]
pub(crate) struct Spot {
    place: ElementId,
    goes: Goes,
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
    Rc::new(move |_, cx| is_here(cx))
}

pub(crate) fn joined(before: &str, heard: &str) -> String {
    let is_apart = before.is_empty() || before.ends_with(char::is_whitespace);
    match is_apart {
        true => format!("{before}{heard}"),
        false => format!("{before} {heard}"),
    }
}

fn at_the_cursor(value: &str, stands: std::ops::Range<usize>, heard: &str) -> String {
    let before = value.get(..stands.start).unwrap_or(value);
    let after = value.get(stands.end..).unwrap_or_default();
    let is_apart = before.is_empty() || before.ends_with(char::is_whitespace);
    let first = if is_apart { "" } else { " " };
    let last = if after.starts_with(char::is_alphanumeric) {
        " "
    } else {
        ""
    };
    format!("{first}{heard}{last}")
}

fn without_the_end_of_a_sentence(heard: &str) -> &str {
    heard.trim_end_matches(ENDS_A_SENTENCE).trim_end()
}

impl Spot {
    fn of(place: impl Into<ElementId>, goes: Goes) -> Self {
        Self {
            place: place.into(),
            goes,
            stays: None,
            is_sought: false,
            is_the_composer: false,
        }
    }

    pub(crate) fn line(place: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self::of(place, Goes::Line(state.downgrade()))
    }

    pub(crate) fn text(place: impl Into<ElementId>, state: &Entity<TextareaState>) -> Self {
        Self::of(place, Goes::Text(state.downgrade()))
    }

    pub(crate) fn own(
        place: impl Into<ElementId>,
        puts: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::of(place, Goes::Own(Rc::new(puts)))
    }

    pub(crate) fn of_a_session(
        session: SessionId,
        puts: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        let place = SharedString::from(format!("{}-{session}", ids::COMPOSER));
        Self {
            is_the_composer: true,
            ..Self::own(place, puts)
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

    pub(super) fn takes(&self, heard: &str, window: &mut Window, cx: &mut App) {
        let heard = heard.trim();
        let heard = match self.is_sought {
            true => without_the_end_of_a_sentence(heard),
            false => heard,
        };
        if heard.is_empty() {
            return;
        }
        if self.stays.as_ref().is_some_and(|stays| !stays(heard, cx)) {
            tracing::debug!("the field belongs to something else now");
            return;
        }
        let gone = match &self.goes {
            Goes::Own(puts) => {
                puts(heard, window, cx);
                Ok(())
            }
            Goes::Line(state) => state.update(cx, |state, cx| {
                if !state.is_editable() {
                    return;
                }
                let words = at_the_cursor(&state.value(), state.selected_range(), heard);
                state.replace(words, window, cx);
            }),
            Goes::Text(state) => state.update(cx, |state, cx| {
                if !state.is_editable() {
                    return;
                }
                let words = at_the_cursor(&state.value(), state.selected_range(), heard);
                state.replace(words, window, cx);
            }),
        };
        if gone.is_err() {
            tracing::debug!("the field was closed before its words came");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_heard_stands_apart_from_the_words_beside_it() {
        assert_eq!(at_the_cursor("", 0..0, "привет"), "привет");
        assert_eq!(at_the_cursor("add ", 4..4, "coupons"), "coupons");
        assert_eq!(at_the_cursor("add", 3..3, "coupons"), " coupons");
        assert_eq!(at_the_cursor("add now", 4..4, "coupons"), "coupons ");
        assert_eq!(at_the_cursor("add, now", 3..3, "it"), " it");
        assert_eq!(joined("one", "two"), "one two");
    }

    #[test]
    fn a_search_hears_no_end_of_a_sentence() {
        assert_eq!(without_the_end_of_a_sentence("Настройки."), "Настройки");
        assert_eq!(without_the_end_of_a_sentence("cart.rs"), "cart.rs");
    }
}
