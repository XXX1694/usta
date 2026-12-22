use crate::surface::Card as _;
use crate::widgets::Idle as _;
use std::sync::Arc;

use ade_core::{PermissionDecision, QuestionAnswer, RowLabel, TraceEvent, TracePayload, UserReply};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use super::items::head;
use crate::code::code_block;
use crate::detail::{DetailLine, LineTone};
use crate::fill;
use crate::ids;
use crate::status::agent_name;
use crate::syntax::Lang;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::{lit_primary, mono, row_icon};

const SHELL_TOOL: &str = "Bash";
const QUESTION: &str = "Question";

fn decision_word(decision: PermissionDecision) -> &'static str {
    match decision {
        PermissionDecision::AllowOnce => "Allowed",
        PermissionDecision::AllowAlways => "Always allowed",
        PermissionDecision::Deny => "Denied",
        PermissionDecision::Cancelled => "Cancelled",
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Asker {
    name: String,
    task: Option<String>,
}

impl Asker {
    fn of(event: &TraceEvent, main: &str, launch: Option<&TraceEvent>) -> Self {
        match event.subagent() {
            Some(kind) => Self {
                name: format!("Subagent {kind}"),
                task: launch.map(|launch| launch.summary.clone()),
            },
            None => Self {
                name: main.to_owned(),
                task: None,
            },
        }
    }
}

pub(super) fn permission(
    view: &SessionView,
    event: &Arc<TraceEvent>,
    cx: &Context<SessionView>,
) -> AnyElement {
    let TracePayload::Permission {
        request_id,
        tool,
        detail,
        decision,
    } = &event.payload
    else {
        return div().into_any_element();
    };
    let id = event.id;
    if let Some(decision) = decision {
        let allowed = matches!(
            decision,
            PermissionDecision::AllowOnce | PermissionDecision::AllowAlways
        );
        return head(
            ids::permission_card(id),
            if allowed {
                IconName::ShieldCheck
            } else {
                IconName::ShieldAlert
            },
            None,
            RowLabel {
                text: decision_word(*decision).to_owned(),
                code: Some(detail.clone()),
                note: None,
            }
            .signed(event.subagent()),
            None,
            None,
            cx,
        );
    }
    let theme = cx.theme();
    let session_id = event.session_id;
    let sent = view.has_replied(id);
    let state = view.cockpit.read(cx).state();
    let main = state
        .session(session_id)
        .map_or("The agent", |session| agent_name(session.agent));
    let launch = event
        .parent_id
        .and_then(|launch| state.timeline(session_id)?.event(launch));
    let Asker { name, task } = Asker::of(event, main, launch.map(Arc::as_ref));
    let decide = |decision: PermissionDecision| {
        let request_id = request_id.clone();
        cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.reply(
                id,
                UserReply::Permission {
                    session_id,
                    request_id: request_id.clone(),
                    decision,
                },
                cx,
            );
        })
    };
    v_flex()
        .id(ids::permission_card(id))
        .w_full()
        .my(space::S4)
        .gap(space::S3)
        .waiting_card(!sent, cx)
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap(space::S2)
                .child(row_icon(IconName::Shield).text_color(theme.muted_foreground))
                .child(
                    v_flex()
                        .min_w_0()
                        .child(
                            div()
                                .font_medium()
                                .child(SharedString::from(format!("{name} wants to use {tool}"))),
                        )
                        .children(task.map(|task| {
                            div()
                                .id(ids::permission_action(id, "task"))
                                .truncate()
                                .type_meta()
                                .text_color(theme.muted_foreground)
                                .child(SharedString::from(task))
                                .test_support()
                        })),
                ),
        )
        .child(code_block(
            &[DetailLine::new(detail, LineTone::Plain)],
            (tool == SHELL_TOOL).then_some(Lang::Shell),
            cx,
        ))
        .child(
            h_flex()
                .gap(space::S2)
                .child(lit_primary(
                    Button::new(ids::permission_action(id, "allow"))
                        .primary()
                        .label("Allow")
                        .idle_solid(cx, sent)
                        .on_click(decide(PermissionDecision::AllowOnce)),
                    !sent,
                    cx,
                ))
                .child(
                    Button::new(ids::permission_action(id, "always"))
                        .outline()
                        .label("Allow always")
                        .idle(cx, sent)
                        .on_click(decide(PermissionDecision::AllowAlways)),
                )
                .child(
                    Button::new(ids::permission_action(id, "deny"))
                        .ghost()
                        .label("Deny")
                        .idle(cx, sent)
                        .on_click(decide(PermissionDecision::Deny)),
                ),
        )
        .test_support()
        .into_any_element()
}

pub(super) fn question(
    view: &SessionView,
    event: &Arc<TraceEvent>,
    cx: &Context<SessionView>,
) -> AnyElement {
    let TracePayload::Question {
        request_id,
        question,
        options,
        answer,
    } = &event.payload
    else {
        return div().into_any_element();
    };
    let id = event.id;
    if let Some(answer) = answer {
        let chosen = match answer {
            QuestionAnswer::Chosen { index } => options
                .get(*index)
                .cloned()
                .unwrap_or_else(|| format!("option {}", index + 1)),
            QuestionAnswer::Skipped => "skipped".to_owned(),
        };
        return head(
            ids::question_card(id),
            IconName::MessageCircleQuestionMark,
            None,
            RowLabel {
                text: question.clone(),
                code: None,
                note: Some(chosen),
            },
            None,
            None,
            cx,
        );
    }
    let theme = cx.theme();
    let session_id = event.session_id;
    let choice = view.choice(id);
    let sent = view.has_replied(id);
    let (active, hover) = (fill::selected(cx), fill::hover(cx));
    let in_terminal = view
        .cockpit
        .read(cx)
        .terminals()
        .read(cx)
        .running_agent(session_id, cx)
        .is_some();
    let skip = {
        let request_id = request_id.clone();
        cx.listener(move |this, _: &ClickEvent, window, cx| {
            let skipped = UserReply::Question {
                session_id,
                request_id: request_id.clone(),
                answer: QuestionAnswer::Skipped,
            };
            this.reply(id, skipped, cx);
            if in_terminal {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
            }
        })
    };
    let answer_with = |answer: QuestionAnswer| {
        let request_id = request_id.clone();
        cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.reply(
                id,
                UserReply::Question {
                    session_id,
                    request_id: request_id.clone(),
                    answer,
                },
                cx,
            );
        })
    };
    v_flex()
        .id(ids::question_card(id))
        .w_full()
        .my(space::S4)
        .gap(space::S2)
        .waiting_card(!sent, cx)
        .child(
            h_flex()
                .w_full()
                .items_start()
                .gap(space::S2)
                .child(
                    div()
                        .id(ids::question_mark(id))
                        .flex_none()
                        .pt(space::S0_5)
                        .child(
                            row_icon(IconName::MessageCircleQuestionMark)
                                .text_color(theme.muted_foreground),
                        )
                        .tooltip(|window, cx| Tooltip::new(QUESTION).build(window, cx)),
                )
                .child(
                    div()
                        .min_w_0()
                        .font_medium()
                        .child(SharedString::from(question.clone())),
                ),
        )
        .child(
            v_flex()
                .gap(space::S0_5)
                .children(options.iter().enumerate().map(|(index, option)| {
                    let selected = choice == Some(index);
                    h_flex()
                        .id(ids::question_option(id, index))
                        .w_full()
                        .min_h(size::ROW_LG)
                        .px(space::S2)
                        .gap(space::S2)
                        .rounded(radius::MD)
                        .cursor_pointer()
                        .when(selected, |row| row.bg(active))
                        .hover(move |style| style.bg(hover))
                        .on_click(cx.listener(move |this, _, _, cx| this.choose(id, index, cx)))
                        .child(mono((index + 1).to_string(), cx).flex_none().text_color(
                            if selected {
                                theme.primary
                            } else {
                                theme.muted_foreground
                            },
                        ))
                        .child(div().min_w_0().child(SharedString::from(option.clone())))
                        .test_support()
                })),
        )
        .child(
            h_flex()
                .justify_end()
                .gap(space::S2)
                .child(
                    Button::new(ids::question_action(id, "skip"))
                        .ghost()
                        .label(if in_terminal {
                            "Answer in terminal"
                        } else {
                            "Skip"
                        })
                        .idle(cx, sent)
                        .on_click(skip),
                )
                .when(!options.is_empty(), |row| {
                    let ready = !sent && choice.is_some();
                    let continuing = Button::new(ids::question_action(id, "continue"))
                        .primary()
                        .label("Continue")
                        .idle_solid(cx, !ready)
                        .on_click(answer_with(QuestionAnswer::Chosen {
                            index: choice.unwrap_or_default(),
                        }));
                    row.child(lit_primary(continuing, ready, cx))
                }),
        )
        .test_support()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ade_core::{EventId, SessionId, Stage, TraceKind};

    #[test]
    fn a_card_says_which_subagent_asks() {
        let session = SessionId::new();
        let row = |agent: &str, kind, summary: &str| {
            TraceEvent::new(session, Stage::Direct, agent, kind, summary)
        };
        let launch = row("claude", TraceKind::Subagent, "Add the sub function");
        let own = row("claude", TraceKind::Permission, "Bash");
        let theirs = row("Explore", TraceKind::Permission, "Bash").with_parent(launch.id);
        let lost = row("Explore", TraceKind::Permission, "Bash").with_parent(EventId::new());
        let asker = |event: &TraceEvent, launch| {
            let Asker { name, task } = Asker::of(event, "Claude Code", launch);
            (name, task.unwrap_or_default())
        };
        assert_eq!(asker(&own, None), ("Claude Code".to_owned(), String::new()));
        assert_eq!(
            asker(&theirs, Some(&launch)),
            (
                "Subagent Explore".to_owned(),
                "Add the sub function".to_owned()
            )
        );
        assert_eq!(
            asker(&lost, None),
            ("Subagent Explore".to_owned(), String::new())
        );
    }
}
