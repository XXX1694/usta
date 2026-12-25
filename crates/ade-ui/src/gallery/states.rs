use std::rc::Rc;
use std::sync::Arc;

use ade_core::time;
use ade_words::{Tongue, said_in};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, SharedString, Window};

use super::samples::SAMPLES;
use crate::lazy::lazy;
use crate::names::short_title;
use crate::sidebar::{Look, Row, name_script, room_for_a_name, words};
use crate::theme::layout;
use crate::tokens::space;

const COLUMN: usize = 15;

fn row_of(at: usize, tongue: Tongue, sidebar: Pixels, window: &Window, cx: &App) -> Row {
    let (session, line) = said_in(tongue, || SAMPLES[at].told(time::now()));
    let room = room_for_a_name(sidebar);
    let name = short_title(&session.title, false, |name| {
        name_script().reaches(name, window, cx) <= room
    });
    Row {
        session: Arc::new(session),
        line: Rc::new(line),
        name: SharedString::from(name),
    }
}

fn column(from: usize, (tongue, sidebar): (Tongue, Pixels), window: &Window, cx: &App) -> Div {
    let look = Look {
        selected: false,
        near: false,
        in_a_pair: false,
        sidebar,
    };
    let rows = (from..SAMPLES.len()).take(COLUMN).map(|at| {
        let row = row_of(at, tongue, sidebar, window, cx);
        h_flex()
            .w_full()
            .h(row.height())
            .child(words(&row, look, time::now(), window, cx))
    });
    v_flex()
        .flex_none()
        .w(sidebar)
        .pl(space::S2 + space::S3)
        .pr(space::S2 * 2.)
        .border_r_1()
        .border_color(cx.theme().border)
        .children(rows)
}

fn columns(window: &Window, cx: &App) -> Div {
    let (wide, narrow) = (layout::SIDEBAR_WIDTH, layout::SIDEBAR_RANGE.start);
    let looks = [
        (Tongue::English, wide),
        (Tongue::Russian, wide),
        (Tongue::Russian, narrow),
    ];
    let columns = looks
        .into_iter()
        .flat_map(|look| [0, COLUMN].map(|from| column(from, look, window, cx)));
    h_flex()
        .flex_wrap()
        .items_start()
        .gap(space::S6)
        .children(columns)
}

pub fn states(_: &App) -> AnyElement {
    let drawn = lazy(None, true, |window, cx| {
        columns(window, cx).into_any_element()
    });
    drawn.into_any_element()
}
