use std::rc::Rc;

use ade_core::{MOST_AT_ONCE, QueueDo, RESERVES, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Div, Entity, Pixels, Role, SharedString, TestSupportExt, Window, div,
    relative,
};

use super::super::leaf::Columns;
use super::phone::Night;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::names::Script;
use crate::queue::{Act, Bar, Head, forecast};
use crate::theme::layout;
use crate::tokens::{Type, face, home, size, space};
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
    lines: Option<usize>,
    forecast: Option<(SharedString, usize)>,
}

fn lines_of(said: &str, room: Pixels, window: &Window, cx: &App) -> usize {
    let words = Script::words(face::BODY.px()).tabular();
    let room = room + home::WIDER_INSIDE;
    words.lines(said, room, window, cx).min(home::HEAD_LINES)
}

fn heading_height() -> Pixels {
    space::S1 + home::CAPSULE.px()
}

fn heading(aside: Option<Div>, cx: &App) -> impl IntoElement {
    let title = say::queue::title();
    h_flex()
        .id(ids::home_section(NAME))
        .role(Role::Heading)
        .aria_label(title)
        .flex_none()
        .w_full()
        .h(heading_height())
        .pt(space::S1)
        .justify_between()
        .type_caption()
        .font_medium()
        .text_color(cx.theme().muted_foreground)
        .child(title)
        .children(aside)
        .test_support()
}

impl Top {
    pub(super) fn of(
        cockpit: &Entity<Cockpit>,
        has_tasks: bool,
        columns: Columns,
        window: &Window,
        cx: &App,
    ) -> Self {
        let state = cockpit.read(cx).state();
        let rules = state.queue().rules();
        let unopened = cockpit.read(cx).first_unopened_of_the_queue();
        let head = has_tasks.then(|| {
            Head::of(state.queue(), state.plan(), time::now()).beside_an_unopened(unopened)
        });
        let is_narrow = columns.text < home::HEAD_IN_A_LINE.px();
        let lines = head
            .as_ref()
            .filter(|_| is_narrow)
            .map(|head| lines_of(&head.told(time::now()), columns.text, window, cx));
        let forecast = head
            .as_ref()
            .filter(|head| head.leaves_room_for_a_forecast());
        let forecast = forecast.and_then(|_| {
            let foreseen = cockpit.read(cx).forecast_of_the_queue()?;
            if !forecast::knows_enough(foreseen) {
                return None;
            }
            let told = SharedString::from(forecast::told(foreseen, state.queue()));
            let lines = lines_of(&told, columns.text, window, cx);
            Some((told, lines))
        });
        Self {
            lines,
            forecast,
            head: head.map(Rc::new),
            is_paused: rules.paused,
            at_once: rules.at_once,
            reserve: rules.reserve,
            phone: Night::of(cockpit.read(cx), cx).filter(|_| has_tasks),
        }
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        let line = match (&self.head, self.lines) {
            (None, _) => Pixels::ZERO,
            (Some(_), None) => size::ROW_XL.px(),
            (Some(head), Some(lines)) => {
                let over = head.has_a_line_over().then_some(size::ROW_XL.px());
                let under = head.has_a_line_under().then_some(size::ROW_SM + space::S2);
                over.unwrap_or(space::S2)
                    + size::BODY_LINE * lines as f32
                    + space::S2
                    + under.unwrap_or_default()
            }
        };
        let phone = self.phone.as_ref().map(|_| Night::height());
        let forecast = self.forecast.as_ref();
        let forecast = forecast.map(|(_, lines)| size::BODY_LINE * *lines as f32 + space::S2);
        heading_height() + line + forecast.unwrap_or_default() + phone.unwrap_or_default()
    }

    pub(in crate::home) fn drawn(&self, cockpit: &Entity<Cockpit>, cx: &App) -> AnyElement {
        let aside = self.head.as_ref().map(|_| self.aside(cockpit, cx));
        let stands = self.head.as_ref().map(|head| match self.lines {
            None => stands(head, cockpit, cx).into_any_element(),
            Some(lines) => stands_narrow((head, lines), cockpit, cx).into_any_element(),
        });
        v_flex()
            .id(ids::QUEUE_HEAD)
            .w_full()
            .flex_none()
            .px(space::S1)
            .child(heading(aside, cx))
            .children(stands)
            .children(self.forecast.clone().map(|told| foreseen(told, cx)))
            .children(self.phone.as_ref().map(|phone| phone.drawn(cockpit, cx)))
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

fn said(head: &Head, cx: &App) -> (SharedString, Div) {
    let theme = cx.theme();
    let told = SharedString::from(head.told(time::now()));
    let ink = match head.is_bright() {
        true => theme.foreground,
        false => theme.muted_foreground,
    };
    let line = div().min_w_0().type_body().tabular().text_color(ink);
    (told, line)
}

fn foreseen((told, lines): (SharedString, usize), cx: &App) -> impl IntoElement {
    div()
        .id(ids::QUEUE_FORECAST)
        .role(Role::Status)
        .aria_label(told.clone())
        .w_full()
        .pb(space::S2)
        .type_body()
        .tabular()
        .text_color(cx.theme().muted_foreground)
        .line_clamp(lines)
        .child(told.clone())
        .test_text(told)
        .test_support()
}

fn stands_narrow(
    (head, lines): (&Head, usize),
    cockpit: &Entity<Cockpit>,
    cx: &App,
) -> impl IntoElement {
    let (told, line) = said(head, cx);
    let bar = head.bar.filter(|_| head.shows_a_bar());
    let over = head.has_a_line_over().then(|| {
        h_flex()
            .w_full()
            .h(size::ROW_XL)
            .children(bar.map(|bar| used(bar, cx)))
            .child(div().flex_1())
            .children(what_to_press(head, cockpit, cx))
    });
    let under = head.has_a_line_under().then(|| {
        h_flex()
            .h(size::ROW_SM)
            .mt(space::S2)
            .children(what_to_press(head, cockpit, cx))
    });
    v_flex()
        .id(ids::QUEUE_STANDS)
        .role(Role::Status)
        .aria_label(told.clone())
        .w_full()
        .pb(space::S2)
        .when(over.is_none(), |stands| stands.pt(space::S2))
        .children(over)
        .child(
            line.w_full()
                .line_clamp(lines)
                .child(told.clone())
                .test_text(told),
        )
        .children(under)
        .test_support()
}

fn stands(head: &Head, cockpit: &Entity<Cockpit>, cx: &App) -> impl IntoElement {
    let (told, line) = said(head, cx);
    let bar = head.bar.filter(|_| head.shows_a_bar());
    h_flex()
        .id(ids::QUEUE_STANDS)
        .role(Role::Status)
        .aria_label(told.clone())
        .w_full()
        .h(size::ROW_XL)
        .gap(space::S3)
        .children(bar.map(|bar| used(bar, cx)))
        .child(line.truncate().child(told.clone()).test_text(told))
        .children(what_to_press(head, cockpit, cx))
        .test_support()
}

fn what_to_press(head: &Head, cockpit: &Entity<Cockpit>, cx: &App) -> Option<Button> {
    let act = head.act().map(|act| button(act, cockpit, cx));
    act.or_else(|| {
        let (project, cockpit) = (head.opens()?, cockpit.clone());
        let opens = Button::new(ids::QUEUE_OPENS_CLAUDE)
            .small()
            .label(say::queue::open_it_now())
            .offered(cx.theme().foreground, cx)
            .flex_none()
            .on_click(move |_, window, cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.opens_claude_in(project, window, cx)
                });
            });
        Some(opens)
    })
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
