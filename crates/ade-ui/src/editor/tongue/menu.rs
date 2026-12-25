use gpui_kit::component::input::EditorState;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Entity, MouseButton, Pixels, Role, SharedString,
    TestSupportExt, Window, canvas, div, point, size,
};

use super::Offering;
use crate::editor::page::CodePage;
use crate::files::bold;
use crate::theme::layout;
use crate::tokens::{Type, offers as token, radius, space, tree};
use crate::{fill, ids};

const SEEN: usize = 8;

fn window_of(at: usize, all: usize) -> std::ops::Range<usize> {
    let first = (at + 1).saturating_sub(SEEN).min(all.saturating_sub(SEEN));
    first..(first + SEEN).min(all)
}

fn row(offering: &Offering, place: usize, cx: &Context<CodePage>) -> AnyElement {
    let chosen = &offering.chosen[place];
    let offer = &offering.offers.all[chosen.at];
    let is_here = place == offering.at;
    let ground = is_here.then(|| fill::selected(cx));
    let detail = offer.detail.clone().map(|detail| {
        div()
            .flex_shrink_1()
            .min_w_0()
            .max_w(token::DETAIL)
            .truncate()
            .text_color(fill::idle(cx))
            .child(SharedString::from(detail))
    });
    h_flex()
        .id(ids::code_offer(place))
        .role(Role::ListBoxOption)
        .aria_label(offer.label.clone())
        .aria_selected(is_here)
        .flex_none()
        .h(tree::ROW)
        .px(space::S2)
        .gap(space::S3)
        .rounded(radius::MD)
        .type_meta()
        .when_some(ground, |row, ground| row.bg(ground))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(cx.theme().mono_font_family.clone())
                .child(bold(&offer.label, chosen.letters.iter().cloned())),
        )
        .children(detail)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |page, _, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
                if let Some(offering) = &mut page.offering {
                    offering.at = place;
                }
                page.takes_the_offer(window, cx);
            }),
        )
        .test_support()
        .into_any_element()
}

fn place(
    field: &EditorState,
    start: usize,
    height: Pixels,
    within: Bounds<Pixels>,
) -> Option<Bounds<Pixels>> {
    let word = field.range_to_bounds(&(start..start))?;
    let width = token::WIDTH.min(within.size.width);
    let left = word.left().min(within.right() - width).max(within.left());
    let fits_below = word.bottom() + height <= within.bottom();
    let top = match fits_below {
        true => word.bottom(),
        false => (word.top() - height).max(within.top()),
    };
    Some(Bounds::new(point(left, top), size(width, height)))
}

pub(in crate::editor) fn menu(
    offering: &Offering,
    field: &Entity<EditorState>,
    cx: &Context<CodePage>,
) -> AnyElement {
    let seen = window_of(offering.at, offering.chosen.len());
    let height = tree::ROW.px() * seen.len() as f32 + space::S1 * 2.;
    let rows = seen.map(|place| row(offering, place, cx));
    let menu = v_flex()
        .id(ids::CODE_OFFERS)
        .role(Role::ListBox)
        .size_full()
        .p(space::S1)
        .bg(cx.theme().popover)
        .border(layout::HAIRLINE)
        .border_color(cx.theme().border)
        .rounded(radius::LG)
        .block_mouse_except_scroll()
        .children(rows)
        .test_support()
        .into_any_element();
    let (field, start) = (field.clone(), offering.start);
    canvas(
        move |bounds, window: &mut Window, cx: &mut App| {
            let place = place(field.read(cx), start, height, bounds)?;
            let mut menu = menu;
            menu.prepaint_as_root(place.origin, place.size.map(Into::into), window, cx);
            Some(menu)
        },
        |_, menu, window, cx| {
            if let Some(mut menu) = menu {
                menu.paint(window, cx);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_row_is_always_among_the_seen() {
        assert_eq!(window_of(0, 3), 0..3);
        assert_eq!(window_of(7, 40), 0..8);
        assert_eq!(window_of(8, 40), 1..9);
        assert_eq!(window_of(39, 40), 32..40);
        assert_eq!(window_of(0, 0), 0..0);
    }
}
