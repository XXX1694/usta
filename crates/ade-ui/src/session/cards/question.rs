use std::borrow::Cow;
use std::sync::Arc;

use ade_core::asked::revealed;
use ade_core::{Picks, QuestionAnswer, TraceEvent, TracePayload, UserReply};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, FontWeight, HighlightStyle, Role, SharedString,
    StyledText, TestSupportExt, div,
};

use super::super::SessionView;
use super::super::entry;
use super::super::island::Part;
use super::super::sheet::Sheet;
use super::rest::not_yet;
use super::{Stands, below, beside, moved, slip, title_line};
use crate::emblem::emblem;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::phone::told;
use crate::tokens::{Type, press, radius, size, space};
use crate::widgets::{Idle as _, row_icon};
use crate::words::Words as _;

const ASKS: IconName = IconName::MessageCircleQuestionMark;

pub(in super::super) fn question(
    view: &SessionView,
    event: &Arc<TraceEvent>,
    sheet: Sheet,
    stands: Stands,
    cx: &Context<SessionView>,
) -> AnyElement {
    let TracePayload::Question {
        request_id,
        question,
        options,
        about,
        several,
        answer,
        ..
    } = &event.payload
    else {
        return div().into_any_element();
    };
    let id = event.id;
    let question = revealed(question);
    let options: Vec<Cow<'_, str>> = options.iter().map(|option| revealed(option)).collect();
    if let Some(answer) = answer {
        let said = said(&options, *answer, *several);
        let chosen = told::answer(said, *answer, event.settled_by());
        let theme = cx.theme();
        let text = SharedString::from(format!("{question}  {chosen}"));
        let answer = HighlightStyle {
            color: Some(theme.foreground),
            font_weight: Some(FontWeight::MEDIUM),
            ..HighlightStyle::default()
        };
        let from = text.len() - chosen.len();
        let whole = from..text.len();
        let body = div().child(StyledText::new(text).with_highlights([(whole, answer)]));
        return entry::answered(
            ids::question_card(id),
            id,
            ASKS,
            say::cards::asked(),
            body,
            sheet,
            cx,
        );
    }
    let Some(keys) = view.cards.options(id) else {
        return div().into_any_element();
    };
    let theme = cx.theme();
    let session_id = event.session_id;
    let choice = view.choice(id);
    let picks = view.picks(id);
    let is_marked = move |index: usize| match picks {
        Some(picks) => picks.has(index),
        None => choice == Some(index),
    };
    let elsewhere = event.waits_in_terminal();
    let sent = !elsewhere && view.has_replied(id);
    let is_shown = event.is_shown_elsewhere();
    let told_only = options.iter().enumerate().filter(|_| is_shown);
    let told_only = told_only.map(|(at, label)| {
        let about = about.get(at).map(|about| revealed(about));
        let about = about.filter(|about| !about.is_empty());
        option(label, about.as_deref(), None, false, cx)
    });
    let told_only: Vec<Div> = told_only.collect();
    let hover = fill::hover(cx);
    let in_terminal = !view.cockpit.read(cx).is_a_guest(session_id)
        && view.cockpit.read(cx).has_agent(session_id, cx);
    let skip = {
        let request_id = request_id.clone();
        cx.listener(move |this, click: &ClickEvent, window, cx| {
            let skipped = UserReply::Question {
                session_id,
                request_id: request_id.clone(),
                answer: QuestionAnswer::Skipped,
            };
            let told = (elsewhere && in_terminal)
                || this.reply_if_meant(id, Some(click), skipped, window, cx);
            if in_terminal && told {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_agent_terminal(window, cx));
            }
        })
    };
    let ink = match is_shown {
        true => theme.foreground,
        false => theme.muted_foreground,
    };
    let skip = Button::new(ids::question_action(id, "skip"))
        .word(ink, cx)
        .label(if in_terminal {
            say::cards::answer_in_terminal()
        } else {
            say::cards::skip()
        })
        .idle(cx, sent)
        .on_click(skip);
    let reply = picks.filter(|_| !elsewhere).map(|picks| {
        Button::new(ids::question_action(id, "reply"))
            .word(theme.foreground, cx)
            .label(say::cards::reply())
            .idle(cx, sent || picks.is_empty())
            .on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
                this.send_picks(id, Some(click), window, cx);
            }))
    });
    let is_below = stands == Stands::Below;
    let frame = match stands {
        Stands::InTheFeed => slip(!sent, cx),
        Stands::Below => below(),
    };
    let card = frame
        .id(ids::question_card(id))
        .role(Role::Group)
        .aria_label(question.to_string())
        .map(|slip| view.guarded(id, slip))
        .child(title_line(question.to_string()))
        .child(
            v_flex()
                .id(ids::question_options(id))
                .mx(-space::S2)
                .role(Role::Group)
                .opacity(not_yet(view.ready_share(id, cx)))
                .aria_label(question.to_string())
                .children(told_only)
                .children(options.iter().zip(&keys.options).enumerate().map(
                    |(index, (label, focus))| {
                        let stop = index == choice.unwrap_or_default();
                        let about = about.get(index).map(|about| revealed(about));
                        let about = about.filter(|about| !about.is_empty());
                        let spoken = match &about {
                            Some(about) => say::cards::label_and_about(label, about),
                            None => label.to_string(),
                        };
                        let is_cut = is_below && view.is_cut_below(Part::Answer(index));
                        option(label, about.as_deref(), Some(index), is_marked(index), cx)
                            .when(is_cut, |option| option.opacity(0.))
                            .id(ids::question_option(id, index))
                            .role(Role::Button)
                            .aria_label(spoken)
                            .aria_selected(is_marked(index))
                            .aria_position_in_set(index + 1)
                            .aria_size_of_set(options.len())
                            .cursor_pointer()
                            .hover(move |style| style.bg(hover))
                            .keyboard_ring(cx)
                            .kept_by_keyboard()
                            .on_click(cx.listener(move |this, click: &ClickEvent, window, cx| {
                                if is_cut && !click.is_keyboard() {
                                    this.bring_into_sight(Part::Answer(index));
                                    return cx.notify();
                                }
                                this.point_at(id, index, window, cx);
                                if picks.is_some() {
                                    this.pick(id, index, Some(click), cx);
                                } else if !click.is_keyboard() {
                                    this.answer(id, Some(click), window, cx);
                                }
                            }))
                            .children(is_below.then(|| view.sight_of(id, Part::Answer(index))))
                            .test_support()
                            .track_focus(&focus.clone().tab_stop(stop && !sent))
                    },
                )),
        )
        .when(elsewhere && in_terminal, |card| {
            card.child(moved(ids::question_action(id, "moved"), is_shown, cx))
        })
        .child(
            h_flex()
                .relative()
                .w_full()
                .when(is_below && view.is_cut_below(Part::Acts), |acts| {
                    acts.opacity(0.)
                })
                .ml(-press::PAD)
                .children(reply)
                .child(skip)
                .children(is_below.then(|| view.sight_of(id, Part::Acts))),
        )
        .on_key_down(cx.listener(move |this, event, window, cx| {
            this.question_key(id, event, window, cx);
        }))
        .test_support()
        .track_focus(&keys.card);
    let sign = emblem(
        ids::emblem(id),
        ASKS,
        say::crew::asks_you(),
        size::HEADLINE.px(),
        cx.theme().muted_foreground,
    );
    let sign = sign.into_any_element();
    sheet
        .row(beside(event, sign, sheet, cx), card)
        .into_any_element()
}

fn said(options: &[Cow<'_, str>], answer: QuestionAnswer, several: Option<Picks>) -> String {
    let named = |index: usize| {
        let named = options.get(index).map(|option| option.to_string());
        named.unwrap_or_else(|| say::cards::option(index + 1))
    };
    match (answer, several.filter(|picks| !picks.is_empty())) {
        (QuestionAnswer::Skipped, _) => say::cards::skipped().to_owned(),
        (QuestionAnswer::Chosen { .. }, Some(picks)) => {
            let all: Vec<String> = picks.indices().map(named).collect();
            all.join(", ")
        }
        (QuestionAnswer::Chosen { index }, None) => named(index),
    }
}

pub(crate) fn option(
    label: &str,
    about: Option<&str>,
    index: Option<usize>,
    chosen: bool,
    cx: &App,
) -> Div {
    let about = about.map(|about| {
        div()
            .type_body()
            .font_weight(FontWeight::NORMAL)
            .text_color(cx.theme().muted_foreground)
            .child(SharedString::from(about.to_owned()))
    });
    let theme = cx.theme();
    h_flex()
        .relative()
        .w_full()
        .items_start()
        .py(space::S2)
        .px(space::S2)
        .gap(space::S3)
        .type_prose()
        .rounded(radius::MD)
        .when(chosen, |row| row.font_weight(FontWeight::MEDIUM))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(SharedString::from(label.to_owned()))
                .children(about),
        )
        .children(chosen.then(|| {
            h_flex()
                .flex_none()
                .h(size::PROSE_LINE)
                .child(row_icon(IconName::Check).text_color(theme.ring))
        }))
        .children(index.map(|index| {
            h_flex()
                .flex_none()
                .h(size::PROSE_LINE)
                .w(size::DIGIT)
                .type_note()
                .text_color(fill::idle(cx))
                .child(SharedString::from((index + 1).to_string()))
        }))
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use ade_core::{Picks, QuestionAnswer};

    use super::said;

    #[test]
    fn what_was_answered_names_every_answer() {
        let options = ["Lint", "Tests", "Docs"].map(Cow::Borrowed);
        let first = |index| QuestionAnswer::Chosen { index };
        let several = |places: &[usize]| Some(places.iter().copied().collect::<Picks>());
        assert_eq!(said(&options, first(0), several(&[2, 0])), "Lint, Docs");
        assert_eq!(
            said(&options, first(1), several(&[1, 5])),
            "Tests, option 6"
        );
        assert_eq!(said(&options, first(1), None), "Tests");
        assert_eq!(said(&options, first(1), several(&[])), "Tests");
        assert_eq!(
            said(&options, QuestionAnswer::Skipped, several(&[1])),
            "Skipped"
        );
    }
}
