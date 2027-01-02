use ade_core::ProjectId;
use ade_core::asked::revealed;
use ade_project::{Check, Standing};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, SharedString, Stateful, TestSupportExt, div, relative,
};

use super::ProjectView;
use super::limits::limit_rows;
use crate::cockpit::ProjectSetup;
use crate::fill;
use crate::folio::{blank, measure, slip};
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, leaf as paper, press, size, space, width};
use crate::widgets::{Idle as _, dot, mono};
use crate::words::Words as _;

const NAME_MOST: f32 = 0.5;
const TOLD_WHOLE_FROM: usize = 20;

pub(super) fn asks(standing: Standing) -> bool {
    matches!(standing, Standing::Waiting | Standing::Changed)
}

fn approve(project: ProjectId, cx: &Context<ProjectView>) -> Button {
    Button::new(ids::CHECKS_APPROVE)
        .label(say::project::approve())
        .commit(false, cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.approve_checks(project, cx);
        }))
}

fn turn_off(project: ProjectId, cx: &Context<ProjectView>) -> Button {
    Button::new(ids::CHECKS_REVOKE)
        .label(say::project::turn_off())
        .word(cx.theme().foreground, cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.revoke_checks(project, cx);
        }))
}

fn headline(text: &'static str) -> impl IntoElement + use<> {
    div()
        .id(ids::CHECKS_STANDING)
        .type_title()
        .child(text)
        .test_support()
}

fn asking(project: ProjectId, standing: Standing, leaf: Leaf, cx: &Context<ProjectView>) -> Div {
    let changed = standing == Standing::Changed;
    let (title, note) = if changed {
        (
            say::project::changed_since_you_approved(),
            say::project::version_you_approved_still(),
        )
    } else {
        (
            say::project::approve_these_checks(),
            say::project::they_came_with_project(),
        )
    };
    let answers = h_flex()
        .gap(space::S2)
        .child(approve(project, cx))
        .when(changed, |row| row.child(turn_off(project, cx)));
    let body = slip(cx)
        .child(headline(title))
        .child(page::hint(note, cx))
        .child(answers);
    leaf.row(body).pt(paper::SECTION)
}

fn running(project: ProjectId, leaf: Leaf, cx: &Context<ProjectView>) -> Div {
    let sign = h_flex().h(size::ROW).child(dot(cx.theme().success));
    let body = h_flex()
        .w_full()
        .gap(space::S2)
        .child(sign)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(headline(say::project::run_when_agent_finishes())),
        )
        .child(turn_off(project, cx).mr(-press::PAD));
    leaf.row(body).pt(paper::SECTION)
}

fn verdict(
    project: ProjectId,
    standing: Standing,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> Option<Div> {
    match standing {
        Standing::NoChecks => None,
        Standing::Waiting | Standing::Changed => Some(asking(project, standing, leaf, cx)),
        Standing::Approved => Some(running(project, leaf, cx)),
    }
}

fn name_of(id: ElementId, check: &Check) -> Stateful<Div> {
    let name = SharedString::from(revealed(&check.name).into_owned());
    let is_long = name.chars().count() > TOLD_WHOLE_FROM;
    let told = name.clone();
    div()
        .id(id)
        .flex_none()
        .min_w(width::FIELD)
        .max_w(relative(NAME_MOST))
        .truncate()
        .type_body()
        .child(name)
        .when(is_long, |it| {
            it.tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
        })
}

fn check_line(id: ElementId, check: &Check, cx: &App) -> Stateful<Div> {
    let command = revealed(&check.run).into_owned();
    page::entry(id)
        .gap(space::S3)
        .child(name_of(ids::check_name(&check.name), check))
        .child(
            mono(command.clone(), cx)
                .id(ids::check_command(&check.name))
                .aria_label(command)
                .flex_1()
                .min_w_0()
                .text_color(cx.theme().muted_foreground)
                .test_support(),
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
        .min_h(size::ROW_TWO)
        .when(unapproved, |row| {
            row.child(
                div()
                    .flex_none()
                    .type_meta()
                    .text_color(fill::waiting_word(cx))
                    .child(say::project::not_approved()),
            )
        })
        .child(
            Button::new(ids::check_remove(&check.name))
                .ghost()
                .icon(IconName::X)
                .text_color(theme.muted_foreground)
                .mr(-space::ICON_EDGE)
                .tooltip(say::project::remove())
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
                .child(blank(ids::CHECK_NAME, &fields.name).named(say::project::name_of_check())),
        )
        .child(
            div().flex_1().min_w_0().child(
                blank(ids::CHECK_COMMAND, &fields.command)
                    .named(say::project::command_of_check())
                    .code(),
            ),
        )
        .child(
            Button::new(ids::CHECK_ADD)
                .label(say::project::add())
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
        .label(say::project::use_all())
        .word(cx.theme().foreground, cx)
        .ml(-press::PAD)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.use_suggested_checks(project, cx);
        }));
    let rows = page::listed(plain_rows("suggested", checks, cx));
    let body = v_flex()
        .w_full()
        .child(rows)
        .child(h_flex().pt(space::S2).child(take));
    page::chapter(leaf, say::project::suggested(), body, cx)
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
    let rows = gates.checks.iter().map(|check| {
        let unapproved =
            changed && approved.is_some_and(|approved| !approved.checks.contains(check));
        check_row(project, check, unapproved, cx)
    });
    let own = v_flex()
        .w_full()
        .child(page::listed(rows))
        .child(add_row(view, project, cx));
    let own_title = match gates.checks.is_empty() {
        true => say::project::they_run_when_the_agent_finishes(),
        false => say::project::checks(),
    };
    v_flex()
        .w_full()
        .children(verdict(project, standing, leaf, cx))
        .when(offer, |body| {
            body.child(suggested(project, &setup.suggestion.checks, leaf, cx))
        })
        .child(page::chapter(leaf, own_title, own, cx))
        .when(!dropped.is_empty(), |body| {
            body.child(
                page::section(
                    leaf,
                    say::project::still_running(),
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
                say::project::limits(),
                limit_rows(project, gates, cx),
                cx,
            ))
        })
        .into_any_element()
}
