use std::ops::Range;

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, HighlightStyle, Hsla, Role, SharedString, StrikethroughStyle,
    StyledText, TestSupportExt, Toggled, div,
};

use super::super::page::CodePage;
use super::Hunt;
use super::model::Row;
use super::swap::new_line;
use crate::files::bold;
use crate::theme::layout;
use crate::tokens::{Type, hunt as token, radius, size, space, tree};
use crate::widgets::inline_icon;
use crate::{fill, ids};

fn lit(words: String, places: Vec<Range<usize>>, ground: Hsla, is_struck: bool) -> StyledText {
    let style = HighlightStyle {
        background_color: Some(ground),
        strikethrough: is_struck.then_some(StrikethroughStyle {
            thickness: layout::HAIRLINE,
            color: None,
        }),
        ..HighlightStyle::default()
    };
    let places = places.into_iter().filter(|place| !place.is_empty());
    StyledText::new(words).with_highlights(places.map(|place| (place, style)))
}

fn tick(hunt: &Hunt, at: usize, row: Row, cx: &Context<CodePage>) -> AnyElement {
    let is_chosen = hunt.model.is_chosen(row);
    let edge = match is_chosen {
        true => cx.theme().muted_foreground,
        false => cx.theme().border,
    };
    div()
        .id(ids::hunt_tick(at))
        .role(Role::CheckBox)
        .aria_label(say::code::replace())
        .aria_toggled(match is_chosen {
            true => Toggled::True,
            false => Toggled::False,
        })
        .flex_none()
        .size(size::ICON)
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius::MD)
        .border(layout::HAIRLINE)
        .border_color(edge)
        .when(is_chosen, |tick| tick.child(inline_icon(IconName::Check)))
        .on_click(cx.listener(move |page, _, _, cx| {
            if let Some(hunt) = &mut page.hunt {
                hunt.model.ticks(row);
            }
            cx.stop_propagation();
            cx.notify();
        }))
        .test_support()
        .into_any_element()
}

fn number(line: Option<u32>, cx: &Context<CodePage>) -> Div {
    div()
        .flex_none()
        .w(token::NUMBER)
        .text_right()
        .tabular()
        .type_note()
        .text_color(fill::off(cx))
        .children(line.map(|line| line.to_string()))
}

fn code(words: StyledText, cx: &Context<CodePage>) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .font_family(cx.theme().mono_font_family.clone())
        .type_meta()
        .child(words)
}

fn quiet(words: impl Into<SharedString>, cx: &Context<CodePage>) -> Div {
    div()
        .type_note()
        .text_color(fill::idle(cx))
        .child(words.into())
}

pub(super) fn row(hunt: &Hunt, at: usize, cx: &Context<CodePage>) -> Option<AnyElement> {
    let (row, file) = hunt.model.row(at)?;
    let is_replacing = hunt.model.is_replacing();
    let is_here = hunt.model.at() == Some(at);
    let tick = (is_replacing && !matches!(row, Row::New(..) | Row::More(_)))
        .then(|| tick(hunt, at, row, cx));
    let is_out = is_replacing && !hunt.model.is_chosen(row);
    let line = h_flex()
        .id(ids::hunt_row(at))
        .w_full()
        .h(tree::ROW)
        .px(space::S4)
        .gap(space::S2)
        .rounded(radius::MD)
        .when(is_here, |line| line.bg(fill::selected(cx)))
        .when(!is_here, |line| line.hover(|line| line.bg(fill::hover(cx))))
        .when(is_out, |line| line.text_color(fill::idle(cx)))
        .on_click(cx.listener(move |page, _, _, cx| page.opens_the_row(at, cx)))
        .children(tick);
    let line = match row {
        Row::File(_) => {
            let (folder, name) = file.path.rsplit_once('/').unwrap_or(("", &file.path));
            line.type_body()
                .child(div().flex_none().child(name.to_owned()))
                .child(quiet(folder.to_owned(), cx).flex_1().min_w_0().truncate())
                .child(quiet(file.places().to_string(), cx).flex_none().tabular())
        }
        Row::Line(_, hit) => {
            let hit = file.hits.get(hit)?;
            let words = match is_replacing && !is_out {
                true => lit(hit.shown.clone(), hit.lit.clone(), fill::removed(cx), true),
                false => bold(&hit.shown, hit.lit.iter().cloned()),
            };
            line.child(number(Some(hit.line), cx))
                .child(code(words, cx))
        }
        Row::New(_, hit) => {
            let hit = file.hits.get(hit)?;
            let with = hunt.instead.read(cx).value();
            let search = hunt.search.as_ref()?;
            let (words, places) = new_line(search, hit, &with);
            let words = match is_out {
                true => StyledText::new(""),
                false => lit(words, places, fill::added(cx), false),
            };
            line.child(div().flex_none().size(size::ICON))
                .child(number(None, cx))
                .child(code(words, cx))
        }
        Row::More(_) => line
            .child(number(None, cx))
            .child(quiet(say::code::more_here(file.hidden()), cx)),
    };
    Some(line.test_support().into_any_element())
}
