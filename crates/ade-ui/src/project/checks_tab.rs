use ade_core::ProjectId;
use ade_project::{Check, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, Stateful, TestSupportExt, div};

use super::limits::limit_rows;
use super::{ProjectView, command_input, input};
use crate::cockpit::ProjectSetup;
use crate::ids;
use crate::page;
use crate::surface::Card as _;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{Idle as _, dot, mono};

const NOT_APPROVED: &str = "not approved";

struct Words {
    label: &'static str,
    note: &'static str,
}

fn words(standing: Standing) -> Words {
    match standing {
        Standing::NoChecks => Words {
            label: "No checks",
            note: "When the agent says it is done, Usta can run your linters and tests and hand the failures back to it.",
        },
        Standing::Waiting => Words {
            label: "Waiting for your approval",
            note: "These commands come from the project's files. Usta runs them only after you approve them.",
        },
        Standing::Approved => Words {
            label: "Run when the agent finishes",
            note: "A failing check goes back to the agent with its output, so it keeps working.",
        },
        Standing::Changed => Words {
            label: "Changed since you approved",
            note: "Usta keeps running the version you approved until you approve this one.",
        },
    }
}

fn standing_card(
    project: ProjectId,
    standing: Standing,
    cx: &Context<ProjectView>,
) -> impl IntoElement {
    let theme = cx.theme();
    let text = words(standing);
    let tone = match standing {
        Standing::NoChecks => theme.muted_foreground,
        Standing::Approved => theme.success,
        Standing::Waiting | Standing::Changed => theme.warning,
    };
    let approve = matches!(standing, Standing::Waiting | Standing::Changed);
    let revoke = matches!(standing, Standing::Approved | Standing::Changed);
    h_flex()
        .w_full()
        .waiting_card(approve, cx)
        .gap(space::S6)
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S0_5)
                .child(
                    h_flex()
                        .id(ids::CHECKS_STANDING)
                        .gap(space::S2)
                        .child(dot(tone))
                        .child(div().font_medium().child(text.label))
                        .test_support(),
                )
                .child(
                    div()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(text.note),
                ),
        )
        .child(
            h_flex()
                .flex_none()
                .gap(space::S2)
                .when(revoke, |row| {
                    row.child(
                        Button::new(ids::CHECKS_REVOKE)
                            .ghost()
                            .label("Stop running them")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.revoke_checks(project, cx);
                            })),
                    )
                })
                .when(approve, |row| {
                    row.child(
                        Button::new(ids::CHECKS_APPROVE)
                            .primary()
                            .label("Approve")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.approve_checks(project, cx);
                            })),
                    )
                }),
        )
}

fn check_line(check: &Check, cx: &App) -> Div {
    h_flex()
        .w_full()
        .min_h(size::ROW_XL)
        .pl(space::CARD)
        .pr(space::S3)
        .py(space::S2)
        .gap(space::S3)
        .child(
            div()
                .flex_none()
                .w(width::FIELD)
                .truncate()
                .child(SharedString::from(check.name.clone())),
        )
        .child(
            mono(check.run.clone(), cx)
                .flex_1()
                .min_w_0()
                .text_color(cx.theme().muted_foreground),
        )
}

fn check_row(
    project: ProjectId,
    check: &Check,
    unapproved: bool,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    let theme = cx.theme();
    let name = check.name.clone();
    check_line(check, cx)
        .id(ids::check_row(&check.name))
        .py(space::S1)
        .when(unapproved, |row| {
            row.child(
                div()
                    .flex_none()
                    .type_meta()
                    .text_color(theme.warning)
                    .child(NOT_APPROVED),
            )
        })
        .child(
            Button::new(ids::check_remove(&check.name))
                .ghost()
                .icon(IconName::X)
                .text_color(theme.muted_foreground)
                .tooltip("Remove this check")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remove_check(project, &name, cx);
                })),
        )
}

fn add_row(view: &ProjectView, project: ProjectId, cx: &Context<ProjectView>) -> Stateful<Div> {
    let fields = &view.forms.checks;
    h_flex()
        .id(ids::CHECK_FORM)
        .w_full()
        .min_h(size::ROW_TWO)
        .px(space::S3)
        .gap(space::S2)
        .child(
            div()
                .w(width::FIELD)
                .flex_none()
                .child(input(ids::CHECK_NAME, &fields.name)),
        )
        .child(div().flex_1().min_w_0().child(command_input(
            ids::CHECK_COMMAND,
            &fields.command,
            cx,
        )))
        .child(
            Button::new(ids::CHECK_ADD)
                .outline()
                .label("Add")
                .idle(cx, fields.typed(cx).is_none())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.add_check(project, window, cx);
                })),
        )
}

fn plain_rows<'a>(
    scope: &'static str,
    checks: impl IntoIterator<Item = &'a Check>,
    cx: &App,
) -> Vec<Stateful<Div>> {
    checks
        .into_iter()
        .map(|check| check_line(check, cx).id(ids::check_listed(scope, &check.name)))
        .collect()
}

fn suggested(project: ProjectId, checks: &[Check], cx: &Context<ProjectView>) -> Div {
    let take = Button::new(ids::CHECKS_USE_SUGGESTED)
        .outline()
        .label("Use these checks")
        .on_click(cx.listener(move |this, _, _, cx| {
            this.use_suggested_checks(project, cx);
        }));
    page::noted_block(
        "Suggested for this project",
        None,
        Some(take.into_any_element()),
        plain_rows("suggested", checks, cx),
        cx,
    )
}

pub(super) fn checks_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let standing = setup.standing();
    let gates = &setup.config.gates;
    let approved = setup.approved.as_ref();
    let changed = standing == Standing::Changed;
    let offer = gates.checks.is_empty() && !setup.suggestion.checks.is_empty();
    let dropped: Vec<&Check> = approved
        .filter(|_| changed)
        .map(|approved| {
            approved
                .checks
                .iter()
                .filter(|check| !gates.checks.contains(check))
                .collect()
        })
        .unwrap_or_default();
    let title = if gates.checks.is_empty() {
        "Add your own"
    } else {
        "Checks"
    };
    let rows = gates
        .checks
        .iter()
        .map(|check| {
            let unapproved =
                changed && approved.is_some_and(|approved| !approved.checks.contains(check));
            check_row(project, check, unapproved, cx)
        })
        .chain([add_row(view, project, cx)]);
    v_flex()
        .w_full()
        .gap(space::S8)
        .child(standing_card(project, standing, cx))
        .when(offer, |body| {
            body.child(suggested(project, &setup.suggestion.checks, cx))
        })
        .child(page::block(title, rows, cx))
        .when(!dropped.is_empty(), |body| {
            body.child(
                page::block(
                    "Approved earlier and still running",
                    plain_rows("dropped", dropped, cx),
                    cx,
                )
                .id(ids::CHECKS_STILL_RUNNING)
                .test_support(),
            )
        })
        .when(!gates.checks.is_empty(), |body| {
            body.child(page::block("Limits", limit_rows(project, gates, cx), cx))
        })
        .into_any_element()
}
