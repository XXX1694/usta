use gpui_kit::base::{InteractiveElementExt as _, ScrollBounce};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Hsla, Pixels, Role, ScrollHandle, SharedString,
    Stateful, TestSupportExt, div,
};

use crate::cockpit::Cockpit;
use crate::column_head::edge;
use crate::folio::{above, aside, measure};
use crate::home::center_width;
pub(crate) use crate::home::leaf::Leaf;
use crate::ids;
use crate::tokens::{Type, face, leaf as paper, press, size, space};

pub fn leaf(cockpit: &Entity<Cockpit>, cx: &App) -> Leaf {
    Leaf::of(center_width(cockpit, cx))
}

pub fn scrolled(id: &'static str, scroll: &ScrollHandle, body: impl IntoElement, cx: &App) -> Div {
    rolled(id, scroll, body).when(scroll.offset().y < Pixels::ZERO, |page| {
        page.child(edge(cx).top_0())
    })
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
        .child(words)
        .children(actions.map(|actions| h_flex().flex_none().h(size::DISPLAY_LINE).child(actions)));
    leaf.row(sign, body)
}

pub fn chapter(
    leaf: Leaf,
    title: impl Into<SharedString>,
    body: impl IntoElement,
    cx: &App,
) -> Div {
    let (title, quiet) = (title.into(), cx.theme().muted_foreground);
    let (beside, over) = if leaf.annotated() {
        let label = aside(title, face::BODY, size::TITLE_LINE, quiet);
        (Some(div().w_full().pt(measure::ROW).child(label)), None)
    } else {
        (None, Some(above(title, quiet)))
    };
    leaf.row(beside, v_flex().w_full().children(over).child(body))
        .pt(paper::SECTION)
}

pub fn section(
    leaf: Leaf,
    title: impl Into<SharedString>,
    rows: impl IntoIterator<Item = Stateful<Div>>,
    cx: &App,
) -> Div {
    chapter(leaf, title, ruled(rows, cx), cx)
}

pub fn ruled(rows: impl IntoIterator<Item = Stateful<Div>>, cx: &App) -> Div {
    let line = cx.theme().border;
    v_flex().w_full().children(
        rows.into_iter()
            .map(|row| row.w_full().border_b_1().border_color(line).test_support()),
    )
}

pub fn entry(id: impl Into<ElementId>) -> Stateful<Div> {
    h_flex().id(id).py(measure::ROW).gap(space::S6)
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
    pub regret: Option<&'static str>,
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

pub fn setting(
    title: &'static str,
    aside: Aside,
    control: impl IntoElement,
    cx: &App,
) -> Stateful<Div> {
    let Aside { regret, told } = aside;
    let room = match regret {
        Some(_) => measure::ROW,
        None => space::S2,
    };
    let name = v_flex()
        .id(ids::setting_name(title))
        .flex_1()
        .min_w_0()
        .child(div().type_body().child(title))
        .children(regret.map(|regret| hint(regret, cx)))
        .when_some(told, |name, told| {
            name.tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
        });
    entry(ids::setting(title))
        .py(room)
        .min_h(size::ROW_TWO)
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
    let (beside, over) = if leaf.annotated() {
        let label = aside(label, face::BODY, measure::FIELD, quiet);
        (Some(div().w_full().child(label)), None)
    } else {
        (None, Some(above(label, quiet)))
    };
    let body = v_flex()
        .w_full()
        .children(over)
        .child(control)
        .children(below.map(|below| div().w_full().pt(space::S1).child(below)));
    leaf.row(beside, body).id(ids::setting(label)).pt(space::S5)
}

pub fn tools(leaf: Leaf, actions: impl IntoElement) -> Div {
    let body = h_flex().w_full().flex_wrap().ml(-press::PAD).child(actions);
    leaf.row(None, body).pt(space::S6)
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
    leaf.row(None, line).pt(space::S5)
}

pub fn tally(title: &'static str, count: usize, cx: &App) -> Div {
    h_flex()
        .gap(space::S2)
        .type_body()
        .child(div().font_semibold().child(title))
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(count.to_string())),
        )
}
