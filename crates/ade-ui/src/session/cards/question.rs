use std::sync::Arc;

use ade_core::{QuestionAnswer, RowLabel, TraceEvent, TracePayload, UserReply};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, SharedString, TestSupportExt, div, relative};

use super::super::SessionView;
use super::super::rows::{Line, line};
use super::title_row;
use crate::fill;
use crate::ids;
use crate::surface::Card as _;
use crate::theme::layout;
use crate::tokens::{radius, size, space};
use crate::widgets::{Idle as _, lit_primary, mono, row_icon};

const QUESTION: &str = "Question";

pub(in super::super) fn question(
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
            QuestionAnswer::Skipped => "Skipped".to_owned(),
        };
        let said = div()
            .flex_none()
            .max_w(relative(layout::NOTE_SHARE))
            .truncate()
            .text_color(cx.theme().foreground)
            .child(SharedString::from(chosen));
        return line(
            Line {
                id: ids::question_card(id),
                icon: IconName::MessageCircleQuestionMark,
                tint: None,
                label: RowLabel {
                    text: question.clone(),
                    ..RowLabel::default()
                },
                extra: Some(said.into_any_element()),
                toggle: None,
            },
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
        .child(title_row(
            div()
                .id(ids::question_mark(id))
                .child(
                    row_icon(IconName::MessageCircleQuestionMark)
                        .text_color(theme.muted_foreground),
                )
                .tooltip(|window, cx| Tooltip::new(QUESTION).build(window, cx)),
            question.clone(),
        ))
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
