mod asking;
mod board;
mod commits;
mod components;
mod composer;
mod controls;
mod devices;
mod drawings;
mod faults;
mod feathers;
mod films;
mod first_run;
mod foundations;
mod islands;
mod look;
mod pages;
mod phone;
pub(crate) mod samples;
mod sessions;
mod states;
mod steps;
mod subagents;
mod troubles;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, StyledExt, TitleBar, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Div, ScrollHandle, Stateful, Window, WindowBounds,
    WindowOptions, div, size,
};

use crate::closed;
use crate::desk;
use crate::ids;
use crate::look::Material;
use crate::offscreen;
use crate::smoke;
use crate::surface;
use crate::theme::layout;
use crate::tokens::{Type, island, space};

type Sample = fn(&App) -> AnyElement;

pub(crate) const PHONE: &str = "Phone";

const SECTIONS: [(&str, Sample); 46] = [
    ("Controls", controls::controls),
    ("Colour", foundations::colors),
    ("Type", foundations::typography),
    ("Spacing", foundations::spacing),
    ("Heights", look::heights),
    ("Radius", foundations::radii),
    ("Elevation", foundations::elevation),
    ("Islands", islands::islands),
    ("Buttons", components::buttons),
    ("Buttons that answer", look::answering),
    ("Segmented", look::segments),
    ("Column heads", look::heads),
    ("Effort", composer::effort),
    ("Commands", composer::commands),
    ("Queue", composer::queue),
    ("Goal", composer::goal),
    ("Task steps", steps::steps),
    ("Subagents", subagents::subagents),
    ("Team", crate::team::sample::members),
    ("Toasts", composer::toasts),
    ("Cards", components::cards),
    ("Asking", asking::asking),
    ("Troubles", troubles::troubles),
    ("What stands in the way", faults::faults),
    ("Pages", pages::rows),
    ("First run", first_run::steps),
    (PHONE, phone::phone),
    ("Answers", pages::answers),
    ("Rows", components::rows),
    ("Past sessions", sessions::past),
    ("Commits", commits::commits),
    ("Signs of a session", components::signs),
    ("States of a session", states::states),
    ("Agent marks", components::agents),
    ("Stacks", components::stacks),
    ("Tools", components::tools),
    ("Diffs", components::diffs),
    ("Live screens", devices::devices),
    ("Agents on a screen", devices::agents),
    ("Device board", board::board),
    ("Drawings", drawings::drawings),
    ("Feathers of versions", feathers::feathers),
    ("The fall of a feather", feathers::fall),
    ("The wing", feathers::wing),
    ("Films", films::films),
    ("Text helpers", components::text),
];

const CONTENTS: &str = "Contents";

fn sections() -> impl Iterator<Item = &'static (&'static str, Sample)> {
    let all = SECTIONS.iter();
    all.filter(|(title, _)| !closed::hides_sample(title))
}

pub fn titles() -> Vec<&'static str> {
    SECTIONS.iter().map(|(title, _)| *title).collect()
}

pub struct Gallery {
    scroll: ScrollHandle,
    _desk: desk::Kept,
}

fn column() -> Div {
    v_flex().w_full().max_w(layout::GALLERY_WIDTH).px(space::S8)
}

fn contents(cx: &mut Context<Gallery>) -> Div {
    let links = sections().enumerate().map(|(index, (title, _))| {
        Button::new(ids::gallery_contents(title))
            .ghost()
            .label(*title)
            .on_click(cx.listener(move |gallery, _, _, cx| {
                gallery.scroll.scroll_to_top_of_item(index + 1);
                cx.notify();
            }))
    });
    column().gap(space::S2).child(
        v_flex()
            .gap(space::S2)
            .child(
                div()
                    .type_caption()
                    .text_color(cx.theme().muted_foreground)
                    .child(CONTENTS),
            )
            .child(h_flex().flex_wrap().gap(space::S1).children(links)),
    )
}

fn section(title: &'static str, sample: AnyElement, cx: &App) -> Stateful<Div> {
    column()
        .id(ids::gallery_section(title))
        .gap(space::S5)
        .pb(space::S10)
        .border_b_1()
        .border_color(cx.theme().border)
        .child(div().type_title().font_semibold().child(title))
        .child(sample)
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let index = contents(cx);
        let sections: Vec<Stateful<Div>> = sections()
            .map(|(title, sample)| section(title, sample(cx), cx))
            .collect();
        let page = v_flex()
            .id(ids::GALLERY_SCROLL)
            .size_full()
            .items_center()
            .py(space::S10)
            .gap(space::S10)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(index)
            .children(sections)
            .vertical_scrollbar(&self.scroll);
        v_flex()
            .relative()
            .size_full()
            .text_color(cx.theme().foreground)
            .child(desk::ground(window, cx))
            .child(
                TitleBar::new().child(
                    h_flex()
                        .w_full()
                        .justify_center()
                        .type_meta()
                        .child("Usta design system"),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .px(island::EDGE)
                    .pb(island::EDGE)
                    .child(surface::rimmed(Material::Pane, page, cx)),
            )
    }
}

pub fn open(smoking: bool, cx: &mut App) {
    let bounds = Bounds::centered(None, size(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(layout::WINDOW_MIN_WIDTH, layout::WINDOW_MIN_HEIGHT)),
        focus: !smoking,
        show: true,
        ..TitleBar::window_options()
    };
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        if smoking {
            smoke::arm(window, cx);
        }
        offscreen::put_the_pointer_aside(window, cx);
        devices::set_up(window, cx);
        board::set_up(window, cx);
        drawings::set_up(cx);
        cx.new(|cx| Gallery {
            scroll: ScrollHandle::new(),
            _desk: desk::keep(window, cx),
        })
    });
    cx.spawn(async move |_| opened.await.map(|_| ()))
        .detach_and_log_err(cx);
}
