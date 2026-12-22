use ade_core::{AgentKind, AgentStatus, GateStatus, RowKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Selectable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, Hsla, SharedString, div};

use crate::brands::{command_icon, stack_mark};
use crate::code::code_block;
use crate::detail::{DetailLine, diff_lines};
use crate::fill;
use crate::marks::tool_icon;
use crate::surface::{Card as _, row_frame};
use crate::syntax::Lang;
use crate::tokens::{Type, radius, size, space, width};
use crate::widgets::{
    Idle as _, agent_mark, diff_stat, empty_state, gate_chip, lit_primary, mono, row_icon,
    section_label, status_chip,
};

const STACKS: [&str; 30] = [
    "Flutter",
    "Dart",
    "Xcode",
    "Swift",
    "Android",
    "Gradle",
    "Expo",
    "React Native",
    "Next.js",
    "Nuxt",
    "SvelteKit",
    "Angular",
    "Astro",
    "Vue",
    "Svelte",
    "Vite",
    "React",
    "NestJS",
    "Express",
    "Fastify",
    "Hono",
    "Koa",
    "Node",
    "Rust",
    "Go",
    "Python",
    "Django",
    "Ruby",
    "PHP",
    "Maven",
];

const STATUSES: [AgentStatus; 7] = [
    AgentStatus::Idle,
    AgentStatus::Working,
    AgentStatus::NeedsYou,
    AgentStatus::GateFailed,
    AgentStatus::ReadyForReview,
    AgentStatus::Done,
    AgentStatus::Failed,
];

const TOOLS: [RowKind; 9] = [
    RowKind::Read,
    RowKind::Edit,
    RowKind::Command,
    RowKind::Search,
    RowKind::Git,
    RowKind::Subagent,
    RowKind::Device,
    RowKind::Tool,
    RowKind::Work,
];

pub(super) fn gallery_id(part: &str, name: impl std::fmt::Display) -> ElementId {
    ElementId::Name(SharedString::from(format!("gallery-{part}-{name}")))
}

pub(super) fn labelled(label: impl Into<SharedString>, sample: impl IntoElement, cx: &App) -> Div {
    v_flex().items_start().gap(space::S2).child(sample).child(
        div()
            .type_caption()
            .text_color(cx.theme().muted_foreground)
            .child(label.into()),
    )
}

fn row(items: impl IntoIterator<Item = Div>) -> Div {
    h_flex()
        .flex_wrap()
        .items_start()
        .gap(space::S6)
        .children(items)
}

pub fn buttons(cx: &App) -> AnyElement {
    let id = |name: &str| gallery_id("button", name);
    let primary = lit_primary(Button::new(id("lit")).label("Start").primary(), true, cx);
    v_flex()
        .gap(space::S6)
        .child(row([
            labelled("primary · lit", primary, cx),
            labelled(
                "primary",
                Button::new(id("primary")).label("Create").primary(),
                cx,
            ),
            labelled(
                "outline",
                Button::new(id("outline")).label("Open…").outline(),
                cx,
            ),
            labelled(
                "ghost",
                Button::new(id("ghost")).label("Cancel").ghost(),
                cx,
            ),
            labelled(
                "warning · waits for you",
                Button::new(id("warning")).label("Answer").warning(),
                cx,
            ),
            labelled(
                "danger",
                Button::new(id("danger")).label("Delete").danger(),
                cx,
            ),
        ]))
        .child(row([
            labelled(
                "icon",
                Button::new(id("icon"))
                    .icon(IconName::Settings)
                    .ghost()
                    .tooltip("Project settings"),
                cx,
            ),
            labelled(
                "selected",
                Button::new(id("selected"))
                    .label("Changes")
                    .ghost()
                    .selected(true),
                cx,
            ),
            labelled(
                "loading",
                Button::new(id("loading"))
                    .label("Saving")
                    .outline()
                    .loading(true),
                cx,
            ),
        ]))
        .child(row([
            labelled(
                "primary · disabled",
                Button::new(id("off-primary"))
                    .label("Create")
                    .primary()
                    .idle_solid(cx, true),
                cx,
            ),
            labelled(
                "outline · disabled",
                Button::new(id("off-outline"))
                    .label("Open…")
                    .outline()
                    .idle(cx, true),
                cx,
            ),
            labelled(
                "ghost · disabled",
                Button::new(id("off-ghost"))
                    .icon(IconName::Plus)
                    .label("Add")
                    .ghost()
                    .idle(cx, true),
                cx,
            ),
            labelled(
                "danger · disabled",
                Button::new(id("off-danger"))
                    .label("Delete")
                    .danger()
                    .idle_solid(cx, true),
                cx,
            ),
        ]))
        .into_any_element()
}

pub fn statuses(cx: &App) -> AnyElement {
    let gates = [GateStatus::Running, GateStatus::Passed, GateStatus::Failed];
    v_flex()
        .gap(space::S4)
        .child(
            h_flex()
                .flex_wrap()
                .gap(space::S6)
                .children(STATUSES.into_iter().map(|status| status_chip(status, cx))),
        )
        .child(
            h_flex()
                .flex_wrap()
                .gap(space::S6)
                .children(
                    gates
                        .into_iter()
                        .filter_map(|gate| gate_chip(gate, true, cx)),
                )
                .children(gate_chip(GateStatus::Failed, false, cx))
                .child(diff_stat(42, 7, true, cx))
                .child(diff_stat(42, 7, false, cx)),
        )
        .into_any_element()
}

pub fn agents(cx: &App) -> AnyElement {
    let mark = |name: &str, agent, status, lit| {
        labelled(
            name.to_owned(),
            agent_mark(agent, status, lit, gallery_id("agent", name), cx),
            cx,
        )
    };
    row([
        mark("idle", AgentKind::Claude, AgentStatus::Idle, false),
        mark("idle · lit", AgentKind::Claude, AgentStatus::Done, true),
        mark("working", AgentKind::Claude, AgentStatus::Working, true),
        mark("needs you", AgentKind::Codex, AgentStatus::NeedsYou, true),
        mark("shell", AgentKind::Shell, AgentStatus::Idle, false),
        mark(
            "shell · working",
            AgentKind::Shell,
            AgentStatus::Working,
            true,
        ),
    ])
    .into_any_element()
}

fn named_icon(name: impl Into<SharedString>, icon: IconName, cx: &App) -> Div {
    named(name, row_icon(icon).text_color(cx.theme().foreground))
}

fn named(name: impl Into<SharedString>, mark: impl IntoElement) -> Div {
    h_flex()
        .gap(space::S2)
        .w(width::NAME)
        .child(mark)
        .child(div().type_meta().child(name.into()))
}

pub fn stacks(cx: &App) -> AnyElement {
    h_flex()
        .flex_wrap()
        .gap(space::S3)
        .children(
            STACKS
                .into_iter()
                .map(|stack| named(stack, both_marks(Some(stack), cx))),
        )
        .child(named("No stack", both_marks(None, cx)))
        .into_any_element()
}

fn both_marks(stack: Option<&str>, cx: &App) -> Div {
    h_flex()
        .flex_none()
        .gap(space::S1)
        .child(stack_mark(stack, size::ICON, cx))
        .child(
            command_icon(stack)
                .size(size::ICON)
                .text_color(cx.theme().muted_foreground),
        )
}

pub fn tools(cx: &App) -> AnyElement {
    h_flex()
        .flex_wrap()
        .gap(space::S3)
        .children(
            TOOLS
                .into_iter()
                .map(|kind| named_icon(format!("{kind:?}"), tool_icon(kind), cx)),
        )
        .child(named_icon("Check".to_string(), IconName::ShieldCheck, cx))
        .into_any_element()
}

pub fn text(cx: &App) -> AnyElement {
    v_flex()
        .gap(space::S3)
        .child(section_label("Section label", cx))
        .child(mono("cargo test --workspace", cx))
        .into_any_element()
}

fn list_row(label: &'static str, icon: IconName, fill: Option<Hsla>, cx: &App) -> Div {
    let theme = cx.theme();
    row_frame()
        .w(width::NAME)
        .when_some(fill, |row, fill| row.bg(fill))
        .text_color(if fill.is_some() {
            theme.foreground
        } else {
            theme.muted_foreground
        })
        .child(row_icon(icon))
        .child(div().type_body().child(label))
}

pub fn rows(cx: &App) -> AnyElement {
    let theme = cx.theme();
    h_flex()
        .gap(space::S8)
        .items_start()
        .child(
            v_flex()
                .p(space::S2)
                .gap(space::S0_5)
                .rounded(radius::LG)
                .bg(theme.sidebar)
                .child(list_row("Rest", IconName::House, None, cx))
                .child(list_row(
                    "Hover",
                    IconName::Search,
                    Some(fill::hover(cx)),
                    cx,
                ))
                .child(list_row(
                    "Selected",
                    IconName::Settings,
                    Some(fill::selected(cx)),
                    cx,
                )),
        )
        .child(
            div()
                .w(width::LANE)
                .rounded(radius::LG)
                .border_1()
                .border_color(theme.border)
                .child(empty_state(
                    "No terminal is open",
                    Some("A shell opens in the folder of this session.".into()),
                    Some(
                        Button::new(gallery_id("empty", "start"))
                            .outline()
                            .label("Open a shell")
                            .into_any_element(),
                    ),
                    cx,
                )),
        )
        .into_any_element()
}

pub fn cards(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let card = |title: &'static str, note: &'static str| {
        v_flex()
            .w(width::NOTE)
            .gap(space::CARD_GAP)
            .child(div().type_body().font_medium().child(title))
            .child(
                div()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(note),
            )
    };
    row([
        labelled(
            "card",
            card("At rest", "Hairline, card surface, LG, CARD padding.").card(cx),
            cx,
        ),
        labelled(
            "waiting_card",
            card("Waits for you", "The amber ring and the one glow.").waiting_card(true, cx),
            cx,
        ),
    ])
    .into_any_element()
}

const DIFF_SAMPLE: &str = "@@ -12,4 +12,5 @@\n fn total(items: &[Item]) -> u64 {\n-    items.iter().map(|item| item.price).sum()\n+    items\n+        .iter()\n+        .map(|item| item.price * u64::from(item.amount)).sum()\n }";

pub fn diffs(cx: &App) -> AnyElement {
    let lines: Vec<DetailLine> = diff_lines(DIFF_SAMPLE).collect();
    div()
        .w(width::SAMPLE)
        .child(code_block(&lines, Some(Lang::Rust), cx))
        .into_any_element()
}
