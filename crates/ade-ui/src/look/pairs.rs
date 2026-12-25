use gpui_kit::Hsla;

use super::Look;

pub(crate) const TEXT: f32 = 4.5;
pub(crate) const HIGH: f32 = 7.0;
pub(crate) const MARK: f32 = 3.0;
const CONTRAST: &str = "contrast";

pub(crate) fn least_of_text(look: &Look) -> f32 {
    match look.id == CONTRAST {
        true => HIGH,
        false => TEXT,
    }
}

pub(crate) fn everywhere(look: &Look) -> Vec<Hsla> {
    let ground = &look.ground;
    vec![
        ground.page,
        ground.inset,
        ground.card,
        ground.popover,
        ground.hover,
        ground.selected,
        ground.menu,
    ]
}
