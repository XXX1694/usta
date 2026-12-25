use std::rc::Rc;

use ade_core::{MOST_AT_ONCE, QueueDo, RESERVES, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Div, Entity, Pixels, Role, SharedString, TestSupportExt, div, relative,
};

use super::super::flow::heading;
use super::phone::Night;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::queue::{Act, Bar, Head};
use crate::theme::layout;
use crate::tokens::{Type, home, size, space};
use crate::words::Words as _;

const NAME: &str = "queue";
const WHOLE: f32 = 100.;

#[derive(Clone)]
pub(in crate::home) struct Top {
    head: Option<Rc<Head>>,
    is_paused: bool,
    at_once: u8,
    reserve: u8,
    phone: Option<Night>,
}

fn heading_height() -> Pixels {
    home::OVER_A_SECTION + size::META_LINE + home::UNDER_A_SECTION + layout::HAIRLINE
}

impl Top {
    pub(super) fn of(cockpit: &Cockpit, has_tasks: bool) -> Self {
        let state = cockpit.state();
        let rules = state.queue().rules();
        let head = has_tasks.then(|| Head::of(state.queue(), state.plan(), time::now()));
        Self {
            head: head.map(Rc::new),
            is_paused: rules.paused,
            at_once: rules.at_once,
            reserve: rules.reserve,
            phone: Night::of(cockpit).filter(|_| has_tasks),
        }
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        let line = self.head.as_ref().map(|_| size::ROW_XL.px());
        let phone = self.phone.as_ref().map(|_| Night::height());
        heading_height() + line.unwrap_or_default() + phone.unwrap_or_default()
    }

    pub(in crate::home) fn drawn(&self, cockpit: &Entity<Cockpit>, cx: &App) -> AnyElement {
        let aside = self.head.as_ref().map(|_| self.aside(cockpit, cx));
        let title = (NAME, say::queue::title());
        let stands = self.head.as_ref().map(|head| stands(head, cockpit, cx));
        v_flex()
            .id(ids::QUEUE_HEAD)
            .w_full()
            .flex_none()
            .child(heading(title, heading_height(), aside, None, cx))
            .children(stands)
            .children(
                self.phone
                    .as_ref()
                    .and_then(|phone| phone.drawn(cockpit, cx)),
            )
            .into_any_element()
    }

    fn aside(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
        let pauses = cockpit.clone();
        let pause = Button::new(ids::QUEUE_PAUSE)
            .xsmall()
            .label(say::queue::pause())
            .word(cx.theme().foreground, cx)
            .on_click(move |_, _, cx| {
                pauses.update(cx, |cockpit, cx| {
                    cockpit.tells_the_queue(QueueDo::Pause, cx)
                });
            });
        h_flex()
            .gap(space::S1)
            .children((!self.is_paused).then_some(pause))
            .child(settings(cockpit, self.at_once, self.reserve))
    }
}

fn settings(cockpit: &Entity<Cockpit>, at_once: u8, reserve: u8) -> impl IntoElement {
    let cockpit = cockpit.clone();
    Button::new(ids::QUEUE_SETTINGS)
        .ghost()
        .xsmall()
        .icon(IconName::Ellipsis)
        .tooltip(say::queue::settings())
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, cx| {
            let menu = menu.label(say::queue::at_once());
            let menu = (1..=MOST_AT_ONCE).fold(menu, |menu, many| {
                let set = QueueDo::Set {
                    at_once: Some(many),
                    reserve: None,
                };
                choice(menu, &cockpit, many.to_string(), many == at_once, set)
            });
            let menu = menu.separator().label(say::queue::keep_back());
            let menu = RESERVES.into_iter().fold(menu, |menu, share| {
                let set = QueueDo::Set {
                    at_once: None,
                    reserve: Some(share),
                };
                let told = match share {
                    0 => say::queue::nothing_kept_back().to_owned(),
                    share => say::queue::percent(share),
                };
                choice(menu, &cockpit, told, share == reserve, set)
            });
            super::phone::switch(menu, cx)
        })
}

fn choice(
    menu: PopupMenu,
    cockpit: &Entity<Cockpit>,
    told: String,
    is_it: bool,
    wants: QueueDo,
) -> PopupMenu {
    let cockpit = cockpit.clone();
    let item = PopupMenuItem::new(told).checked(is_it);
    menu.item(item.on_click(move |_, _, cx| {
        let wants = wants.clone();
        cockpit.update(cx, |cockpit, cx| cockpit.tells_the_queue(wants, cx));
    }))
}

fn stands(head: &Head, cockpit: &Entity<Cockpit>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let told = SharedString::from(head.told(time::now()));
    let ink = match head.is_bright() {
        true => theme.foreground,
        false => theme.muted_foreground,
    };
    let bar = head.bar.filter(|_| head.shows_a_bar());
    h_flex()
        .id(ids::QUEUE_STANDS)
        .role(Role::Status)
        .aria_label(told.clone())
        .w_full()
        .h(size::ROW_XL)
        .gap(space::S3)
        .children(bar.map(|bar| used(bar, cx)))
        .child(
            div()
                .min_w_0()
                .truncate()
                .type_body()
                .tabular()
                .text_color(ink)
                .child(told.clone())
                .test_text(told),
        )
        .children(head.act().map(|act| button(act, cockpit, cx)))
        .test_support()
}

fn button(act: Act, cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let (cockpit, ink) = (cockpit.clone(), cx.theme().foreground);
    let button = Button::new(ids::QUEUE_ACT).small().label(act.label);
    let button = match act.is_offered {
        true => button.offered(ink, cx),
        false => button.word(ink, cx),
    };
    button.flex_none().on_click(move |_, _, cx| {
        let wants = act.wants.clone();
        cockpit.update(cx, |cockpit, cx| cockpit.tells_the_queue(wants, cx));
    })
}

fn used(bar: Bar, cx: &App) -> Div {
    let theme = cx.theme();
    let share = |percent: u8| {
        let part = f32::from(percent.min(100)) / WHOLE;
        relative(part)
    };
    div()
        .relative()
        .flex_none()
        .w(home::USED)
        .h(home::USED_LINE)
        .rounded_full()
        .bg(theme.border)
        .child(
            div()
                .h_full()
                .rounded_full()
                .w(share(bar.used))
                .bg(theme.muted_foreground),
        )
        .child(
            div()
                .absolute()
                .left(share(bar.stops))
                .top(-home::USED_LINE)
                .w(layout::HAIRLINE)
                .h(home::USED_LINE * 3.)
                .bg(theme.foreground),
        )
}
