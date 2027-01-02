use ade_services::{Act, Other, Service};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, MouseButton, Pixels, Role, SharedString, TestSupportExt,
    Window, div,
};

use super::{Key, ServicesView, menu, told};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::names::Script;
use crate::surface::pointed_row;
use crate::tokens::island::{self, Place};
use crate::tokens::{Type, face, press, services, size, space};
use crate::widgets::{Idle as _, ROW_GROUP};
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

fn under_the_name(seen: SharedString, quiet: Hsla) -> Div {
    div()
        .w_full()
        .pl(size::ICON.px() + space::S3)
        .text_color(quiet)
        .child(div().w_full().child(seen.clone()).test_text(seen))
}

fn apart(button: Button) -> Div {
    h_flex()
        .flex_none()
        .my(-space::S1)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(button)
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
    Some(apart(button))
}

impl ServicesView {
    fn room_of_a_row(&self, window: &Window, cx: &App) -> Pixels {
        let whole = match self.stands_apart {
            true => window.viewport_size().width,
            false => self.cockpit.read(cx).panel_width(),
        };
        let around = island::around(Place::Right, window.viewport_size().width, false);
        whole - around.across() - (space::S2 + space::S3) * 2.
    }

    fn fits_beside_the_name(
        &self,
        (state, ports): (&str, Option<&str>),
        column: Pixels,
        window: &Window,
        cx: &App,
    ) -> bool {
        let words = Script::words(face::BODY.px());
        let figures = Script::words(face::META.px()).tabular();
        let ports = ports.map(|ports| figures.reaches(ports, window, cx));
        let signs = size::ICON.px() * 2. + services::ACT.px() + space::S3 * 4. + space::S2;
        let taken = signs + column + words.reaches(state, window, cx) + ports.unwrap_or_default();
        taken.ceil() <= self.room_of_a_row(window, cx)
    }

    fn start(&self, service: &Service, is_here: bool, cx: &mut Context<Self>) -> Option<Div> {
        let is_ours = service.copy.is_none();
        let is_asked = self.asks.is_some() || self.covers(service).is_some();
        if service.condition.is_up() || !is_ours || is_asked {
            return None;
        }
        let name = service.name.clone();
        let button = Button::new(ids::service_start(&name))
            .label(say::services::start())
            .word(cx.theme().foreground, cx)
            .idle(cx, self.is_busy())
            .mr(-press::PAD)
            .tab_stop(is_here)
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.act(Act::Start(name.clone()), window, cx);
            }));
        Some(apart(button))
    }

    fn more(&self, service: &Service, is_here: bool, cx: &mut Context<Self>) -> Div {
        let slot = h_flex()
            .flex_none()
            .w(size::ICON)
            .justify_center()
            .mr(-space::S1);
        if !menu::has_one(service) {
            return slot;
        }
        let more = menu::more(service, cx.weak_entity());
        slot.child(more.when(!is_here, |more| {
            more.invisible()
                .group_hover(ROW_GROUP, |more| more.visible())
        }))
    }

    pub(super) fn row(
        &self,
        service: &Service,
        column: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = Key::of(service);
        let is_here = self.walk.is_here(key);
        let is_held = is_here && self.walk.is_focused(window);
        let theme = cx.theme();
        let (bright, quiet) = (theme.foreground, theme.muted_foreground);
        let name = SharedString::from(told::name(service));
        let shown = self.shown(service);
        let state = SharedString::from(told::state(&shown));
        let seen = told::is_on_your_network(service)
            .then(|| SharedString::from(say::services::seen_on_your_network()));
        let ports = told::ports_of(service);
        let fits = self.fits_beside_the_name((&state, ports.as_deref()), column, window, cx);
        let (beside, below) = match fits {
            true => (Some(state), None),
            false => (None, Some(state)),
        };
        let ports = ports.map(|ports| figure(ports, cx));
        let ports = h_flex().min_w_0().justify_end().children(ports);
        let act = self.start(service, is_here, cx);
        let act = act.or_else(|| page(service, is_here, cx));
        let more = self.more(service, is_held, cx);
        let sign = h_flex()
            .flex_none()
            .size(size::ICON)
            .justify_center()
            .child(told::sign(&shown, cx));
        let words = h_flex()
            .flex_1()
            .min_w_0()
            .gap_x(space::S2)
            .child(
                div()
                    .map(|name| match fits {
                        true => name.flex_none().w(column),
                        false => name.flex_1().min_w_0(),
                    })
                    .truncate()
                    .type_body()
                    .font_medium()
                    .text_color(bright)
                    .child(name.clone())
                    .test_text(name),
            )
            .children(beside.map(|state| {
                div()
                    .flex_none()
                    .type_body()
                    .text_color(quiet)
                    .child(state.clone())
                    .test_text(state)
            }));
        let first = h_flex()
            .w_full()
            .gap(space::S3)
            .child(sign)
            .child(words)
            .child(ports)
            .child(more)
            .child(
                h_flex()
                    .flex_none()
                    .w(services::ACT)
                    .justify_end()
                    .children(act),
            );
        let state = below.map(|state| under_the_name(state, quiet).type_body());
        let seen = seen.map(|seen| under_the_name(seen, quiet).type_meta());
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
            .h_auto()
            .min_h(size::ROW_XL)
            .py(space::S1)
            .when(is_open, |row| row.bg(fill::selected(cx)))
            .role(Role::Button)
            .group(ROW_GROUP)
            .aria_label(told::spoken(service, &shown))
            .aria_expanded(is_open)
            .on_click(cx.listener(move |this, _, _, cx| this.turn_the_log(key, cx)))
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(first)
                    .children(state)
                    .children(seen),
            )
            .when(is_open, |row| row.child(self.keeps_in_sight(key)))
            .when(is_held, |row| row.child(self.walk.sight_in(&self.scroll)));
        let row = self.walk.stop(key, row.test_support());
        let row = match menu::has_one(service) {
            true => row
                .context_menu(menu::menu(service, cx.weak_entity()))
                .into_any_element(),
            false => row.into_any_element(),
        };
        let name = service.name.as_str();
        let is_ours = service.copy.is_none();
        let why = is_ours.then(|| self.why(Some(name), cx)).flatten();
        v_flex()
            .w_full()
            .child(row)
            .children(why)
            .into_any_element()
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
