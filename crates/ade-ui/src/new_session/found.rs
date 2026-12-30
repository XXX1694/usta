use ade_core::Lack;
use ade_core::forge::{Author, IssueId, Repo, Standing};
use ade_project::slug;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, Entity, SharedString, TestSupportExt, Window, div,
};

use crate::cockpit::Cockpit;
use crate::fault::{Errand, Mend};
use crate::forge::sign_in_beside_its_name;
use crate::ids;
use crate::page::hint;
use crate::theme::layout;
use crate::tokens::{Type, press, space};
use crate::widgets::plain;
use crate::words::Words as _;

const WORDS_OF_A_BRANCH: usize = 3;

pub(crate) enum Found<T> {
    Awaited,
    Reading,
    Elsewhere(Repo),
    Missing(Lack),
    Here(Box<T>),
}

pub(crate) struct Shown<'a> {
    pub(crate) number: u64,
    pub(crate) title: &'a str,
    pub(crate) author: &'a Author,
    pub(crate) text: &'a str,
    pub(crate) is_open: bool,
    pub(crate) hid_something: bool,
    pub(crate) shows_whole: bool,
    pub(crate) branch: Option<&'a str>,
    pub(crate) asks: bool,
}

pub(crate) fn branch_for(number: u64, title: &str) -> String {
    let name = slug(title);
    let words: Vec<&str> = name.split('-').take(WORDS_OF_A_BRANCH).collect();
    format!("issue-{number}-{}", words.join("-"))
}

impl<T> Found<T> {
    pub(crate) fn told(&self, id: &IssueId) -> Option<String> {
        let (number, server) = (id.number, id.repo.kind.name());
        Some(match self {
            Self::Awaited | Self::Here(_) => return None,
            Self::Reading => say::issue::reading(number),
            Self::Elsewhere(repo) => say::issue::elsewhere(&repo.path),
            Self::Missing(lack) => match lack {
                Lack::NoProgram | Lack::NoSignIn | Lack::SignInExpired => {
                    say::issue::not_signed_in(server)
                }
                Lack::Offline => say::issue::no_connection().to_owned(),
                Lack::NotSeen { .. } => say::issue::not_there(number),
                _ => say::issue::no_answer(server),
            },
        })
    }

    pub(crate) fn has_no_sign_in(&self) -> bool {
        matches!(self, Self::Missing(Lack::NoSignIn | Lack::SignInExpired))
    }

    pub(crate) fn is_on_its_way(&self) -> bool {
        matches!(self, Self::Awaited | Self::Reading)
    }

    pub(crate) fn line(
        &self,
        id: &IssueId,
        cockpit: &Entity<Cockpit>,
        cx: &App,
    ) -> Option<AnyElement> {
        let told = SharedString::from(self.told(id)?);
        let signs_in = self.has_no_sign_in().then(|| {
            let (cockpit, repo) = (cockpit.clone(), id.repo.clone());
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
}

fn line(words: String, cx: &App) -> Div {
    let line = div().type_meta().text_color(cx.theme().muted_foreground);
    line.child(plain(words.into()))
}

fn is_long(text: &str) -> bool {
    let letters = layout::ISSUE_LINES * layout::ISSUE_LETTERS;
    text.lines().count() > layout::ISSUE_LINES || text.chars().count() > letters
}

fn text_of(text: &str, shows_whole: bool) -> impl IntoElement + use<> {
    let text = SharedString::from(text.to_owned());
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

impl Shown<'_> {
    pub(crate) fn asks_first(author: &Author) -> bool {
        author.standing != Standing::Me
    }

    fn head(&self, away: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Div {
        let quiet = |words: &str| line(words.to_owned(), cx).flex_none();
        let is_outside = self.author.standing.is_outside();
        h_flex()
            .w_full()
            .gap(space::S1)
            .type_meta()
            .child(plain(say::issue::named(self.number).into()))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_medium()
                    .child(plain(self.author.login.clone().into())),
            )
            .children(is_outside.then(|| quiet(say::pr::outside())))
            .child(div().flex_1())
            .child(
                Button::new(ids::NEW_SESSION_ISSUE_AWAY)
                    .ghost()
                    .flex_none()
                    .icon(IconName::X)
                    .text_color(cx.theme().muted_foreground)
                    .tooltip(say::issue::take_away())
                    .accessibility_label(say::issue::take_away())
                    .on_click(away),
            )
    }

    pub(crate) fn block(
        &self,
        away: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        turns: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let turns = is_long(self.text).then(|| {
            let label = match self.shows_whole {
                true => say::issue::show_less(),
                false => say::issue::show_whole(),
            };
            let turns = Button::new(ids::NEW_SESSION_ISSUE_WHOLE)
                .label(label)
                .word(cx.theme().muted_foreground, cx)
                .ml(-press::PAD)
                .on_click(turns);
            h_flex().child(turns)
        });
        let closed = (!self.is_open).then(|| line(say::issue::closed_already(self.number), cx));
        let hidden = self
            .hid_something
            .then(|| line(say::pr::hidden_text_removed().to_owned(), cx));
        let asks = self
            .asks
            .then(|| line(say::servers::claude_will_ask_here().to_owned(), cx));
        let branch = self.branch.map(|branch| {
            let told = say::issue::on_the_branch(branch);
            line(told, cx).truncate()
        });
        let has_text = !self.text.trim().is_empty();
        v_flex()
            .id(ids::NEW_SESSION_ISSUE)
            .w_full()
            .pl(space::S3)
            .gap(space::S1)
            .border_l_1()
            .border_color(cx.theme().border)
            .child(self.head(away, cx))
            .child(
                div()
                    .w_full()
                    .type_body()
                    .font_medium()
                    .child(plain(self.title.to_owned().into())),
            )
            .children(closed)
            .children(has_text.then(|| text_of(self.text, self.shows_whole)))
            .children(turns)
            .children(branch)
            .children(hidden)
            .children(asks)
            .test_support()
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_branch_is_named_after_the_number_and_the_first_words() {
        let title = "Percent field accepts 120";
        assert_eq!(branch_for(12, title), "issue-12-percent-field-accepts");
        assert_eq!(branch_for(3, "Поле"), "issue-3-pole");
    }
}
