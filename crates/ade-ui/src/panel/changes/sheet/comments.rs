use ade_core::TaskSession;
use ade_core::forge::{Note, Pr, Thread};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, TestSupportExt, div};

use super::super::footer::quiet;
use super::super::pr::called;
use super::head;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::panel::Panel;
use crate::theme::layout;
use crate::tokens::{Type, press, space};
use crate::widgets::{mono, plain};
use crate::words::Words as _;

const MOST: usize = 20;

fn place(thread: &Thread) -> Option<String> {
    let path = thread.path.as_deref()?;
    let name = path.rsplit('/').next().unwrap_or(path);
    Some(match thread.line {
        Some(line) => format!("{name}:{line}"),
        None => name.to_owned(),
    })
}

fn said(note: &Note, place: Option<String>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let is_outside = note.author.standing.is_outside();
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .gap_x(space::S2)
                .child(
                    div()
                        .flex_none()
                        .max_w_full()
                        .type_body()
                        .font_medium()
                        .truncate()
                        .child(plain(note.author.login.clone().into())),
                )
                .children(is_outside.then(|| quiet(say::pr::outside(), cx).flex_none()))
                .children(place.map(|place| {
                    let named = mono(place.clone(), cx).text_color(theme.muted_foreground);
                    let cut = named.ml_auto().min_w_0().max_w_full().truncate();
                    cut.text_ellipsis_start().test_text(place)
                })),
        )
        .child(
            div()
                .w_full()
                .type_body()
                .line_clamp(layout::COMMENT_LINES)
                .child(plain(note.text.clone().into())),
        )
        .children(
            note.hid_something
                .then(|| quiet(say::pr::hidden_text_removed(), cx)),
        )
        .into_any_element()
}

fn comment(session: &TaskSession, thread: &Thread, cx: &Context<Panel>) -> AnyElement {
    let theme = cx.theme();
    let (session, asks) = (session.id, say::pr::give_to(called(session)));
    let id = thread.id.clone();
    let gives = Button::new(ids::pr_give_comment(&thread.id))
        .label(asks)
        .word(theme.muted_foreground, cx)
        .ml(-press::PAD)
        .on_click(cx.listener(move |this, _, _, cx| {
            let gives = |cockpit: &mut Cockpit, cx: &mut Context<Cockpit>| {
                let seen = cockpit.pr_of(session).and_then(|known| known.seen.clone());
                if let Some(pr) = seen {
                    cockpit.give_the_comments(session, &pr, Some(&id), cx);
                }
            };
            this.cockpit.update(cx, gives);
        }));
    let notes = thread.notes.iter().enumerate().map(|(at, note)| {
        let place = (at == 0).then(|| place(thread)).flatten();
        said(note, place, cx)
    });
    v_flex()
        .id(ids::pr_comment(&thread.id))
        .w_full()
        .py(space::S3)
        .gap(space::S2)
        .border_b_1()
        .border_color(theme.border)
        .children(notes.collect::<Vec<_>>())
        .children(
            thread
                .is_outdated
                .then(|| quiet(say::pr::code_changed(), cx)),
        )
        .child(h_flex().child(gives))
        .test_support()
        .into_any_element()
}

pub(super) fn comments(
    panel: &Panel,
    session: &TaskSession,
    pr: &Pr,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let threads = panel.cockpit.read(cx).threads_of(&pr.id);
    if threads.is_empty() {
        return None;
    }
    let shows_all = panel.review.sheet.shows_every_comment.contains(&session.id);
    let shown = match shows_all {
        true => threads.len(),
        false => threads.len().min(MOST),
    };
    let left = threads.len() - shown;
    let id = session.id;
    let more = (left > 0).then(|| {
        Button::new(ids::PR_MORE_COMMENTS)
            .label(say::pr::more_comments(left))
            .word(cx.theme().muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.review.sheet.shows_every_comment.insert(id);
                cx.notify();
            }))
    });
    let rows = threads[..shown]
        .iter()
        .map(|thread| comment(session, thread, cx));
    let list = v_flex()
        .w_full()
        .child(head(say::pr::comments(), Some(threads.len()), cx))
        .children(rows.collect::<Vec<_>>())
        .children(more);
    Some(list.into_any_element())
}
