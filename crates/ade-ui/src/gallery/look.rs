use ade_core::{AgentKind, AgentStatus};
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, Stateful, div};

use super::components::{gallery_id, labelled};
use crate::column_head::{Rule, column_head};
use crate::fill;
use crate::key_caps::caps;
use crate::page;
use crate::segmented::{Segment, segmented, segmented_lane};
use crate::surface::grouped;
use crate::tokens::{Type, leaf, size, space, width};
use crate::widgets::{diff_stat, dot, list_mark, mono};
use crate::words::Words as _;

const FILTER: &str = "gallery-filter";
const HEAD: &str = "gallery-head";
const AGENTS: &str = "gallery-agents";

pub fn segments(cx: &App) -> AnyElement {
    h_flex()
        .gap(space::S8)
        .child(segmented(
            FILTER,
            [
                Segment::new("All"),
                Segment::new("Waiting").counted(2, fill::waiting(cx)),
            ],
            0,
            |_, _, _| {},
            cx,
        ))
        .child(div().w(width::LANE).child(segmented_lane(
            AGENTS,
            [
                Segment::new("Claude Code"),
                Segment::new("Codex").missing(Some("not installed")),
                Segment::new("Shell"),
            ],
            0,
            |_, _, _| {},
            cx,
        )))
        .into_any_element()
}

pub fn settings(cx: &App) -> AnyElement {
    let switch =
        |name: &'static str, on: bool| Switch::new(gallery_id("switch", name)).checked(on).small();
    page::block(
        "New sessions",
        [
            page::setting(
                "Orchestrator",
                "Plans and delegates; subagents write the code",
                switch("on", true),
                cx,
            ),
            page::setting(
                "Reduce motion",
                "Stops the animations",
                switch("off", false),
                cx,
            ),
            page::setting("Search the sessions", "", caps("⇧⌘F", cx), cx),
        ],
        cx,
    )
    .max_w(width::CARD_SAMPLE)
    .into_any_element()
}

pub fn heads(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let row = h_flex()
        .px(space::S6)
        .gap(space::S3)
        .child(div().font_medium().child("Biometric unlock"))
        .child(div().flex_1())
        .child(
            Button::new(gallery_id("head", "waiting"))
                .label("1 needs you")
                .word(fill::waiting(cx), cx),
        );
    div()
        .w(width::SAMPLE)
        .border_1()
        .border_color(theme.border)
        .child(column_head(HEAD, Rule::Ruled, row, cx))
        .child(div().h(size::ROW_XL))
        .into_any_element()
}

fn inbox_row(
    name: &'static str,
    note: &'static str,
    mark: AnyElement,
    end: AnyElement,
    cx: &App,
) -> Stateful<Div> {
    h_flex()
        .id(gallery_id("inbox", name))
        .h(size::ROW_INBOX)
        .px(space::CARD)
        .gap(space::S2)
        .child(mark)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().type_body().font_medium().truncate().child(name))
                .child(
                    div()
                        .type_meta()
                        .truncate()
                        .text_color(cx.theme().muted_foreground)
                        .child(note),
                ),
        )
        .child(
            diff_stat(43, 4, false, cx)
                .w(width::LANE_DIFF)
                .justify_end(),
        )
        .child(h_flex().w(width::LANE_ACTION).justify_end().child(end))
}

pub fn inbox(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let slot = |color| {
        h_flex()
            .size(size::ICON)
            .justify_center()
            .child(dot(color))
            .into_any_element()
    };
    let answer = Button::new(gallery_id("inbox", "answer"))
        .label("Answer")
        .offered(fill::waiting(cx), cx);
    let age = div()
        .type_meta()
        .text_color(theme.muted_foreground)
        .child("12m");
    let working = list_mark(
        AgentKind::Claude,
        AgentStatus::Working,
        false,
        gallery_id("inbox", "embers"),
        cx,
    );
    v_flex()
        .w_full()
        .gap(space::S6)
        .child(
            v_flex()
                .gap(space::S2)
                .child(page::section("Needs you", Some(1), cx))
                .child(grouped(
                    [inbox_row(
                        "Biometric unlock on the sign-in screen",
                        "harbor_app · What should happen with no biometrics enrolled?",
                        slot(fill::waiting(cx)),
                        answer.into_any_element(),
                        cx,
                    )],
                    true,
                    cx,
                )),
        )
        .child(
            v_flex()
                .gap(space::S2)
                .child(page::section("Working", Some(1), cx))
                .child(grouped(
                    [inbox_row(
                        "Invoice table: sticky header and column resize",
                        "atlas-web · writing useColumnWidths",
                        working,
                        age.into_any_element(),
                        cx,
                    )],
                    false,
                    cx,
                )),
        )
        .into_any_element()
}

pub fn heights(cx: &App) -> AnyElement {
    let steps = [
        ("KEY", size::KEY),
        ("ROW_SM", size::ROW_SM),
        ("ROW", size::ROW),
        ("ROW_LG", size::ROW_LG),
        ("ROW_XL", size::ROW_XL),
        ("SUBBAR", size::SUBBAR),
        ("ROW_TWO", size::ROW_TWO),
        ("HEAD", size::HEAD),
        ("leaf::HEIGHT", leaf::HEIGHT),
    ];
    let theme = cx.theme();
    h_flex()
        .flex_wrap()
        .items_end()
        .gap(space::S4)
        .children(steps.into_iter().map(|(name, height)| {
            labelled(
                name,
                h_flex()
                    .h(height)
                    .w(width::LANE_ACTION)
                    .justify_center()
                    .bg(fill::card(cx))
                    .border_1()
                    .border_color(theme.border)
                    .child(mono(
                        SharedString::from(format!("{}", f32::from(height))),
                        cx,
                    )),
                cx,
            )
        }))
        .into_any_element()
}
