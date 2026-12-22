use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, InteractiveElement};

use crate::tokens::inner_ring;

pub trait Keyboard: InteractiveElement {
    fn keyboard_ring(self, cx: &App) -> Self {
        let ring = inner_ring(cx.theme().ring);
        self.focus_visible(move |style| style.shadow(ring))
    }
}

impl<T: InteractiveElement> Keyboard for T {}
