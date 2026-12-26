use std::sync::Arc;
use std::time::Instant;

use ade_core::Project;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Entity, HighlightStyle, Pixels, Role, SharedString, StyledText, TestSupportExt, Window,
    div,
};

use super::ask::Ask;
use super::leaf::{Columns, Leaf};
use super::stand::{About, Sentences, Stand};
use super::turn::{turned, words};
use crate::cockpit::Cockpit;
use crate::motion::now;
use crate::names::Script;
use crate::tokens::{Type, face, home, mix, size, space};
use crate::words::Words as _;
use crate::{ids, new_session};

pub(super) fn grows(leaf: Leaf) -> Pixels {
    let large = match leaf {
        Leaf::Annotated => size::DISPLAY_LINE,
        Leaf::Plain => home::NARROW_SENTENCE,
    };
    (large - size::HEADLINE).px()
}

struct Part {
    about: About,
    said: String,
    since: Option<Instant>,
}

struct Spoken(Vec<Part>);

impl Spoken {
    fn hears(&mut self, fresh: Sentences, at: Option<Instant>) {
        let was = std::mem::take(&mut self.0);
        let parts = fresh.into_iter().map(|(about, said)| {
            let stands = |part: &&Part| part.about == about && part.said == said;
            let since = match was.iter().find(stands) {
                Some(part) => part.since,
                None => at,
            };
            Part { about, said, since }
        });
        self.0 = parts.collect();
    }
}

fn begun(share: f32) -> f32 {
    home::WORDS_BEGIN + (1.0 - home::WORDS_BEGIN) * share
}

pub(super) fn headline(
    stand: &Stand,
    columns: Columns,
    (asks, steps_back): (&Ask, bool),
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let leaf = columns.leaf;
    let script = match (steps_back, leaf) {
        (true, _) => Script::name(face::TITLE.px()),
        (false, Leaf::Annotated) => Script::title(face::DISPLAY.px()),
        (false, Leaf::Plain) => Script::title(face::HEADING.px()),
    };
    let mut is_new = false;
    let spoken = window.use_keyed_state(ids::HOME_SENTENCE, cx, |_, _| {
        is_new = true;
        Spoken(Vec::new())
    });
    if is_new || !asks.stands_still() {
        let fresh = stand.said(|whole| script.reaches(whole, window, cx) <= columns.text);
        let at = (!is_new).then(|| now(cx));
        spoken.update(cx, |spoken, _| spoken.hears(fresh, at));
    }
    let turned = turned(ids::HOME_HEADLINE, &steps_back, window, cx);
    let whole = begun(words(turned, window, cx));
    let (mut sentence, mut inks) = (String::new(), Vec::new());
    for part in &spoken.read(cx).0 {
        let theme = cx.theme();
        let ink = match part.about {
            About::You => theme.foreground,
            _ => theme.muted_foreground,
        };
        let shown = begun(words(part.since, window, cx)).min(whole);
        let from = sentence.len();
        if from > 0 {
            sentence.push(' ');
        }
        sentence.push_str(&part.said);
        let ink = HighlightStyle {
            color: Some(mix(theme.background, ink, shown)),
            ..HighlightStyle::default()
        };
        inks.push((from..sentence.len(), ink));
    }
    let sentence = SharedString::from(sentence);
    let drawn = StyledText::new(sentence.clone()).with_highlights(inks);
    div()
        .id(ids::HOME_HEADLINE)
        .role(Role::Heading)
        .aria_label(sentence.clone())
        .w_full()
        .relative()
        .top(space::S1 * (1.0 - whole))
        .map(|line| match (steps_back, leaf) {
            (true, _) => line.type_title().font_medium(),
            (false, Leaf::Annotated) => line.type_display(),
            (false, Leaf::Plain) => line.type_heading(),
        })
        .child(drawn.test_text(sentence))
        .test_support()
}

pub(super) fn begin(cockpit: &Entity<Cockpit>, first: Option<Arc<Project>>, cx: &App) -> Button {
    let (launcher, project) = (cockpit.clone(), first.map(|project| project.id));
    Button::new(ids::HOME_NEW_SESSION)
        .label(say::commands::new_session())
        .commit(false, cx)
        .on_click(move |_, window, cx| {
            new_session::open(&launcher, project, window, cx);
        })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn only_the_sentence_that_changed_is_said_anew() {
        let start = Instant::now();
        let later = start + Duration::from_secs(5);
        let said = |you: &str, works: &str| {
            let you = (About::You, you.to_owned());
            vec![you, (About::Working, works.to_owned())]
        };
        let mut spoken = Spoken(Vec::new());
        spoken.hears(said("Two need you.", "Three working."), None);
        let since = |spoken: &Spoken| -> Vec<Option<Instant>> {
            spoken.0.iter().map(|part| part.since).collect()
        };
        assert_eq!(since(&spoken), [None, None], "the first look stands");
        spoken.hears(said("Two need you.", "Four working."), Some(start));
        assert_eq!(since(&spoken), [None, Some(start)]);
        spoken.hears(said("One needs you.", "Four working."), Some(later));
        assert_eq!(since(&spoken), [Some(later), Some(start)]);
        spoken.hears(vec![(About::You, "One needs you.".to_owned())], Some(start));
        assert_eq!(since(&spoken), [Some(later)]);
    }

    #[test]
    fn new_words_are_never_an_empty_place() {
        assert!(begun(0.) > 0.2);
        assert_eq!(begun(1.), 1.);
    }
}
