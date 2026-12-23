use ade_core::{AgentKind, AgentStatus, GateStatus, RowKind, Toil};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, Hsla, SharedString, div};

use crate::brands::{command_icon, stack_mark};
use crate::code::code_block;
use crate::detail::{DetailLine, diff_lines};
use crate::fill;
use crate::marks::tool_icon;
use crate::session::cards::{slip, waits};
use crate::surface::row_frame;
use crate::syntax::Lang;
use crate::tokens::{Type, inner_ring, radius, size, space, width};
use crate::widgets::{
    Idle as _, agent_mark, brand_mark, diff_stat, empty_state, gate_chip, mono, row_icon,
    section_label, status_chip, still_mark, toiling_mark,
};
use crate::words::Words as _;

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

const TOOLS: [RowKind; 12] = [
    RowKind::Read,
    RowKind::Edit,
    RowKind::Command,
    RowKind::Search,
    RowKind::Git,
    RowKind::Subagent,
    RowKind::Device,
    RowKind::Board,
    RowKind::Redrawn,
    RowKind::Letter,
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
    let theme = cx.theme();
    let button =
        |name: &str, label: &'static str| Button::new(gallery_id("button", name)).label(label);
    row([
        labelled("commit", button("commit", "Create").commit(false, cx), cx),
        labelled(
            "commit · nothing yet",
            button("resting", "Create").commit(true, cx),
            cx,
        ),
        labelled(
            "offered · waits for you",
            button("answer", "Answer").offered(fill::waiting(cx), cx),
            cx,
        ),
        labelled(
            "offered",
            button("review", "Review").offered(theme.foreground, cx),
            cx,
        ),
        labelled(
            "word",
            button("word", "Cancel").word(theme.foreground, cx),
            cx,
        ),
        labelled(
            "word · opens a list",
            button("opens", "Auto").control(cx).opens(cx),
            cx,
        ),
        labelled(
            "word · destroys",
            button("destroys", "Delete").word(theme.danger, cx),
            cx,
        ),
        labelled(
            "word · off",
            button("off", "Merge")
                .word(theme.foreground, cx)
                .idle(cx, true),
            cx,
        ),
        labelled(
            "a tool",
            Button::new(gallery_id("button", "tool"))
                .icon(IconName::Settings)
                .ghost()
                .tooltip("Project settings"),
            cx,
        ),
    ])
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
    let at_rest = |name: &str, agent, lit| {
        labelled(
            name.to_owned(),
            agent_mark(agent, AgentStatus::Idle, lit, gallery_id("agent", name), cx),
            cx,
        )
    };
    let at_work = |name: &str, toil| {
        let id = gallery_id("agent", name);
        labelled(
            name.to_owned(),
            toiling_mark(AgentKind::Claude, toil, size::MARK, id, cx),
            cx,
        )
    };
    let settled = |name: &str, status| {
        labelled(
            name.to_owned(),
            still_mark(AgentKind::Claude, status, 1.0, cx),
            cx,
        )
    };
    row([
        labelled("the mark", brand_mark(size::TILE, cx), cx),
        at_rest("idle", AgentKind::Claude, false),
        at_rest("idle · lit", AgentKind::Claude, true),
        at_work("thinks", Toil::Thinks),
        at_work("reads", Toil::Reads),
        at_work("writes", Toil::Writes),
        settled("still", AgentStatus::Working),
        settled("needs you", AgentStatus::NeedsYou),
        settled("ready", AgentStatus::ReadyForReview),
        at_rest("shell", AgentKind::Shell, false),
        labelled(
            "shell · working",
            agent_mark(
                AgentKind::Shell,
                AgentStatus::Working,
                true,
                gallery_id("agent", "shell-working"),
                cx,
            ),
            cx,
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
    let ring = inner_ring(theme.ring);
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
                ))
                .child(list_row("Keyboard", IconName::Bell, None, cx).shadow(ring)),
        )
        .child(
            div()
                .w(width::LANE)
                .rounded(radius::LG)
                .border_1()
                .border_color(theme.border)
                .child(empty_state(
                    "No terminal open",
                    Some(
                        Button::new(gallery_id("empty", "start"))
                            .label("Open shell")
                            .offered(theme.foreground, cx)
                            .into_any_element(),
                    ),
                    cx,
                )),
        )
        .into_any_element()
}

pub fn cards(cx: &App) -> AnyElement {
    let theme = cx.theme();
    slip(cx)
        .w(width::SAMPLE)
        .child(waits(true, cx))
        .child(
            div()
                .type_title()
                .child("What should happen without a sensor?"),
        )
        .child(
            div()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child("The agent stands still until this is answered."),
        )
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
