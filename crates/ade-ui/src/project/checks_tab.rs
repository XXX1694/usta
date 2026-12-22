use ade_core::ProjectId;
use ade_project::{Check, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, SharedString, Stateful, TestSupportExt, div,
};

use super::ProjectView;
use super::limits::limit_rows;
use crate::cockpit::ProjectSetup;
use crate::folio::{blank, measure, slip};
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, press, size, space, width};
use crate::widgets::{Idle as _, dot, mono};
use crate::words::Words as _;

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

pub(super) fn asks(standing: Standing) -> bool {
    matches!(standing, Standing::Waiting | Standing::Changed)
}

fn verdict(project: ProjectId, standing: Standing, leaf: Leaf, cx: &Context<ProjectView>) -> Div {
    let theme = cx.theme();
    let text = words(standing);
    let approve = asks(standing);
    let revoke = matches!(standing, Standing::Approved | Standing::Changed);
    let title = div()
        .id(ids::CHECKS_STANDING)
        .type_title()
        .child(text.label)
        .test_support();
    let answers = h_flex()
        .gap(space::S2)
        .when(approve, |row| {
            row.child(
                Button::new(ids::CHECKS_APPROVE)
                    .label("Approve")
                    .commit(false, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.approve_checks(project, cx);
                    })),
            )
        })
        .when(revoke, |row| {
            row.child(
                Button::new(ids::CHECKS_REVOKE)
                    .label("Stop running them")
                    .word(theme.foreground, cx)
                    .when(!approve, |stop| stop.ml(-press::PAD))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.revoke_checks(project, cx);
                    })),
            )
        });
    let note = page::hint(text.note, cx);
    if approve {
        let body = slip(cx).child(title).child(note).child(answers);
        return leaf.row(None, body).pt(paper::SECTION);
    }
    let tone = if standing == Standing::Approved {
        theme.success
    } else {
        theme.muted_foreground
    };
    let sign = h_flex().h(size::HEADLINE).child(dot(tone));
    let (beside, within) = if leaf.annotated() {
        (Some(sign), None)
    } else {
        (None, Some(sign))
    };
    let body = v_flex()
        .w_full()
        .gap(space::S1)
        .child(h_flex().gap(space::S2).children(within).child(title))
        .child(note)
        .when(revoke, |body| body.child(answers));
    leaf.row(beside, body).pt(paper::SECTION)
}

fn check_line(id: ElementId, check: &Check, cx: &App) -> Stateful<Div> {
    page::entry(id)
        .gap(space::S3)
        .child(
            div()
                .flex_none()
                .w(width::FIELD)
                .truncate()
                .type_body()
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
    check_line(ids::check_row(&check.name), check, cx)
        .h(size::ROW_TWO)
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
                .mr(-space::ICON_EDGE)
                .tooltip("Remove this check")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remove_check(project, &name, cx);
                })),
        )
}

fn add_row(view: &ProjectView, project: ProjectId, cx: &Context<ProjectView>) -> Stateful<Div> {
    let fields = &view.forms.checks;
    let ready = fields.typed(cx).is_some();
    h_flex()
        .id(ids::CHECK_FORM)
        .w_full()
        .pt(measure::ROW)
        .gap(space::S3)
        .child(
            div()
                .w(width::FIELD)
                .flex_none()
                .child(blank(ids::CHECK_NAME, &fields.name)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(blank(ids::CHECK_COMMAND, &fields.command).code()),
        )
        .child(
            Button::new(ids::CHECK_ADD)
                .label("Add")
                .word(cx.theme().foreground, cx)
                .mr(-press::PAD)
                .idle(cx, !ready)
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
        .map(|check| check_line(ids::check_listed(scope, &check.name), check, cx))
        .collect()
}

fn suggested(project: ProjectId, checks: &[Check], leaf: Leaf, cx: &Context<ProjectView>) -> Div {
    let take = Button::new(ids::CHECKS_USE_SUGGESTED)
        .label("Use these checks")
        .word(cx.theme().foreground, cx)
        .ml(-press::PAD)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.use_suggested_checks(project, cx);
        }));
    let rows = page::ruled(plain_rows("suggested", checks, cx), cx);
    let body = v_flex()
        .w_full()
        .child(rows)
        .child(h_flex().pt(space::S2).child(take));
    page::chapter(leaf, "Suggested for this project", body, cx)
}

pub(super) fn checks_tab(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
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
    let rows = gates.checks.iter().map(|check| {
        let unapproved =
            changed && approved.is_some_and(|approved| !approved.checks.contains(check));
        check_row(project, check, unapproved, cx)
    });
    let own = v_flex()
        .w_full()
        .child(page::ruled(rows, cx))
        .child(add_row(view, project, cx));
    v_flex()
        .w_full()
        .child(verdict(project, standing, leaf, cx))
        .when(offer, |body| {
            body.child(suggested(project, &setup.suggestion.checks, leaf, cx))
        })
        .child(page::chapter(leaf, title, own, cx))
        .when(!dropped.is_empty(), |body| {
            body.child(
                page::section(
                    leaf,
                    "Approved earlier and still running",
                    plain_rows("dropped", dropped, cx),
                    cx,
                )
                .id(ids::CHECKS_STILL_RUNNING)
                .test_support(),
            )
        })
        .when(!gates.checks.is_empty(), |body| {
            body.child(page::section(
                leaf,
                "Limits",
                limit_rows(project, gates, cx),
                cx,
            ))
        })
        .into_any_element()
}
