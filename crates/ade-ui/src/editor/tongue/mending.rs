use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_lsp::Remedy;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::EditorState;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, MouseButton, Role, TestSupportExt, Window, div};

use super::ask::Asker;
use super::menu::{popup, window_of};
use super::rename::Known;
use crate::editor::page::CodePage;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, offers as token, radius, space, tree};
use crate::{fill, ids};

pub struct Mending {
    of: PathBuf,
    cursor: usize,
    remedies: Vec<Remedy>,
    at: usize,
}

impl Mending {
    pub fn titles(&self) -> Vec<&str> {
        let remedies = self.remedies.iter();
        remedies.map(|remedy| remedy.title.as_str()).collect()
    }

    pub fn at(&self) -> usize {
        self.at
    }

    pub(super) fn stands(&self, path: &Path, cursor: usize) -> bool {
        self.of == path && self.cursor == cursor
    }
}

impl CodePage {
    pub fn mending(&self) -> Option<&Mending> {
        self.mending.as_ref()
    }

    pub fn asks_for_remedies(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let front = self.front().map(|front| front.read(cx));
        let (Some(front), Some(servers)) = (front, self.tongues.servers().cloned()) else {
            return;
        };
        let Some(field) = front.field().map(|field| field.read(cx)) else {
            return;
        };
        let (place, cursor) = (field.selected_range(), field.cursor());
        let mistakes = front.mistakes().iter();
        let here = mistakes
            .filter(|mistake| mistake.place.start <= place.end && place.start <= mistake.place.end);
        let (path, mistakes) = (front.path().to_owned(), here.cloned().collect());
        self.tongues.asked_of = Some(Arc::new(Known::now(self.opened_texts(cx))));
        let asker = Asker { servers, path };
        let asked = asker.servers.remedies(&asker.path, place, mistakes);
        self.offers_no_more(cx);
        self.asking_for_offers = Some(cx.spawn_in(window, async move |page, cx| {
            let remedies = asked.await.unwrap_or_default();
            cx.update(|window, cx| {
                if remedies.is_empty() {
                    return toasts::push(Toast::info(say::code::nothing_to_fix()), window, cx);
                }
                page.update(cx, |page, cx| {
                    page.mending = Some(Mending {
                        of: asker.path,
                        cursor,
                        remedies,
                        at: 0,
                    });
                    cx.notify();
                })
                .ok();
            })
            .ok();
        }));
    }

    pub(super) fn walks_the_remedies(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        let Some(mending) = &mut self.mending else {
            return false;
        };
        let count = mending.remedies.len().cast_signed();
        let at = (mending.at.cast_signed() + by).rem_euclid(count.max(1));
        mending.at = at.cast_unsigned();
        cx.notify();
        true
    }

    pub(super) fn takes_the_remedy(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(mut mending) = self.mending.take() else {
            return false;
        };
        cx.notify();
        if let Some(servers) = self.tongues.servers().cloned()
            && mending.at < mending.remedies.len()
        {
            let remedy = mending.remedies.swap_remove(mending.at);
            let path = mending.of;
            self.takes_a_remedy(Asker { servers, path }, remedy, window, cx);
        }
        true
    }
}

fn row(mending: &Mending, place: usize, cx: &Context<CodePage>) -> AnyElement {
    let title = &mending.remedies[place].title;
    let is_here = place == mending.at;
    let ground = is_here.then(|| fill::selected(cx));
    let ink = match is_here {
        true => cx.theme().foreground,
        false => fill::soft(cx),
    };
    div()
        .id(ids::code_remedy(place))
        .role(Role::ListBoxOption)
        .aria_label(title.clone())
        .aria_selected(is_here)
        .flex_none()
        .h(tree::ROW)
        .px(space::S2)
        .rounded(radius::MD)
        .type_meta()
        .line_height(tree::ROW)
        .text_color(ink)
        .truncate()
        .when_some(ground, |row, ground| row.bg(ground))
        .child(title.clone())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |page, _, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
                if let Some(mending) = &mut page.mending {
                    mending.at = place;
                }
                page.takes_the_remedy(window, cx);
            }),
        )
        .test_support()
        .into_any_element()
}

pub(in crate::editor) fn remedies(
    mending: &Mending,
    field: &Entity<EditorState>,
    cx: &Context<CodePage>,
) -> AnyElement {
    let rows = window_of(mending.at, mending.remedies.len());
    let rows = rows.map(|place| row(mending, place, cx)).collect();
    popup(
        ids::CODE_REMEDIES,
        rows,
        (token::LEAST, token::DEED),
        (field, mending.cursor),
        cx,
    )
}
