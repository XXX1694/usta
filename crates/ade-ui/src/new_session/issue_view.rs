use ade_core::Lack;
use ade_core::forge::Standing;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, div};

use super::NewSessionForm;
use super::issue::{Found, Sighted};
use crate::cockpit::TakenIssue;
use crate::fault::{Errand, Mend};
use crate::folio::labelled;
use crate::forge::sign_in_beside_its_name;
use crate::ids;
use crate::page::hint;
use crate::theme::layout;
use crate::tokens::{Type, press, space};
use crate::widgets::plain;
use crate::words::Words as _;

fn told(sighted: &Sighted) -> Option<String> {
    let number = sighted.id.number;
    let server = sighted.id.repo.kind.name();
    Some(match &sighted.found {
        Found::Awaited | Found::Here(_) => return None,
        Found::Reading => say::issue::reading(number),
        Found::Elsewhere(repo) => say::issue::elsewhere(&repo.path),
        Found::Missing(lack) => match lack {
            Lack::NoProgram | Lack::NoSignIn | Lack::SignInExpired => {
                say::issue::not_signed_in(server)
            }
            Lack::Offline => say::issue::no_connection().to_owned(),
            Lack::NotSeen { .. } => say::issue::not_there(number),
            _ => say::issue::no_answer(server),
        },
    })
}

fn line(words: String, cx: &App) -> Div {
    let line = div().type_meta().text_color(cx.theme().muted_foreground);
    line.child(plain(words.into()))
}

fn is_long(text: &str) -> bool {
    let letters = layout::ISSUE_LINES * layout::ISSUE_LETTERS;
    text.lines().count() > layout::ISSUE_LINES || text.chars().count() > letters
}

fn text_of(taken: &TakenIssue, shows_whole: bool) -> impl IntoElement + use<> {
    let text = SharedString::from(taken.body.text.clone());
    let text = div().w_full().type_body().child(plain(text));
    div()
        .id(ids::NEW_SESSION_ISSUE_TEXT)
        .w_full()
        .map(|place| match shows_whole {
            true => place
                .max_h(layout::ISSUE_ROOM)
                .overflow_y_scroll()
                .child(text),
            false => place.child(text.line_clamp(layout::ISSUE_LINES)),
        })
        .test_support()
}

impl NewSessionForm {
    pub(super) fn issue_row(&self, cx: &Context<Self>) -> Option<Div> {
        let sighted = self.issue.as_ref().filter(|_| self.takes_a_task())?;
        let below = match &sighted.found {
            Found::Here(taken) => self.block(taken, sighted.shows_whole, cx),
            _ => self.line_about(sighted, cx)?,
        };
        Some(labelled("", below, cx).pb(space::S2))
    }

    fn line_about(&self, sighted: &Sighted, cx: &Context<Self>) -> Option<AnyElement> {
        let told = SharedString::from(told(sighted)?);
        let has_no_sign_in = matches!(
            sighted.found,
            Found::Missing(Lack::NoSignIn | Lack::SignInExpired)
        );
        let signs_in = has_no_sign_in.then(|| {
            let (cockpit, repo) = (self.cockpit.clone(), sighted.id.repo.clone());
            Button::new(ids::NEW_SESSION_ISSUE_MEND)
                .label(sign_in_beside_its_name(&repo, say::pr::sign_in()))
                .word(cx.theme().foreground, cx)
                .on_click(move |_, window, cx| {
                    let (cockpit, repo) = (cockpit.clone(), repo.clone());
                    window.defer(cx, move |window, cx| {
                        Mend::Run(Errand::SignIn(repo)).run(&cockpit, window, cx);
                    });
                })
        });
        let line = hint(told.clone(), cx)
            .id(ids::NEW_SESSION_ISSUE_TOLD)
            .aria_label(told)
            .test_support();
        let row = h_flex().gap(space::S2).child(line).children(signs_in);
        Some(row.into_any_element())
    }

    fn head_of(&self, taken: &TakenIssue, cx: &Context<Self>) -> Div {
        let author = &taken.issue.author;
        let quiet = |words: &str| line(words.to_owned(), cx).flex_none();
        h_flex()
            .w_full()
            .gap(space::S1)
            .type_meta()
            .child(plain(say::issue::named(taken.issue.number).into()))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_medium()
                    .child(plain(author.login.clone().into())),
            )
            .children(
                author
                    .standing
                    .is_outside()
                    .then(|| quiet(say::pr::outside())),
            )
            .child(div().flex_1())
            .child(
                Button::new(ids::NEW_SESSION_ISSUE_AWAY)
                    .ghost()
                    .flex_none()
                    .icon(IconName::X)
                    .text_color(cx.theme().muted_foreground)
                    .tooltip(say::issue::take_away())
                    .accessibility_label(say::issue::take_away())
                    .on_click(cx.listener(|form, _, window, cx| {
                        form.let_the_issue_go(window, cx);
                    })),
            )
    }

    fn block(&self, taken: &TakenIssue, shows_whole: bool, cx: &Context<Self>) -> AnyElement {
        let is_long = is_long(&taken.body.text);
        let turns = is_long.then(|| {
            let label = match shows_whole {
                true => say::issue::show_less(),
                false => say::issue::show_whole(),
            };
            let turns = Button::new(ids::NEW_SESSION_ISSUE_WHOLE)
                .label(label)
                .word(cx.theme().muted_foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(|form, _, _, cx| {
                    if let Some(sighted) = &mut form.issue {
                        sighted.shows_whole = !sighted.shows_whole;
                    }
                    cx.notify();
                }));
            h_flex().child(turns)
        });
        let closed = (!taken.issue.is_open)
            .then(|| line(say::issue::closed_already(taken.issue.number), cx));
        let hidden = taken
            .body
            .hid_something
            .then(|| line(say::pr::hidden_text_removed().to_owned(), cx));
        let is_mine = taken.issue.author.standing == Standing::Me;
        let asks = (!is_mine).then(|| line(say::servers::claude_will_ask_here().to_owned(), cx));
        let has_text = !taken.body.text.trim().is_empty();
        v_flex()
            .id(ids::NEW_SESSION_ISSUE)
            .w_full()
            .pl(space::S3)
            .gap(space::S1)
            .border_l_1()
            .border_color(cx.theme().border)
            .child(self.head_of(taken, cx))
            .child(
                div()
                    .w_full()
                    .type_body()
                    .font_medium()
                    .child(plain(taken.issue.title.clone().into())),
            )
            .children(closed)
            .children(has_text.then(|| text_of(taken, shows_whole)))
            .children(turns)
            .children(hidden)
            .children(asks)
            .test_support()
            .into_any_element()
    }
}
