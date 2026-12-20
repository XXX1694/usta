use std::sync::Arc;

use ade_core::{PermissionDecision, QuestionAnswer, RowLabel, TraceEvent, TracePayload, UserReply};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use super::items::head;
use crate::code::code_block;
use crate::detail::{DetailLine, LineTone};
use crate::ids;
use crate::status::agent_name;
use crate::syntax::Lang;
use crate::tokens::glow;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::{lit_primary, mono, row_icon, waiting_border};

const SHELL_TOOL: &str = "Bash";

fn decision_word(decision: PermissionDecision) -> &'static str {
    match decision {
        PermissionDecision::AllowOnce => "Allowed",
        PermissionDecision::AllowAlways => "Always allowed",
        PermissionDecision::Deny => "Denied",
        PermissionDecision::Cancelled => "Cancelled",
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
            },
            None,
            None,
            cx,
        );
    }
    let theme = cx.theme();
    let session_id = event.session_id;
    let sent = view.has_replied(id);
    let agent = view
        .cockpit
        .read(cx)
        .state()
        .session(session_id)
        .map_or("The agent", |session| agent_name(session.agent));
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
        .p(space::S3)
        .gap(space::S3)
        .rounded(radius::LG)
        .border_1()
        .border_color(waiting_border(!sent, cx))
        .bg(theme.background)
        .when(!sent, |card| card.shadow(glow(theme.ring)))
        .child(
            h_flex()
                .gap(space::S2)
                .child(row_icon(IconName::Shield).text_color(theme.muted_foreground))
                .child(
                    div()
                        .font_medium()
                        .child(SharedString::from(format!("{agent} wants to use {tool}"))),
                ),
        )
        .child(code_block(
            &[DetailLine {
                text: detail.clone(),
                tone: LineTone::Plain,
            }],
            (tool == SHELL_TOOL).then_some(Lang::Shell),
            cx,
        ))
        .child(
            h_flex()
                .gap(space::S2)
                .child(lit_primary(
                    Button::new(ids::permission_action(id, "allow"))
                        .primary()
                        .small()
                        .label("Allow")
                        .disabled(sent)
                        .on_click(decide(PermissionDecision::AllowOnce)),
                    !sent,
                    cx,
                ))
                .child(
                    Button::new(ids::permission_action(id, "always"))
                        .outline()
                        .small()
                        .label("Allow always")
                        .disabled(sent)
                        .on_click(decide(PermissionDecision::AllowAlways)),
                )
                .child(
                    Button::new(ids::permission_action(id, "deny"))
                        .ghost()
                        .small()
                        .label("Deny")
                        .disabled(sent)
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
    let active = theme.accent;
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
        .p(space::S3)
        .gap(space::S2)
        .rounded(radius::LG)
        .border_1()
        .border_color(waiting_border(!sent, cx))
        .bg(theme.background)
        .when(!sent, |card| card.shadow(glow(theme.ring)))
        .child(
            v_flex()
                .gap(space::S1)
                .child(
                    div()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child("Question"),
                )
                .child(
                    div()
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
                        .hover(move |style| style.bg(active))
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
                        .small()
                        .label(if in_terminal {
                            "Answer in terminal"
                        } else {
                            "Skip"
                        })
                        .disabled(sent)
                        .on_click(skip),
                )
                .when(!options.is_empty(), |row| {
                    row.child(
                        Button::new(ids::question_action(id, "continue"))
                            .primary()
                            .small()
                            .label("Continue")
                            .disabled(sent || choice.is_none())
                            .on_click(answer_with(QuestionAnswer::Chosen {
                                index: choice.unwrap_or_default(),
                            })),
                    )
                }),
        )
        .test_support()
        .into_any_element()
}
