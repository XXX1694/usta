use std::sync::Arc;

use ade_core::{QueueDo, Routine, RoutineDo, RoutineId, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Div, Entity, MouseButton, Pixels, SharedString, TestSupportExt,
    Window, div,
};

use super::super::keys::{Acts, Keys, Spot};
use super::super::line::{part_frame, sign};
use super::task::{entry, lines_of, of_its_project, over_the_name};
use crate::cockpit::Cockpit;
use crate::queue::routine;
use crate::surface::Joint;
use crate::tokens::{Type, home, press, share, size, space};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;
use crate::{ids, new_task};

#[derive(Clone)]
pub(in crate::home) struct Line {
    pub(in crate::home) id: RoutineId,
    is_on: bool,
    name: SharedString,
    when: SharedString,
    project: SharedString,
    said: SharedString,
    lines: usize,
    is_leaving: bool,
    pub(in crate::home) joint: Joint,
}

fn turns(cockpit: &mut Cockpit, id: RoutineId, on: bool, cx: &mut gpui_kit::Context<Cockpit>) {
    cockpit.tells_the_queue(QueueDo::Routine(RoutineDo::Turn(id, on)), cx);
}

fn room_for_words(room: Pixels) -> Pixels {
    let inside = room + home::AROUND_A_LINE - space::S2 * 2.;
    inside - home::SWITCH - space::S2 * 2. - size::ICON.px()
}

impl Line {
    pub(super) fn of(
        (known, joint): (&Arc<Routine>, Joint),
        room: Pixels,
        cockpit: &Cockpit,
        window: &Window,
        cx: &App,
    ) -> Self {
        let project = cockpit.state().project(known.project());
        let project: SharedString = project.map(|it| it.name.clone()).unwrap_or_default().into();
        let when: SharedString = routine::when(known, time::now()).into();
        let said = of_its_project(&project, &when);
        Self {
            id: known.id,
            is_on: known.is_on,
            name: routine::name(known).into(),
            when,
            project,
            lines: lines_of(&said, room_for_words(room), window, cx),
            said,
            is_leaving: cockpit.is_leaving_its_schedule(known.id),
            joint,
        }
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        home::LINE_TWO.px() + size::META_LINE.px() * (self.lines - 1) as f32
    }

    fn spoken(&self) -> SharedString {
        say::queue::schedule_spoken(&*self.name, &*self.when, &*self.project).into()
    }

    pub(in crate::home) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (id, spot) = (self.id, Spot::Routine(self.id));
        let acts = keys.acts(spot, window, cx);
        let (opens, leaves) = (cockpit.clone(), cockpit.clone());
        let press = move |window: &mut Window, cx: &mut App| match opens
            .read(cx)
            .is_leaving_its_schedule(id)
        {
            true => opens.update(cx, |cockpit, cx| cockpit.keeps_its_schedule(id, cx)),
            false => new_task::reschedule(&opens, id, window, cx),
        };
        let row = h_flex().id(ids::routine(id)).size_full();
        let row = keys
            .walkable(row, spot, self.spoken(), press, cx)
            .gap(space::S2)
            .child(
                sign(h_flex().h(size::BODY_LINE).child(self.switch(cockpit, cx)))
                    .w(home::SWITCH)
                    .items_start()
                    .pt(over_the_name()),
            )
            .child(self.words(cx))
            .child(self.last_place(cockpit, acts, cx))
            .test_support()
            .map(|row| keys.stop(spot, row, cx));
        let frame = ids::routine_line(id);
        let line = part_frame(frame, self.joint, self.height(), keys, spot, window, cx)
            .on_key_down(move |event, _, cx| {
                let pressed = &event.keystroke;
                if pressed.key == "backspace" && !pressed.modifiers.modified() {
                    cx.stop_propagation();
                    leaves.update(cx, |it, cx| it.takes_off_the_schedule(id, cx));
                }
            })
            .child(row);
        line.into_any_element()
    }

    fn switch(&self, cockpit: &Entity<Cockpit>, cx: &App) -> impl IntoElement {
        let (id, cockpit) = (self.id, cockpit.clone());
        let told = match self.is_on {
            true => say::queue::turn_off(),
            false => say::queue::turn_on(),
        };
        div()
            .id(ids::routine_switch(id))
            .when(self.is_leaving, |switch| switch.invisible())
            .when(!self.is_on, |switch| switch.opacity(share::RESTS))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Switch::new(ids::routine_turns(id))
                    .accessibility_label(told)
                    .tooltip(told)
                    .checked(self.is_on)
                    .color(cx.theme().muted_foreground)
                    .tab_stop(false)
                    .small()
                    .on_click(move |wanted: &bool, _, cx| {
                        cx.stop_propagation();
                        let on = *wanted;
                        cockpit.update(cx, |cockpit, cx| turns(cockpit, id, on, cx));
                    }),
            )
            .test_support()
    }

    fn words(&self, cx: &App) -> Div {
        let theme = cx.theme();
        let (ink, said) = match (self.is_leaving, self.is_on) {
            (true, _) => (theme.muted_foreground, say::queue::removed().into()),
            (false, true) => (theme.foreground, self.said.clone()),
            (false, false) => (theme.muted_foreground, self.said.clone()),
        };
        let name = div()
            .min_w_0()
            .truncate()
            .type_body()
            .font_medium()
            .text_color(ink)
            .child(self.name.clone())
            .test_text(self.name.clone());
        let said = div()
            .w_full()
            .h(size::META_LINE * self.lines as f32)
            .line_clamp(self.lines)
            .text_ellipsis()
            .type_meta()
            .tabular()
            .text_color(theme.muted_foreground)
            .child(said.clone())
            .test_text(said);
        v_flex().flex_1().min_w_0().child(name).child(said)
    }

    fn last_place(&self, cockpit: &Entity<Cockpit>, acts: Acts, cx: &App) -> Div {
        let place = h_flex().relative().flex_none().h_full().justify_end();
        if self.is_leaving {
            let (id, keeps) = (self.id, cockpit.clone());
            let undo = Button::new(ids::routine_undo(id))
                .label(say::queue::undo())
                .word(cx.theme().foreground, cx)
                .mr(-press::PAD)
                .on_click(move |_, _, cx| {
                    keeps.update(cx, |cockpit, cx| cockpit.keeps_its_schedule(id, cx));
                });
            return place.child(undo);
        }
        let near = acts == Acts::Shown;
        place.w(size::ICON).child(
            self.menu(cockpit)
                .absolute()
                .right(-space::S0_5)
                .top_0()
                .bottom_0()
                .items_center()
                .when(!near, |menu| {
                    menu.invisible()
                        .group_hover(ROW_GROUP, |menu| menu.visible())
                }),
        )
    }

    fn menu(&self, cockpit: &Entity<Cockpit>) -> Div {
        let (id, is_on, cockpit) = (self.id, self.is_on, cockpit.clone());
        let turn = match is_on {
            true => say::queue::turn_off(),
            false => say::queue::turn_on(),
        };
        h_flex()
            .flex_none()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Button::new(ids::routine_menu(id))
                    .ghost()
                    .xsmall()
                    .icon(IconName::Ellipsis)
                    .tooltip(say::queue::schedule_actions())
                    .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                        let run = say::queue::run_now();
                        let menu = entry(menu, run, &cockpit, false, move |it, cx| {
                            it.tells_the_queue(QueueDo::Routine(RoutineDo::RunNow(id)), cx);
                        });
                        let menu = entry(menu, turn, &cockpit, false, move |it, cx| {
                            turns(it, id, !is_on, cx);
                        });
                        let remove = say::queue::remove();
                        entry(menu.separator(), remove, &cockpit, false, move |it, cx| {
                            it.takes_off_the_schedule(id, cx);
                        })
                    }),
            )
    }
}
