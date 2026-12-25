use std::cell::Cell;
use std::rc::Rc;

use ade_release::Release;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogEntrance;
use gpui_kit::component::{ActiveTheme, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Canvas, Context, Div, Entity, FocusHandle, KeyDownEvent, MouseButton,
    MouseDownEvent, Pixels, Point, Role, SharedString, TestSupportExt, Window, canvas, div, point,
    px,
};

use super::versions::{Day, Shown, up_to};
use super::wing::{MOST, Perch, under, wing};
use crate::cockpit::Cockpit;
use crate::feather::{Perched, paint_perched};
use crate::focus::Keyboard as _;
use crate::text_size::within;
use crate::tokens::{Type, feather, radius, space};
use crate::words::Words as _;
use crate::{ids, release};

struct Versions {
    shown: Rc<Vec<Shown>>,
    perches: Rc<Vec<Perch>>,
    chosen: usize,
    at: Rc<Cell<Point<Pixels>>>,
    focus: FocusHandle,
    cockpit: Entity<Cockpit>,
}

pub(crate) fn show(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let Some(here) = release::here(cx) else {
        super::open(cockpit, window, cx);
        return;
    };
    let mut shown = up_to(&here);
    shown.drain(..shown.len().saturating_sub(MOST));
    let cockpit = cockpit.clone();
    let view = cx.new(|cx| Versions {
        perches: Rc::new(wing(shown.len())),
        chosen: shown.len().saturating_sub(1),
        shown: Rc::new(shown),
        at: Rc::default(),
        focus: cx.focus_handle().tab_stop(true),
        cockpit,
    });
    let focus = view.read(cx).focus.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .entrance(DialogEntrance::Fade)
            .rounded(radius::LG)
            .bg(cx.theme().background)
            .px(space::S6)
            .py(space::S5)
            .w(within(feather::WING, window))
            .close_button(false)
            .child(view.clone())
    });
    focus.focus(window, cx);
}

impl Versions {
    fn choose(&mut self, chosen: usize, cx: &mut Context<Self>) {
        self.chosen = chosen.min(self.shown.len().saturating_sub(1));
        cx.notify();
    }

    fn pressed(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "left" => self.choose(self.chosen.saturating_sub(1), cx),
            "right" => self.choose(self.chosen + 1, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn pointed(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        let spot = event.position - self.at.get();
        if let Some(found) = under(&self.perches, (spot.x.into(), spot.y.into())) {
            self.choose(found, cx);
        }
    }

    fn feathers(&self, called: SharedString, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let painted = painted(
            Rc::clone(&self.shown),
            Rc::clone(&self.perches),
            self.chosen,
            Rc::clone(&self.at),
        );
        div()
            .id(ids::ABOUT_WING)
            .role(Role::Image)
            .aria_label(called)
            .track_focus(&self.focus)
            .keyboard_ring(cx)
            .w_full()
            .h(feather::WING_ROOM)
            .rounded(radius::LG)
            .on_key_down(cx.listener(Self::pressed))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::pointed))
            .child(painted.size_full())
            .test_support()
    }
}

fn painted(
    shown: Rc<Vec<Shown>>,
    perches: Rc<Vec<Perch>>,
    chosen: usize,
    at: Rc<Cell<Point<Pixels>>>,
) -> Canvas<()> {
    canvas(
        move |bounds: Bounds<Pixels>, _, _| at.set(bounds.origin),
        move |bounds, (), window, cx| {
            let paints = |index: usize, window: &mut Window| {
                let (Some(perch), Some(version)) = (perches.get(index), shown.get(index)) else {
                    return;
                };
                let perched = Perched {
                    root: bounds.origin + point(px(perch.root.0), px(perch.root.1)),
                    side: px(perch.side()),
                    points: perch.points,
                    is_chosen: index == chosen,
                };
                paint_perched(&version.release, perched, window, cx);
            };
            for index in (0..perches.len()).filter(|index| *index != chosen) {
                paints(index, window);
            }
            paints(chosen, window);
        },
    )
}

pub(crate) fn sample(here: &Release) -> impl IntoElement + use<> {
    let shown = up_to(here);
    let perches = wing(shown.len());
    let chosen = shown.len().saturating_sub(1);
    let painted = painted(Rc::new(shown), Rc::new(perches), chosen, Rc::default());
    div()
        .w_full()
        .h(feather::WING_ROOM)
        .child(painted.size_full())
}

fn name(version: &Shown) -> SharedString {
    say::update::usta(version.release.short()).into()
}

fn told(version: &Shown, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let day = version.day.map(Day::told);
    let head = h_flex()
        .gap(space::S3)
        .child(div().type_body().font_medium().child(name(version)))
        .children(day.map(|day| div().type_caption().text_color(quiet).child(day)));
    let lines = version.lines.iter();
    v_flex()
        .gap(space::S1)
        .child(head)
        .children(lines.map(|line| div().type_body().text_color(quiet).child(*line)))
}

impl Render for Versions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = Rc::clone(&self.shown);
        let Some(version) = shown.get(self.chosen) else {
            return v_flex();
        };
        let called: SharedString = match version.day.map(Day::told) {
            Some(day) => say::versions::of_a_day(name(version), day).into(),
            None => name(version),
        };
        let cockpit = self.cockpit.clone();
        let report = Button::new(ids::ABOUT_REPORT)
            .label(say::commands::report_a_problem())
            .word(cx.theme().muted_foreground, cx)
            .on_click(move |_, window, cx| {
                window.close_dialog(cx);
                super::open(&cockpit, window, cx);
            });
        let done = Button::new(ids::ABOUT_DONE)
            .label(say::common::close())
            .bright(cx)
            .on_click(|_, window, cx| window.close_dialog(cx));
        let head = v_flex()
            .child(div().type_title().child(say::menu::about()))
            .child(
                div()
                    .type_caption()
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(super::version(cx))),
            );
        v_flex()
            .w_full()
            .gap(space::S5)
            .child(head)
            .child(self.feathers(called, cx))
            .child(told(version, cx))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .child(report)
                    .child(done),
            )
    }
}
