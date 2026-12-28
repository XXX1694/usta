use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Hsla, Stateful, Window, div};

use crate::fill;
use crate::look::{ActiveLook as _, Material};
use crate::motion::hover_fill;
use crate::tokens::{island, radius, size, space, toc};

pub fn island(material: Material, cx: &App) -> Div {
    let glass = &cx.look().glass;
    let sheet = div()
        .bg(glass.of(material))
        .border_1()
        .border_color(glass.hair)
        .rounded(radius::PANE);
    match material {
        Material::Overlay => sheet.shadow(island::over_shadow(glass.shadow)),
        Material::Chrome | Material::Card | Material::Pane => sheet,
    }
}

pub trait Foot: Styled + Sized {
    fn at_the_foot(self) -> Self {
        self.rounded_b(radius::PANE)
    }
}

impl<T: Styled> Foot for T {}

pub fn rimmed(material: Material, inside: impl IntoElement, cx: &App) -> Div {
    let glass = &cx.look().glass;
    let rim = div()
        .absolute()
        .inset_0()
        .border_1()
        .border_color(glass.hair)
        .rounded(radius::PANE);
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(glass.of(material))
        .rounded(radius::PANE)
        .child(inside)
        .child(rim)
}

pub trait Card: Styled + Sized {
    fn card(self, cx: &App) -> Self {
        self.p(space::CARD)
            .rounded(radius::LG)
            .border_1()
            .border_color(fill::card(cx))
            .bg(fill::card(cx))
    }

    fn slip(self, cx: &App) -> Self {
        self.bg(fill::card(cx)).rounded(radius::LG)
    }
}

impl<T: Styled> Card for T {}

pub fn row_frame() -> Div {
    h_flex()
        .h(size::ROW)
        .px(space::S3)
        .gap(space::S2)
        .rounded(radius::MD)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plates {
    pub hover: Hsla,
    pub chosen: Hsla,
    pub pressed: Hsla,
}

impl Plates {
    pub fn of_a_page(cx: &App) -> Self {
        Self {
            hover: fill::hover(cx).opacity(toc::HOVERED),
            chosen: fill::hover(cx),
            pressed: fill::pressed(cx),
        }
    }

    pub fn of_chrome(cx: &App) -> Self {
        let glass = &cx.look().glass;
        Self {
            hover: glass.plate,
            chosen: glass.plate_lit,
            pressed: glass.plate_down,
        }
    }

    pub fn beneath(self, cx: &App) -> Self {
        let glass = &cx.look().glass;
        let solid = |plate: Hsla| glass.beneath(plate, Material::Chrome);
        Self {
            hover: solid(self.hover),
            chosen: solid(self.chosen),
            pressed: solid(self.pressed),
        }
    }
}

pub fn list_row(
    id: impl Into<ElementId>,
    selected: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    pointed_row(id, selected, |_, _| (), window, cx)
}

pub fn pointed_row(
    id: impl Into<ElementId>,
    selected: bool,
    pointed: impl Fn(bool, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    plated_row(Plates::of_a_page(cx), id, selected, pointed, window, cx)
}

pub fn chrome_row(
    id: impl Into<ElementId>,
    selected: bool,
    pointed: impl Fn(bool, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    plated_row(Plates::of_chrome(cx), id, selected, pointed, window, cx)
}

fn plated_row(
    plates: Plates,
    id: impl Into<ElementId>,
    selected: bool,
    pointed: impl Fn(bool, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let (shown, track) = hover_fill(&id, plates.hover, window, cx);
    let pressed = plates.pressed;
    row_frame()
        .id(id)
        .cursor_pointer()
        .bg(if selected { plates.chosen } else { shown })
        .active(move |row| row.bg(pressed))
        .on_hover(move |on, window, cx| {
            track(on, window, cx);
            pointed(*on, cx);
        })
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;
    use crate::look;

    #[gpui_kit::test]
    fn an_island_on_the_field_is_flat_and_only_what_covers_others_casts_a_shadow(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            for worn in look::ready() {
                look::wear(worn, false, cx);
                let glass = cx.look().glass;
                for material in [Material::Chrome, Material::Card, Material::Pane] {
                    for mut sheet in [island(material, cx), rimmed(material, div(), cx)] {
                        let style = sheet.style();
                        assert!(style.box_shadow.is_none(), "{material:?} casts a shadow");
                        let fill = style.background.clone().and_then(|fill| fill.color());
                        let fill = fill.and_then(|fill| fill.as_solid());
                        assert_eq!(fill, Some(glass.of(material)), "{material:?}");
                    }
                }
                let mut over = island(Material::Overlay, cx);
                let shadows = over.style().box_shadow.clone().unwrap_or_default();
                assert_eq!(shadows.len(), 1);
                assert!(!shadows[0].inset && shadows[0].color == glass.shadow);
                assert_eq!(glass.of(Material::Overlay).a, 1.0);
            }
        });
    }
}
