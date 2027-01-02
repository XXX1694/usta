use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Pixels, ScrollHandle, TestSupportExt, canvas, div,
};

use crate::look::{ActiveLook as _, Material};

#[derive(Clone, Default)]
pub struct Passed(Rc<Cell<bool>>);

impl Passed {
    pub fn is_past(&self) -> bool {
        self.0.get()
    }

    pub fn watches<V: 'static>(
        &self,
        scroll: &ScrollHandle,
        below: Pixels,
        cx: &Context<V>,
    ) -> impl IntoElement + use<V> {
        let (past, scroll, view) = (self.0.clone(), scroll.clone(), cx.weak_entity());
        canvas(
            move |bounds, window, cx| {
                let now = bounds.bottom() <= scroll.bounds().top() + below;
                if past.replace(now) != now {
                    window.defer(cx, move |_, cx| {
                        view.update(cx, |_, cx| cx.notify()).ok();
                    });
                }
            },
            |_, (), _, _| {},
        )
        .size_full()
    }
}

pub fn pinned(id: impl Into<ElementId>, line: Div, cx: &App) -> AnyElement {
    div()
        .id(id)
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bg(cx.look().glass.solid(Material::Pane))
        .border_b_1()
        .border_color(cx.theme().border)
        .block_mouse_except_scroll()
        .child(line)
        .test_support()
        .into_any_element()
}
