use ade_words::{self as say, Tongue};
use gpui_kit::base::{InteractiveElementExt as _, ScrollBounce};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Hsla, Pixels, Role, ScrollHandle, SharedString,
    Stateful, TestSupportExt, canvas, div,
};

use crate::cockpit::Cockpit;
use crate::column_head::edge;
use crate::commits::cut_below;
use crate::folio::above;
use crate::home::center_width;
pub(crate) use crate::home::leaf::Leaf;
use crate::ids;
use crate::look::{ActiveLook as _, Material};
use crate::motion::entering;
use crate::theme::layout;
use crate::tip;
use crate::tokens::{Type, home, island, leaf as paper, press, radius, size, space};

pub fn leaf(cockpit: &Entity<Cockpit>, cx: &App) -> Leaf {
    Leaf::of(center_width(cockpit, cx))
}

pub fn within_the_island(cockpit: &Entity<Cockpit>, cx: &App) -> Pixels {
    center_width(cockpit, cx) - (island::EDGE + layout::HAIRLINE) * 2.
}

pub fn scrolled(id: &'static str, scroll: &ScrollHandle, body: impl IntoElement, cx: &App) -> Div {
    let inside_the_corners = edge(cx).left(radius::PANE).right(radius::PANE);
    cut_above(id, scroll, body, inside_the_corners)
}

pub fn scrolled_on_the_window(
    id: &'static str,
    scroll: &ScrollHandle,
    body: impl IntoElement,
    cx: &App,
) -> Div {
    cut_above(id, scroll, body, edge(cx).left_0().right_0())
}

fn cut_above(id: &'static str, scroll: &ScrollHandle, body: impl IntoElement, edge: Div) -> Div {
    rolled(id, scroll, body).when(scroll.offset().y < Pixels::ZERO, |page| {
        page.child(edge.top_0().id(ids::PAGE_EDGE).test_support())
    })
}

fn goes_on_below(scroll: &ScrollHandle, blank: Pixels) -> bool {
    scroll.max_offset().y + scroll.offset().y > blank
}

pub fn cut_where_it_goes_on(
    id: &'static str,
    scroll: &ScrollHandle,
    blank: Pixels,
    cx: &App,
) -> impl IntoElement + use<> {
    let is_cut = goes_on_below(scroll, blank);
    let known = scroll.clone();
    let watch = canvas(
        move |_, window, cx| {
            if goes_on_below(&known, blank) != is_cut {
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, (), _, _| {},
    );
    div()
        .absolute()
        .bottom_0()
        .left_0()
        .right_0()
        .child(watch.absolute().size_0())
        .children(is_cut.then(|| cut_below(cx).id(id).test_support()))
}

pub fn rolled(id: &'static str, scroll: &ScrollHandle, body: impl IntoElement) -> Div {
    let area = div()
        .id(id)
        .size_full()
        .track_scroll(scroll)
        .overflow_y_scroll()
        .lock_scroll_axis()
        .child(body)
        .test_support();
    div()
        .relative()
        .size_full()
        .child(ScrollBounce::new(
            (ElementId::from(id), "bounce"),
            scroll,
            area,
        ))
        .vertical_scrollbar(scroll)
}

pub struct Opening {
    pub title: SharedString,
    pub sign: Option<AnyElement>,
    pub under: Option<AnyElement>,
    pub actions: Option<AnyElement>,
}

pub fn sheet(leaf: Leaf, within: impl IntoElement) -> Div {
    leaf.column()
        .child(div().w_full().max_w(paper::LINE).mx_auto().child(within))
}

pub fn opening(leaf: Leaf, page: Opening) -> Div {
    let Opening {
        title,
        sign,
        under,
        actions,
    } = page;
    let sign = sign.map(|sign| h_flex().h(size::DISPLAY_LINE).flex_none().child(sign));
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .id(ids::PAGE_TITLE)
                .w_full()
                .truncate()
                .type_display()
                .role(Role::Heading)
                .aria_label(title.clone())
                .child(title)
                .test_support(),
        )
        .children(under);
    let body = h_flex()
        .w_full()
        .items_start()
        .gap(space::S4)
        .children(sign)
        .child(words)
        .children(actions.map(|actions| h_flex().flex_none().h(size::DISPLAY_LINE).child(actions)));
    leaf.row(body)
}

fn is_past_its_title(scroll: &ScrollHandle) -> bool {
    -scroll.offset().y > paper::TOP + size::DISPLAY_LINE.px()
}

pub fn running_head(
    scroll: &ScrollHandle,
    name: impl Into<SharedString>,
    cx: &App,
) -> Option<AnyElement> {
    is_past_its_title(scroll).then(|| {
        let name = div()
            .id(ids::PAGE_RUNNING_HEAD)
            .min_w_0()
            .truncate()
            .type_running_head()
            .child(name.into())
            .test_support();
        let line = h_flex()
            .w_full()
            .max_w(paper::LINE + space::S8 * 2.)
            .h_full()
            .mx_auto()
            .px(space::S8)
            .child(entering(name, ids::PAGE_RUNNING_HEAD.into(), cx));
        let head = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(size::island_head())
            .rounded_t(radius::PANE)
            .bg(cx.look().glass.solid(Material::Pane))
            .occlude()
            .child(line)
            .child(cut_below(cx));
        head.into_any_element()
    })
}

pub fn heading(title: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .pb(home::UNDER_A_SECTION)
        .border_b_1()
        .border_color(cx.theme().border)
        .type_caption()
        .line_height(size::META_LINE)
        .text_color(cx.theme().muted_foreground)
        .child(title.into())
}

pub fn chapter(
    leaf: Leaf,
    title: impl Into<SharedString>,
    body: impl IntoElement,
    cx: &App,
) -> Div {
    let body = v_flex()
        .w_full()
        .child(heading(title, cx))
        .child(div().w_full().pt(space::S1).child(body));
    leaf.row(body).pt(paper::SECTION)
}

pub fn section(
    leaf: Leaf,
    title: impl Into<SharedString>,
    rows: impl IntoIterator<Item = Stateful<Div>>,
    cx: &App,
) -> Div {
    chapter(leaf, title, listed(rows), cx)
}

pub fn listed(rows: impl IntoIterator<Item = Stateful<Div>>) -> Div {
    let rows = rows.into_iter();
    v_flex()
        .w_full()
        .children(rows.map(|row| row.w_full().test_support()))
}

pub fn entry(id: impl Into<ElementId>) -> Stateful<Div> {
    h_flex()
        .id(id)
        .min_h(size::ROW_XL)
        .py(space::S1)
        .gap(space::S6)
}

pub fn quiet_row(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    entry(id)
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(div().min_w_0().child(text.into()))
}

pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

#[derive(Clone, Default)]
pub struct Aside {
    pub regret: Option<SharedString>,
    pub told: Option<SharedString>,
}

impl Aside {
    pub fn told(text: impl Into<SharedString>) -> Self {
        Self {
            regret: None,
            told: Some(text.into()),
        }
    }
}

fn whole(regret: &SharedString, told: Option<&SharedString>) -> SharedString {
    let Some(told) = told else {
        return regret.clone();
    };
    let stop = if regret.ends_with('.') { "" } else { "." };
    format!("{regret}{stop} {told}").into()
}

pub fn setting(
    title: fn() -> &'static str,
    aside: Aside,
    control: impl IntoElement,
    cx: &App,
) -> Stateful<Div> {
    let Aside { regret, told } = aside;
    let named = say::said_in(Tongue::English, title);
    let room = match regret {
        Some(_) => space::S2,
        None => space::S1,
    };
    let spoken = regret.as_ref().map(|regret| whole(regret, told.as_ref()));
    let name = v_flex()
        .id(ids::setting_name(named))
        .flex_1()
        .min_w_0()
        .child(div().type_body().child(title()))
        .when_some(spoken, |name, spoken| name.aria_description(spoken))
        .children(regret.map(|regret| hint(regret, cx)))
        .when_some(told, |name, told| {
            name.tooltip(move |window, cx| tip::words(told.clone()).build(window, cx))
        })
        .test_support();
    entry(ids::setting(named))
        .py(room)
        .child(name)
        .child(div().flex_none().child(control))
}

pub fn field(
    leaf: Leaf,
    label: &'static str,
    control: impl IntoElement,
    below: Option<AnyElement>,
    cx: &App,
) -> Stateful<Div> {
    let quiet = cx.theme().muted_foreground;
    let body = v_flex()
        .w_full()
        .child(above(label, quiet))
        .child(control)
        .children(below.map(|below| div().w_full().pt(space::S1).child(below)));
    leaf.row(body).id(ids::setting(label)).pt(space::S5)
}

pub fn tools(leaf: Leaf, actions: impl IntoElement) -> Div {
    let body = h_flex().w_full().flex_wrap().ml(-press::PAD).child(actions);
    leaf.row(body).pt(space::S6)
}

pub fn remark(
    leaf: Leaf,
    id: &'static str,
    text: impl Into<SharedString>,
    ink: Hsla,
) -> impl IntoElement {
    let line = div()
        .id(id)
        .w_full()
        .type_body()
        .text_color(ink)
        .child(text.into())
        .test_support();
    leaf.row(line).pt(space::S5)
}
