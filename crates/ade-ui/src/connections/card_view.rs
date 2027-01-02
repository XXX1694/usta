use ade_core::ProjectId;
use ade_core::asked::revealed;
use ade_core::guard::foreign::Touch;
use ade_project::knowledge::about;
use ade_words as say;
use ade_words::figures::grouped;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, Hsla, SharedString, Stateful, TestSupportExt, Window, div};

use super::card::{Card, Tone};
use super::page::takes;
use super::tools::{ToolTold, Tools};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::tokens::{Type, press, size, space, width};
use crate::widgets::{inline_icon, row_icon};
use crate::words::Words as _;

fn ink(tone: Tone, cx: &App) -> Hsla {
    match tone {
        Tone::Well => cx.theme().muted_foreground,
        Tone::Waits => cx.theme().foreground,
        Tone::Wrong => cx.theme().danger,
        Tone::Away => fill::idle(cx),
    }
}

fn touch(touch: Touch) -> &'static str {
    match touch {
        Touch::Reads => say::connections::reads(),
        Touch::Changes => say::connections::changes(),
        Touch::Unsaid => say::connections::may_change(),
    }
}

fn weight(tokens: usize) -> String {
    say::knowledge::about(grouped(about(tokens)))
}

fn summed(card: &Card) -> Option<String> {
    let Tools::Listed(tools) = &card.tools else {
        return None;
    };
    let many = say::connections::so_many_tools(tools.len());
    Some(match card.tokens {
        Some(tokens) => {
            let tokens = say::connections::tokens_of_tools(grouped(about(tokens)));
            format!("{many} · {tokens}")
        }
        None => many,
    })
}

fn tool(key: &str, tool: &ToolTold, cx: &App) -> impl IntoElement + use<> {
    let quiet = cx.theme().muted_foreground;
    let mark = tool.touch.map(|known| {
        let ink = match known {
            Touch::Reads => quiet,
            Touch::Changes | Touch::Unsaid => cx.theme().foreground,
        };
        div()
            .id(ids::connection_tool_touch(key, &tool.name))
            .flex_none()
            .text_color(ink)
            .child(touch(known))
            .tooltip(|window: &mut Window, cx: &mut App| {
                Tooltip::new(say::connections::by_the_name_alone()).build(window, cx)
            })
    });
    let about = tool.about.clone().map(|about| {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(quiet)
            .child(SharedString::from(about))
    });
    let tokens = tool.tokens.map(|tokens| {
        h_flex()
            .flex_none()
            .min_w(width::FIGURE)
            .justify_end()
            .tabular()
            .text_color(quiet)
            .child(SharedString::from(weight(tokens)))
    });
    let named = SharedString::from(revealed(&tool.name).into_owned());
    let spoken: Vec<String> = [
        Some(named.to_string()),
        tool.about.clone(),
        tool.touch.map(|known| touch(known).to_owned()),
    ]
    .into_iter()
    .flatten()
    .collect();
    let name = div().min_w_0().truncate().type_code();
    let name = match about.is_some() {
        true => name.flex_none(),
        false => name.flex_1(),
    };
    let name = name.child(named.clone()).test_text(named);
    h_flex()
        .id(ids::connection_tool(key, &tool.name))
        .w_full()
        .min_h(size::META_LINE)
        .py(space::S0_5)
        .gap(space::S3)
        .type_meta()
        .aria_label(SharedString::from(spoken.join(", ")))
        .child(name)
        .children(about)
        .children(mark)
        .children(tokens)
        .test_support()
}

fn about_the_tools(
    card: &Card,
    is_open: bool,
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    cx: &App,
) -> Option<Div> {
    let quiet = cx.theme().muted_foreground;
    let word = |said: &'static str| {
        let said = div().type_meta().text_color(quiet).child(said);
        Some(div().w_full().child(said))
    };
    let tools = match &card.tools {
        Tools::Unasked => return None,
        Tools::Empty => return word(say::connections::no_tools()),
        Tools::Unavailable => return word(say::connections::tools_are_not_available()),
        Tools::Listed(tools) => tools,
    };
    let chevron = inline_icon(match is_open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    });
    let (target, key) = (cockpit.clone(), card.key.clone());
    let opens = Button::new(ids::connection_tools(&card.key))
        .small()
        .label(summed(card).unwrap_or_default())
        .aria_expanded(is_open)
        .control(cx)
        .child(chevron.text_color(fill::idle(cx)))
        .ml(-press::PAD_SM)
        .on_click(move |_, _, cx| {
            let Some(project) = project else {
                return;
            };
            let connections = target.read(cx).connections().clone();
            connections.update(cx, |connections, cx| connections.unfold(project, &key, cx));
        });
    let list = is_open.then(|| {
        let rows = tools.iter().map(|told| tool(&card.key, told, cx));
        v_flex()
            .id(ids::connection_tool_list(&card.key))
            .w_full()
            .pb(space::S1)
            .children(rows)
    });
    Some(
        v_flex()
            .w_full()
            .child(h_flex().child(opens))
            .children(list),
    )
}

pub(super) fn card(
    card: &Card,
    is_open: bool,
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    cx: &App,
) -> Stateful<Div> {
    let quiet = cx.theme().muted_foreground;
    let toned = ink(card.tone, cx);
    let button = card.way.clone().map(|way| {
        let target = cockpit.clone();
        Button::new(ids::connection_way(&card.key))
            .label(way.label())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(move |_, window, cx| takes(&target, project, &way, window, cx))
    });
    let head = h_flex()
        .w_full()
        .min_h(size::ROW)
        .gap(space::S3)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_body()
                .child(SharedString::from(card.name.clone()))
                .test_text(card.name.clone()),
        )
        .child(
            div()
                .id(ids::connection_aside(&card.key))
                .flex_none()
                .type_body()
                .text_color(toned)
                .child(card.state)
                .test_support(),
        )
        .children(button);
    let warning = card
        .warning
        .map(|warning| div().w_full().type_meta().child(warning).test_text(warning));
    let facts = (!card.facts.is_empty()).then(|| {
        let facts = SharedString::from(card.facts.join(" · "));
        div()
            .w_full()
            .truncate()
            .type_meta()
            .text_color(quiet)
            .child(facts.clone())
            .test_text(facts)
    });
    let detail = card.detail.clone().map(|detail| {
        div()
            .id(ids::connection_detail(&card.key))
            .w_full()
            .type_meta()
            .text_color(quiet)
            .child(SharedString::from(detail))
            .test_support()
    });
    let sign = h_flex()
        .flex_none()
        .h(size::ROW)
        .text_color(toned)
        .child(row_icon(card.icon));
    let body = v_flex()
        .flex_1()
        .min_w_0()
        .child(head)
        .children(warning)
        .children(facts)
        .children(detail)
        .children(about_the_tools(card, is_open, cockpit, project, cx));
    h_flex()
        .id(ids::connection(&card.key))
        .w_full()
        .items_start()
        .gap(space::S3)
        .py(space::S2)
        .border_t_1()
        .border_color(cx.theme().border)
        .aria_label(SharedString::from(card.spoken()))
        .child(sign)
        .child(body)
}
