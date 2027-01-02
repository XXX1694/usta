use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Hsla, Pixels, Stateful, Window, div};

use crate::look::{ActiveLook as _, Material};
use crate::motion::hover_fill;
use crate::tokens::{island, radius, size, space, toc};
use crate::{desk, fill};

pub fn island(material: Material, cx: &App) -> Div {
    let glass = &cx.look().glass;
    let sheet = div()
        .bg(glass.of(material))
        .border_1()
        .border_color(glass.hair)
        .rounded(radius::PANE);
    match material {
        Material::Overlay => sheet.shadow(island::over_shadow(glass.shadow)).occlude(),
        Material::Chrome | Material::Card | Material::Pane => sheet,
    }
}

pub fn is_lit(cx: &App) -> bool {
    let desk = desk::of(cx);
    desk.shows_through() && !desk.eyes.more_contrast
}

pub fn beneath_what_waits(
    id: impl Into<ElementId>,
    round: Pixels,
    lined: bool,
    cx: &App,
) -> Stateful<Div> {
    let glass = &cx.look().glass;
    let beneath = div().id(id.into()).absolute().inset_0().rounded(round);
    match (is_lit(cx), lined) {
        (true, _) => beneath.bg(glass.card_lit),
        (false, false) => beneath.bg(glass.card),
        (false, true) => beneath
            .bg(glass.card)
            .border_1()
            .border_color(fill::waiting(cx)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    Alone,
    Top,
    Middle,
    Bottom,
}

impl Joint {
    pub fn at(place: usize, of: usize) -> Self {
        match (place == 0, place + 1 >= of) {
            (true, true) => Joint::Alone,
            (true, false) => Joint::Top,
            (false, false) => Joint::Middle,
            (false, true) => Joint::Bottom,
        }
    }

    pub fn ends(self) -> bool {
        matches!(self, Joint::Alone | Joint::Bottom)
    }
}

pub fn beneath_an_island(joint: Joint, cx: &App) -> Div {
    let glass = &cx.look().glass;
    let sheet = div()
        .absolute()
        .inset_0()
        .bg(glass.card)
        .border_color(glass.hair);
    match joint {
        Joint::Alone => sheet.rounded(radius::XL).border_1(),
        Joint::Top => sheet.rounded_t(radius::XL).border_x_1().border_t_1(),
        Joint::Middle => sheet.border_x_1(),
        Joint::Bottom => sheet.rounded_b(radius::XL).border_x_1().border_b_1(),
    }
}

pub fn beneath_an_island_that_waits(
    id: impl Into<ElementId>,
    lined: bool,
    cx: &App,
) -> Stateful<Div> {
    let beneath = beneath_what_waits(id, radius::XL, lined, cx);
    match is_lit(cx) || lined {
        true => beneath,
        false => beneath.border_1().border_color(cx.look().glass.hair),
    }
}

pub fn capsule(cx: &App) -> Div {
    let glass = &cx.look().glass;
    h_flex()
        .flex_none()
        .rounded_full()
        .bg(glass.chrome)
        .border_1()
        .border_color(glass.hair)
}

pub fn bare(inside: impl IntoElement) -> Div {
    div().relative().size_full().overflow_hidden().child(inside)
}

pub fn ground_of_what_waits(cx: &App) -> Hsla {
    let glass = &cx.look().glass;
    let sheet = match is_lit(cx) {
        true => glass.card_lit,
        false => glass.card,
    };
    glass.beneath(sheet, Material::Pane)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insets {
    pub rest: Hsla,
    pub hover: Hsla,
    pub pressed: Hsla,
}

pub fn insets_of_what_waits(cx: &App) -> Insets {
    let glass = &cx.look().glass;
    Insets {
        rest: glass.plate,
        hover: glass.plate_lit,
        pressed: glass.plate_down,
    }
}

pub trait Foot: Styled + Sized {
    fn at_the_foot(self) -> Self {
        self.rounded_b(radius::PANE)
    }
}

impl<T: Styled> Foot for T {}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stretch {
    pub left: Pixels,
    pub right: Pixels,
}

impl Stretch {
    pub fn beyond<E: Styled>(self, sheet: E) -> E {
        sheet.left(-self.left).right(-self.right)
    }

    pub fn within<E: Styled>(self, inside: E) -> E {
        inside.left(self.left).right(self.right)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seam {
    Left,
    Right,
}

pub fn rimmed(material: Material, inside: impl IntoElement, cx: &App) -> Div {
    rimmed_at(material, None, inside, cx)
}

pub fn rimmed_at(
    material: Material,
    seam: Option<Seam>,
    inside: impl IntoElement,
    cx: &App,
) -> Div {
    let glass = &cx.look().glass;
    let rim = div().absolute().inset_0().border_color(glass.hair);
    let sheet = div()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(glass.of(material));
    let (rim, sheet) = match seam {
        None => (
            rim.border_1().rounded(radius::PANE),
            sheet.rounded(radius::PANE),
        ),
        Some(Seam::Right) => (
            rim.border_y_1().border_l_1().rounded_l(radius::PANE),
            sheet.rounded_l(radius::PANE),
        ),
        Some(Seam::Left) => (
            rim.border_y_1().border_r_1().rounded_r(radius::PANE),
            sheet.rounded_r(radius::PANE),
        ),
    };
    sheet.child(inside).child(rim)
}

pub fn beneath_a_field(id: impl Into<ElementId>, lit: Option<Hsla>, cx: &App) -> Stateful<Div> {
    let glass = &cx.look().glass;
    div()
        .id(id.into())
        .absolute()
        .inset_0()
        .rounded(radius::PANE)
        .bg(glass.chrome)
        .border_1()
        .border_color(lit.unwrap_or(glass.hair))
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
                for seam in [Some(Seam::Left), Some(Seam::Right)] {
                    let mut chat = rimmed_at(Material::Pane, seam, div(), cx);
                    assert!(chat.style().box_shadow.is_none(), "{seam:?}");
                }
                for lit in [None, Some(glass.hair)] {
                    let mut field = beneath_a_field("field", lit, cx);
                    let style = field.style();
                    assert!(style.box_shadow.is_none(), "a field casts no shadow");
                    let fill = style.background.clone().and_then(|fill| fill.color());
                    let fill = fill.and_then(|fill| fill.as_solid());
                    assert_eq!(fill, Some(glass.chrome), "a field lies on chrome");
                }
                for lined in [false, true] {
                    let mut waits = beneath_what_waits("waits", radius::XL, lined, cx);
                    let style = waits.style();
                    assert!(style.box_shadow.is_none(), "what waits has no light");
                    let fill = style.background.clone().and_then(|fill| fill.color());
                    let fill = fill.and_then(|fill| fill.as_solid());
                    assert_eq!(fill, Some(glass.card), "without glass, a plain card");
                    assert_eq!(style.border_widths.top.is_some(), lined);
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
