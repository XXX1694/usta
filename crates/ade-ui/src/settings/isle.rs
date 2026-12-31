use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Role, TestSupportExt, div};

use super::chapters::Chapter;
use super::index::Place;
use super::line::{Line, Sought};
use crate::page;
use crate::surface::{Joint, beneath_an_island};
use crate::tokens::{Type, isle, size, space};

enum Held {
    Lines(Vec<Line>),
    Whole(String, AnyElement),
}

pub(super) struct Isle {
    pub(super) chapter: Chapter,
    held: Held,
}

impl Isle {
    pub(super) fn of(chapter: Chapter, lines: impl IntoIterator<Item = Line>) -> Self {
        Self {
            chapter,
            held: Held::Lines(lines.into_iter().collect()),
        }
    }

    pub(super) fn whole(chapter: Chapter, said: String, body: impl IntoElement) -> Self {
        Self {
            chapter,
            held: Held::Whole(said, body.into_any_element()),
        }
    }

    pub(super) fn narrowed(self, sought: &Sought) -> Option<(Chapter, AnyElement)> {
        let Self { chapter, held } = self;
        let is_named = sought.fits(&chapter.title().to_lowercase());
        let all = Sought::default();
        let sought = if is_named { &all } else { sought };
        let body = match held {
            Held::Lines(lines) => {
                let kept = sought.lines(lines);
                (!kept.is_empty()).then(|| page::listed(kept).into_any_element())
            }
            Held::Whole(said, body) => sought.fits(&said).then_some(body),
        };
        body.map(|body| (chapter, body))
    }
}

pub(super) fn sheet(cx: &App) -> Div {
    div()
        .relative()
        .w_full()
        .child(beneath_an_island(Joint::Alone, cx))
}

pub(super) fn drawn(chapter: Chapter, place: &Place, body: AnyElement, cx: &App) -> AnyElement {
    let title = div()
        .id(place.heading())
        .type_note()
        .line_height(size::META_LINE)
        .text_color(cx.theme().muted_foreground)
        .role(Role::Heading)
        .aria_label(chapter.title())
        .child(chapter.title());
    let within = v_flex()
        .relative()
        .w_full()
        .px(isle::ASIDE)
        .pt(isle::OVER)
        .pb(isle::UNDER)
        .gap(space::S1)
        .child(title)
        .child(body);
    sheet(cx)
        .id(chapter.island())
        .anchor_scroll(Some(place.anchor().clone()))
        .child(div().absolute().size_0().track_focus(place.focus()))
        .child(place.notes_where_it_stands())
        .child(within)
        .test_support()
        .into_any_element()
}
