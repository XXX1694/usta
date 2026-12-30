use ade_release::Release;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, ScrollHandle, SharedString, TestSupportExt, Window, div};

use super::told::Piece;
use crate::ids;
use crate::motion::{Reveal, Toggles};
use crate::tokens::{Type, news, press, space};
use crate::words::Words as _;

pub(super) struct Rest {
    pieces: Vec<&'static Piece>,
    is_open: bool,
    folds: Toggles<()>,
    scroll: ScrollHandle,
}

impl Rest {
    pub(super) fn of(pieces: Vec<&'static Piece>) -> Self {
        Self {
            pieces,
            is_open: false,
            folds: Toggles::default(),
            scroll: ScrollHandle::new(),
        }
    }

    fn turns(&mut self, cx: &mut Context<Self>) {
        self.is_open = !self.is_open;
        self.folds.turn((), self.is_open, cx);
        cx.notify();
    }

    fn row(piece: &Piece, cx: &Context<Self>) -> Div {
        let (title, line) = ((piece.title)(), (piece.line)());
        let since = Release::tagged(piece.since).map(|since| SharedString::from(since.short()));
        let quiet = cx.theme().muted_foreground;
        h_flex()
            .w_full()
            .gap(news::GAP)
            .child(
                div()
                    .flex_none()
                    .w(news::CELL)
                    .truncate()
                    .type_body()
                    .font_medium()
                    .child(title)
                    .test_text(title),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_caption()
                    .text_color(quiet)
                    .child(line)
                    .test_text(line),
            )
            .child(
                div()
                    .flex_none()
                    .type_caption()
                    .tabular()
                    .text_color(quiet)
                    .children(since),
            )
    }
}

impl Render for Rest {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label = match self.is_open {
            true => say::home::fewer().to_owned(),
            false => say::news::more(self.pieces.len()),
        };
        let more = Button::new(ids::NEWS_MORE)
            .label(label)
            .word(cx.theme().muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(|rest, _, _, cx| rest.turns(cx)));
        let since = self.folds.since(());
        let reveal = Reveal::new(&ids::NEWS_REST.into(), self.is_open, since, window, cx);
        let list = reveal.shown().then(|| {
            let rows = self.pieces.iter().map(|piece| Self::row(piece, cx));
            let list = v_flex()
                .id(ids::NEWS_REST)
                .w_full()
                .max_h(news::REST)
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .gap(space::S2)
                .children(rows.collect::<Vec<_>>())
                .test_support();
            reveal.wrap(list)
        });
        v_flex()
            .w_full()
            .gap(space::S2)
            .child(h_flex().child(more))
            .children(list)
    }
}
