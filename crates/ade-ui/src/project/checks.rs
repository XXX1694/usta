use crate::widgets::Idle as _;
use ade_core::ProjectId;
use ade_project::{Check, Gates, Standing};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Entity, SharedString, TestSupportExt, Window, div};

use super::limits::limits;
use super::{ProjectView, command_input, field, input, written};
use crate::cockpit::{ProjectSetup, Saved};
use crate::ids;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{dot, mono, section_label};

const NOT_APPROVED: &str = "not approved";

pub(super) struct CheckFields {
    name: Entity<InputState>,
    command: Entity<InputState>,
}

impl CheckFields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<ProjectView>) -> Self {
        Self {
            name: field("Name, such as tests", window, cx),
            command: field("Command, such as cargo test", window, cx),
        }
    }

    fn typed(&self, cx: &App) -> Option<Check> {
        let (name, command) = (written(&self.name, cx), written(&self.command, cx));
        (!name.is_empty() && !command.is_empty()).then(|| Check::new(name, command))
    }

    fn is_blank(&self, cx: &App) -> bool {
        written(&self.name, cx).is_empty() && written(&self.command, cx).is_empty()
    }

    fn write(&self, name: &str, command: &str, window: &mut Window, cx: &mut Context<ProjectView>) {
        for (state, text) in [(&self.name, name), (&self.command, command)] {
            state.update(cx, |state, cx| {
                state.set_value(text.to_owned(), window, cx);
            });
        }
    }
}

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

impl ProjectView {
    fn change_checks(
        &mut self,
        project: ProjectId,
        change: impl FnOnce(&mut Gates) + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Saved {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.change_checks(project, false, change, cx)
        })
    }

    pub fn add_check(&mut self, project: ProjectId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(check) = self.forms.checks.typed(cx) else {
            return;
        };
        self.forms.checks.write("", "", window, cx);
        let added = check.clone();
        let saved = self.change_checks(project, |gates| gates.checks.push(added), cx);
        cx.spawn_in(window, async move |this, cx| {
            if saved.await.unwrap_or_default() {
                return;
            }
            this.update_in(cx, |this, window, cx| {
                this.give_back(project, &check, window, cx);
            })
            .ok();
        })
        .detach();
    }

    fn give_back(
        &mut self,
        project: ProjectId,
        check: &Check,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(forms) = self.forms_of(project)
            && forms.checks.is_blank(cx)
        {
            forms.checks.write(&check.name, &check.run, window, cx);
        }
    }

    pub fn remove_check(&mut self, project: ProjectId, name: &str, cx: &mut Context<Self>) {
        let name = name.to_owned();
        self.change_checks(
            project,
            move |gates| gates.checks.retain(|check| check.name != name),
            cx,
        );
    }

    pub fn set_retries(&mut self, project: ProjectId, retries: u32, cx: &mut Context<Self>) {
        self.change_checks(project, move |gates| gates.retries = retries, cx);
    }

    pub fn set_time_limit(&mut self, project: ProjectId, seconds: u64, cx: &mut Context<Self>) {
        self.change_checks(project, move |gates| gates.timeout_seconds = seconds, cx);
    }

    pub fn use_suggested_checks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(setup) = self.cockpit.read(cx).setup(project) else {
            return;
        };
        let suggested = setup.suggestion.checks.clone();
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.change_checks(project, true, |gates| gates.checks = suggested, cx)
        });
    }

    pub fn approve_checks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(setup) = self.cockpit.read(cx).setup(project).cloned() else {
            return;
        };
        let seen = setup.config.gates.clone();
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.approve_checks(project, seen, cx));
    }

    pub fn revoke_checks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.revoke_checks(project, cx));
    }
}

fn standing_row(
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
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(
            h_flex()
                .gap(space::S2)
                .child(
                    h_flex()
                        .id(ids::CHECKS_STANDING)
                        .flex_1()
                        .min_w_0()
                        .gap(space::S2)
                        .child(dot(tone))
                        .child(div().font_medium().child(text.label))
                        .test_support(),
                )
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
        .child(
            div()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(text.note),
        )
}

fn check_line(check: &Check, cx: &App) -> Div {
    h_flex()
        .flex_1()
        .min_w_0()
        .items_start()
        .gap(space::S3)
        .child(
            div()
                .flex_none()
                .font_medium()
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
) -> impl IntoElement {
    let theme = cx.theme();
    let name = check.name.clone();
    h_flex()
        .id(ids::check_row(&check.name))
        .min_h(size::ROW_XL)
        .py(space::S1)
        .gap(space::S2)
        .border_b_1()
        .border_color(theme.border)
        .child(check_line(check, cx))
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
                .tooltip("Remove this check")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remove_check(project, &name, cx);
                })),
        )
        .test_support()
}

fn suggested(project: ProjectId, checks: &[Check], cx: &Context<ProjectView>) -> impl IntoElement {
    v_flex()
        .w_full()
        .gap(space::S2)
        .child(section_label("Suggested for this project", cx))
        .children(
            checks
                .iter()
                .map(|check| h_flex().min_h(size::ROW).child(check_line(check, cx))),
        )
        .child(
            h_flex().child(
                Button::new(ids::CHECKS_USE_SUGGESTED)
                    .primary()
                    .label("Use these checks")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.use_suggested_checks(project, cx);
                    })),
            ),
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
    let offer = gates.checks.is_empty() && !setup.suggestion.checks.is_empty();
    let dropped: Vec<&Check> = approved
        .map(|approved| {
            approved
                .checks
                .iter()
                .filter(|check| !gates.checks.contains(check))
                .collect()
        })
        .unwrap_or_default();
    v_flex()
        .w_full()
        .gap(space::S5)
        .child(standing_row(project, standing, cx))
        .when(!gates.checks.is_empty(), |body| {
            body.child(v_flex().w_full().children(gates.checks.iter().map(|check| {
                let unapproved = standing == Standing::Changed
                    && approved.is_some_and(|approved| !approved.checks.contains(check));
                check_row(project, check, unapproved, cx)
            })))
        })
        .when(
            standing == Standing::Changed && !dropped.is_empty(),
            |body| {
                body.child(
                    v_flex()
                        .id(ids::CHECKS_STILL_RUNNING)
                        .w_full()
                        .gap(space::S2)
                        .child(section_label("Approved earlier and still running", cx))
                        .children(
                            dropped.iter().map(|check| {
                                h_flex().min_h(size::ROW).child(check_line(check, cx))
                            }),
                        )
                        .test_support(),
                )
            },
        )
        .child(
            h_flex()
                .w_full()
                .gap(space::S2)
                .child(
                    div()
                        .w(width::FIELD)
                        .flex_none()
                        .child(input(ids::CHECK_NAME, &view.forms.checks.name)),
                )
                .child(div().flex_1().min_w_0().child(command_input(
                    ids::CHECK_COMMAND,
                    &view.forms.checks.command,
                    cx,
                )))
                .child(
                    Button::new(ids::CHECK_ADD)
                        .outline()
                        .label("Add")
                        .idle(cx, view.forms.checks.typed(cx).is_none())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.add_check(project, window, cx);
                        })),
                ),
        )
        .when(!gates.checks.is_empty(), |body| {
            body.child(limits(project, gates, cx))
        })
        .when(offer, |body| {
            body.child(suggested(project, &setup.suggestion.checks, cx))
        })
        .into_any_element()
}
