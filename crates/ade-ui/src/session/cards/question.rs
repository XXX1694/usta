use std::sync::Arc;

use ade_core::{QuestionAnswer, RowLabel, TraceEvent, TracePayload, UserReply};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Role, SharedString, TestSupportExt, div, relative,
};

use super::super::SessionView;
use super::super::rows::{Line, line};
use super::{footer, frame, moved, title_row};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::{Idle as _, row_icon};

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
    let Some(keys) = view.cards.options(id) else {
        return div().into_any_element();
    };
    let theme = cx.theme();
    let session_id = event.session_id;
    let choice = view.choice(id);
    let elsewhere = event.waits_in_terminal();
    let sent = !elsewhere && view.has_replied(id);
    let hover = fill::hover(cx);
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
            if !(elsewhere && in_terminal) {
                this.reply(id, skipped, window, cx);
            }
            if in_terminal {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_agent_terminal(window, cx));
            }
        })
    };
    let actions = {
        let skip = Button::new(ids::question_action(id, "skip"))
            .ghost()
            .label(if in_terminal {
                "Answer in terminal"
            } else {
                "Skip"
            })
            .idle(cx, sent)
            .on_click(skip);
        let ready = !sent && choice.is_some();
        let go_on = (!options.is_empty()).then(|| {
            Button::new(ids::question_action(id, "continue"))
                .primary()
                .label("Continue")
                .idle_solid(cx, !ready)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.answer(id, window, cx);
                }))
        });
        std::iter::once(skip).chain(go_on)
    };
    frame(!sent, cx)
        .id(ids::question_card(id))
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
                .id(ids::question_options(id))
                .mx(-space::S2)
                .gap(space::S0_5)
                .role(Role::RadioGroup)
                .aria_label(question.clone())
                .children(options.iter().zip(&keys.options).enumerate().map(
                    |(index, (label, focus))| {
                        let stop = index == choice.unwrap_or_default();
                        option(label, index, choice == Some(index), cx)
                            .id(ids::question_option(id, index))
                            .role(Role::RadioButton)
                            .aria_label(label.clone())
                            .aria_toggled((choice == Some(index)).into())
                            .aria_position_in_set(index + 1)
                            .aria_size_of_set(options.len())
                            .cursor_pointer()
                            .hover(move |style| style.bg(hover))
                            .keyboard_ring(cx)
                            .kept_by_keyboard()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.point_at(id, index, window, cx);
                            }))
                            .test_support()
                            .track_focus(&focus.clone().tab_stop(stop && !sent))
                    },
                )),
        )
        .when(elsewhere && in_terminal, |card| {
            card.child(moved(ids::question_action(id, "moved"), cx))
        })
        .child(footer(actions))
        .on_key_down(cx.listener(move |this, event, window, cx| {
            this.question_key(id, event, window, cx);
        }))
        .test_support()
        .track_focus(&keys.card)
        .into_any_element()
}

pub(crate) fn option(label: &str, index: usize, chosen: bool, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .min_h(size::ROW_LG)
        .py(space::S1)
        .px(space::ICON_EDGE)
        .gap(space::ICON_EDGE)
        .rounded(radius::MD)
        .when(chosen, |row| row.bg(fill::selected(cx)))
        .child(
            h_flex()
                .flex_none()
                .size(size::KEY)
                .justify_center()
                .rounded(radius::MD)
                .border_1()
                .border_color(if chosen {
                    theme.foreground
                } else {
                    theme.input
                })
                .type_caption()
                .font_family(theme.mono_font_family.clone())
                .text_color(if chosen {
                    theme.foreground
                } else {
                    theme.muted_foreground
                })
                .child(SharedString::from((index + 1).to_string())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(SharedString::from(label.to_owned())),
        )
}
