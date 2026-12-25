use ade_release::Release;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, div};

use crate::feather::{Mood, feather};
use crate::tokens::{feather as measure, news, size, space};
use crate::{about, release};

const VERSIONS: [&str; 6] = [
    "v0.5.1-beta.28",
    "v0.5.2-beta.29",
    "v0.6.0-beta.30",
    "v0.6.1-beta.31",
    "v0.7.0-beta.32",
    "v1.0.0-beta.60",
];
const MOODS: [Mood; 6] = [
    Mood::Whole,
    Mood::Filled(0.1),
    Mood::Filled(0.41),
    Mood::Broken(0.41),
    Mood::Broken(1.0),
    Mood::Checked,
];

fn known() -> impl Iterator<Item = Release> {
    VERSIONS.iter().filter_map(|tag| Release::tagged(tag))
}

fn row(side: Pixels, cx: &App) -> Div {
    let feathers = known().map(|release| feather(&release, side, Mood::Whole, cx));
    h_flex().gap(space::S6).children(feathers)
}

fn moods(side: Pixels, cx: &App) -> Div {
    let of = known().last();
    let feathers = of.into_iter().flat_map(|release| {
        let feather = move |mood: &Mood| feather(&release, side, *mood, cx);
        MOODS.iter().map(feather)
    });
    h_flex().gap(space::S6).children(feathers)
}

pub fn feathers(cx: &App) -> AnyElement {
    let sides = [
        news::FEATHER.px() * 2.0,
        news::FEATHER.px(),
        size::LOGO.px(),
        size::ICON.px(),
    ];
    v_flex()
        .gap(space::S6)
        .children(sides.map(|side| row(side, cx)))
        .child(moods(news::FEATHER.px() * 2.0, cx))
        .child(moods(size::LOGO.px(), cx))
        .into_any_element()
}

pub fn fall(cx: &App) -> AnyElement {
    let falls = known().last().map(release::steps_of_a_fall);
    div()
        .relative()
        .w(measure::FALL_WIDE)
        .h(measure::FALL_HIGH)
        .border_1()
        .border_color(cx.theme().border)
        .children(falls)
        .into_any_element()
}

pub fn wing(_: &App) -> AnyElement {
    let here = known().nth(2);
    let wings = here.into_iter().map(|here| about::sample(&here));
    v_flex().w_full().children(wings).into_any_element()
}
