use ade_services::{Other, Service};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, Role, SharedString, TestSupportExt, Window, div,
};

use super::{Key, ServicesView, told};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::surface::pointed_row;
use crate::tokens::{Type, press, services, size, space};
use crate::words::Words as _;

fn figure(text: String, cx: &App) -> AnyElement {
    let text = SharedString::from(text);
    div()
        .min_w_0()
        .truncate()
        .type_meta()
        .tabular()
        .text_color(fill::idle(cx))
        .child(text.clone())
        .test_text(text)
        .into_any_element()
}

fn page(service: &Service, is_here: bool, cx: &App) -> Option<Div> {
    let page = service.page()?.page();
    let button = Button::new(ids::service_page(&told::name(service)))
        .label(say::services::open_the_page())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .tab_stop(is_here)
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cx.open_url(&page);
        });
    Some(
        h_flex()
            .flex_none()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(button),
    )
}

impl ServicesView {
    pub(super) fn row(
        &self,
        service: &Service,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = Key::of(service);
        let is_here = self.walk.is_here(key);
        let is_held = is_here && self.walk.is_focused(window);
        let theme = cx.theme();
        let (bright, quiet) = (theme.foreground, theme.muted_foreground);
        let name = SharedString::from(told::name(service));
        let state = SharedString::from(told::condition(&service.condition));
        let ports = told::ports(&service.ports).map(|ports| figure(ports, cx));
        let page = page(service, is_here, cx);
        let sign = h_flex()
            .flex_none()
            .size(size::ICON)
            .justify_center()
            .child(told::sign(&service.condition, cx));
        let words = h_flex()
            .flex_1()
            .min_w(services::STATE)
            .gap(space::S3)
            .child(
                div()
                    .flex_none()
                    .w(services::NAME)
                    .truncate()
                    .type_body()
                    .font_medium()
                    .text_color(bright)
                    .child(name.clone())
                    .test_text(name),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .text_color(quiet)
                    .child(state.clone())
                    .test_text(state),
            );
        let row = pointed_row(
            ids::service(&told::name(service)),
            false,
            |_, _| (),
            window,
            cx,
        );
        let is_open = self.log.as_ref().is_some_and(|log| log.key == key);
        let row = row
            .relative()
            .flex_none()
            .h(size::ROW_XL)
            .gap(space::S3)
            .when(is_open, |row| row.bg(fill::selected(cx)))
            .role(Role::Button)
            .aria_label(told::spoken(service))
            .aria_expanded(is_open)
            .on_click(cx.listener(move |this, _, _, cx| this.turn_the_log(key, cx)))
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .child(sign)
            .child(words)
            .children(ports)
            .children(page)
            .when(is_held, |row| row.child(self.walk.sight_in(&self.scroll)));
        self.walk.stop(key, row.test_support()).into_any_element()
    }
}

pub(super) fn other(other: &Other, cx: &App) -> AnyElement {
    let name = match &other.project {
        Some(project) => say::services::of_a_project(&other.name, project),
        None => other.name.clone(),
    };
    let ports = told::ports(&other.ports).map(|ports| figure(ports, cx));
    let shown = SharedString::from(name.clone());
    h_flex()
        .id(ids::other_service(&name))
        .h(size::ROW_SM)
        .px(space::S3)
        .gap(space::S3)
        .role(Role::ListItem)
        .aria_label(shown.clone())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(shown.clone())
                .test_text(shown),
        )
        .children(ports)
        .test_support()
        .into_any_element()
}
