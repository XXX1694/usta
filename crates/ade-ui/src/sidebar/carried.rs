use ade_core::SessionId;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Pixels, Point, SharedString, Window, div};

use crate::tokens::{Type, radius, space};

pub(crate) struct CarriedSession {
    pub(crate) id: SessionId,
    pub(super) name: SharedString,
}

impl CarriedSession {
    pub(crate) fn of(id: SessionId, name: SharedString) -> Self {
        Self { id, name }
    }
}

pub(crate) struct Shadow {
    name: SharedString,
}

impl CarriedSession {
    pub(crate) fn shadow(&self, _: Point<Pixels>, _: &mut Window, cx: &mut App) -> Entity<Shadow> {
        let name = self.name.clone();
        cx.new(|_| Shadow { name })
    }
}

impl Render for Shadow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px(space::S3)
            .py(space::S1)
            .rounded(radius::LG)
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.foreground)
            .type_meta()
            .child(self.name.clone())
    }
}
