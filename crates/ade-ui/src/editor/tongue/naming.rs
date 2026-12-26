use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{EditorState, Input};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Context, Div, Entity, KeyDownEvent, TestSupportExt, Window,
    canvas, div, point, size,
};

use super::rename::{Renaming, Stands};
use crate::editor::page::CodePage;
use crate::editor::page::sweeping::Sweep;
use crate::theme::layout;
use crate::tokens::{Type, offers as token, radius, space, tree};
use crate::words::Words as _;
use crate::{fill, ids};

const SEEN: usize = 8;
const AHEAD: usize = 6;

fn on_a_key(
    page: &mut CodePage,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<CodePage>,
) {
    if event.keystroke.key == "escape" {
        cx.stop_propagation();
        page.renames_no_more(window, cx);
    }
}

fn line(sweep: &Sweep, cx: &App) -> Div {
    let name = sweep.path.file_name().unwrap_or(sweep.path.as_os_str());
    h_flex()
        .h(tree::ROW)
        .px(space::S2)
        .gap(space::S3)
        .type_meta()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(name.to_string_lossy().into_owned()),
        )
        .child(
            div()
                .flex_none()
                .text_color(fill::idle(cx))
                .child(sweep.places.to_string()),
        )
}

fn shown(sweeps: &[Sweep], cx: &Context<CodePage>) -> Div {
    let places = sweeps.iter().map(|sweep| sweep.places).sum();
    let places = say::code::so_many_places(places);
    let quiet = |words: String| {
        div()
            .px(space::S2)
            .type_note()
            .text_color(fill::idle(cx))
            .child(words)
    };
    let more = sweeps.len().saturating_sub(SEEN);
    v_flex()
        .gap(space::S1)
        .child(quiet(say::code::in_so_many_files(sweeps.len(), places)))
        .children(sweeps.iter().take(SEEN).map(|sweep| line(sweep, cx)))
        .when(more > 0, |all| {
            all.child(quiet(say::code::more_files(more)))
        })
        .child(
            h_flex().p(space::S1).child(
                Button::new(ids::CODE_RENAME)
                    .label(say::code::rename_in_files(sweeps.len()))
                    .offered(cx.theme().foreground, cx)
                    .on_click(cx.listener(|page, _, window, cx| {
                        page.goes_on_renaming(window, cx);
                    })),
            ),
        )
}

pub(in crate::editor) fn naming(
    renaming: &Renaming,
    field: &Entity<EditorState>,
    cx: &Context<CodePage>,
) -> AnyElement {
    let below = match &renaming.stands {
        Stands::Naming | Stands::Asking => None,
        Stands::Shown(sweeps) => Some(shown(sweeps, cx)),
        Stands::Refused(words) => Some(
            div()
                .px(space::S2)
                .pb(space::S1)
                .type_note()
                .text_color(cx.theme().danger)
                .child(words.clone()),
        ),
    };
    let least = match below {
        Some(_) => token::NAME,
        None => token::LEAST,
    };
    let letters = renaming.field.read(cx).value().chars().count();
    let wide = token::CODE_LETTER * (letters + AHEAD) as f32;
    let is_alone = below.is_none();
    let card = v_flex()
        .id(ids::CODE_NAMING)
        .w(wide.clamp(least, token::WIDTH))
        .bg(cx.theme().popover)
        .border(layout::HAIRLINE)
        .border_color(cx.theme().border)
        .rounded(radius::LG)
        .block_mouse_except_scroll()
        .on_key_down(cx.listener(on_a_key))
        .child(
            div()
                .font_family(cx.theme().mono_font_family.clone())
                .child(
                    Input::new(&renaming.field)
                        .appearance(false)
                        .small()
                        .aria_label(say::code::new_name()),
                ),
        )
        .children(below)
        .test_support()
        .into_any_element();
    let (field, start) = (field.clone(), renaming.place.start);
    canvas(
        move |bounds, window: &mut Window, cx: &mut App| {
            let word = field.read(cx).range_to_bounds(&(start..start))?;
            let mut card = card;
            let room = size(AvailableSpace::MinContent, AvailableSpace::MinContent);
            let wanted = card.layout_as_root(room, window, cx);
            let lift = match is_alone {
                true => (wanted.height - word.size.height) / 2.,
                false => space::S1 / 2.,
            };
            let inset = space::S2 + layout::HAIRLINE;
            let left = (word.left() - inset).min(bounds.right() - wanted.width);
            let top = (word.top() - lift).min(bounds.bottom() - wanted.height);
            let origin = point(left.max(bounds.left()), top.max(bounds.top()));
            card.prepaint_at(origin, window, cx);
            Some(card)
        },
        |_, card, window, cx| {
            if let Some(mut card) = card {
                card.paint(window, cx);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
    .into_any_element()
}
