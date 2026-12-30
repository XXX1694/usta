use ade_core::forge::Issue;
use ade_core::{Lack, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Enter, Escape, MoveDown, MoveUp};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Role, SharedString, TestSupportExt, Window, div};

use super::NewSessionForm;
use super::picks::{Listed, Picks};
use crate::folio::{blank, labelled};
use crate::format::age;
use crate::ids;
use crate::page::hint;
use crate::surface::list_row;
use crate::theme::layout;
use crate::tokens::{Type, press, size, space};
use crate::widgets::plain;
use crate::words::Words as _;

fn why_not_read(lack: &Lack, server: &str) -> String {
    match lack {
        Lack::NoProgram | Lack::NoSignIn => say::pr::not_signed_in(server),
        Lack::SignInExpired => say::pr::sign_in_expired(server),
        Lack::Offline => say::pr::no_connection(server),
        _ => say::issue::not_read(server),
    }
}

fn told(picks: &Picks, words: &str) -> Option<String> {
    let server = picks.repo.kind.name();
    let is_empty = picks.shown(words).is_empty();
    if let Some((sought, all)) = picks.all.as_ref().filter(|(sought, _)| sought == words) {
        return match all {
            Listed::Reading => Some(say::issue::reading_all().to_owned()),
            Listed::Missing(lack) => Some(why_not_read(lack, server)),
            Listed::Here(_) => is_empty.then(|| say::issue::nothing_there(server, sought)),
        };
    }
    match &picks.mine {
        Listed::Reading => Some(say::issue::reading_all().to_owned()),
        Listed::Missing(lack) => Some(why_not_read(lack, server)),
        Listed::Here(mine) if mine.is_empty() => Some(say::issue::none_yours().to_owned()),
        Listed::Here(_) => is_empty.then(|| say::issue::nothing_with(words)),
    }
}

fn spoken(issue: &Issue) -> String {
    let labels = issue.labels.join(", ");
    match labels.is_empty() {
        true => format!("{}, {}", issue.number, issue.title),
        false => format!("{}, {}, {labels}", issue.number, issue.title),
    }
}

impl NewSessionForm {
    pub(super) fn offer_of_issues(&self, cx: &Context<Self>) -> Option<Div> {
        let button = self.offers_issues(cx).then(|| {
            Button::new(ids::NEW_SESSION_FROM_ISSUE)
                .label(say::issue::from_an_issue())
                .word(cx.theme().muted_foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(|form, _, window, cx| form.show_issues(window, cx)))
        });
        self.has_room_for_issues(cx)
            .then(|| labelled("", h_flex().h(size::ROW).children(button), cx))
    }

    fn row(
        &self,
        (at, issue): (usize, &Issue),
        chosen: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let quiet = cx.theme().muted_foreground;
        let number = issue.number;
        let label = issue.labels.first().cloned();
        list_row(ids::issue_to_pick(number), at == chosen, window, cx)
            .h(size::ROW)
            .gap(space::S3)
            .role(Role::Button)
            .aria_label(SharedString::from(spoken(issue)))
            .on_click(cx.listener(move |form, _, window, cx| {
                form.take_an_issue(number, window, cx);
            }))
            .child(
                div()
                    .flex_none()
                    .min_w(space::S6)
                    .type_meta()
                    .tabular()
                    .text_color(quiet)
                    .child(plain(number.to_string().into())),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .child(plain(issue.title.clone().into())),
            )
            .children(label.map(|label| hint(label, cx).flex_none()))
            .child(hint(age(issue.changed_at, time::now()), cx).flex_none())
            .test_support()
            .into_any_element()
    }

    fn search_row(
        &self,
        server: &str,
        is_chosen: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = SharedString::from(say::issue::search_all(server));
        let quiet = cx.theme().muted_foreground;
        list_row(ids::NEW_SESSION_PICKS_ALL, is_chosen, window, cx)
            .h(size::ROW)
            .type_body()
            .text_color(quiet)
            .role(Role::Button)
            .aria_label(label.clone())
            .on_click(cx.listener(|form, _, _, cx| form.search_all(cx)))
            .child(label)
            .test_support()
            .into_any_element()
    }

    pub(super) fn issues_to_pick(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let picks = self.picks.as_ref()?;
        let words = picks.words(cx);
        let shown: Vec<Issue> = picks.shown(&words).into_iter().cloned().collect();
        let count = shown.len();
        let mut rows = Vec::with_capacity(count + 1);
        for row in shown.iter().enumerate() {
            rows.push(self.row(row, picks.at, window, cx));
        }
        if picks.may_search(&words) {
            let server = picks.repo.kind.name();
            rows.push(self.search_row(server, picks.at == count, window, cx));
        }
        let told = told(picks, &words).map(|told| {
            let told = SharedString::from(told);
            hint(told.clone(), cx)
                .py(space::S2)
                .id(ids::NEW_SESSION_PICKS_TOLD)
                .aria_label(told)
                .test_support()
        });
        let back = Button::new(ids::NEW_SESSION_PICKS_BACK)
            .label(say::issue::back_to_the_form())
            .icon(IconName::ChevronLeft)
            .word(cx.theme().muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(|form, _, window, cx| form.hide_issues(window, cx)));
        let list = v_flex()
            .id(ids::NEW_SESSION_PICKS_LIST)
            .w_full()
            .max_h(layout::ISSUE_ROOM)
            .overflow_y_scroll()
            .children(rows)
            .test_support();
        let page = v_flex()
            .id(ids::NEW_SESSION_PICKS)
            .role(Role::Group)
            .aria_label(say::issue::from_an_issue())
            .w_full()
            .gap(space::S2)
            .capture_action(cx.listener(|form, _: &MoveUp, _, cx| {
                form.step_over_issues(false, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|form, _: &MoveDown, _, cx| {
                form.step_over_issues(true, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|form, _: &Enter, window, cx| {
                form.take_the_chosen(window, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|form, _: &Escape, window, cx| {
                form.hide_issues(window, cx);
                cx.stop_propagation();
            }))
            .child(h_flex().child(back))
            .child(
                blank(ids::NEW_SESSION_PICKS_FIND, &picks.search)
                    .named(say::issue::find())
                    .sought(),
            )
            .children(told)
            .child(list)
            .test_support();
        Some(page.into_any_element())
    }
}
