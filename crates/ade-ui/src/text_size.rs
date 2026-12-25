use ade_core::{Density, TextSize};
use gpui_kit::{App, Context, ListState, Pixels, Window};

use crate::look::{self, Look};
use crate::offscreen;
use crate::prefs;
use crate::tokens::scale::{Size, density, scale, set_density, set_scale};
use crate::tokens::space;

pub fn follow(chosen: TextSize, cx: &mut App) {
    let wanted = offscreen::pretended_text().unwrap_or(chosen).scale();
    if scale() == wanted {
        return;
    }
    set_scale(wanted);
    lay_out_again(cx);
}

pub fn follow_density(chosen: Density, cx: &mut App) {
    let wanted = offscreen::pretended_density().unwrap_or(chosen);
    if density() == wanted {
        return;
    }
    set_density(wanted);
    lay_out_again(cx);
}

fn lay_out_again(cx: &mut App) {
    if cx.has_global::<Look>() {
        look::wear_again(cx);
        cx.refresh_windows();
    }
}

pub fn larger(cx: &mut App) {
    choose(cx, TextSize::larger);
}

pub fn smaller(cx: &mut App) {
    choose(cx, TextSize::smaller);
}

pub fn usual(cx: &mut App) {
    choose(cx, |_| Some(TextSize::default()));
}

fn choose(cx: &mut App, step: impl FnOnce(TextSize) -> Option<TextSize>) {
    prefs::change(cx, |prefs| {
        prefs.text_size = step(prefs.text_size).unwrap_or(prefs.text_size);
    });
}

pub(crate) fn keeps_its_rows_whole<V: 'static>(list: &ListState, cx: &mut Context<V>) {
    let list = list.clone();
    cx.observe_global::<Look>(move |_, cx| {
        list.remeasure();
        cx.notify();
    })
    .detach();
}

pub(crate) fn within(width: Size, window: &Window) -> Pixels {
    width
        .px()
        .min(window.viewport_size().width - space::S6 * 2.)
}
