use ade_core::{Layout, SessionId};
use ade_ui::cockpit::PanelTab;
use ade_ui::{ids, layout_memory};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Background, Bounds, Pixels, TestAppContext, VisualTestContext, px, size};

use super::failing::{Desk, Stage, headline};
use super::mac::until;
use super::pointer::bounds;
use super::wakeups::{UNTIL_IT_STANDS, pass};
use super::{agent_screen, frame, wait_until};

pub const ASKS_TWICE: &str = "echo 'Choose a look'; hear; echo 'Trust this folder?'; hear
start; hear; prompt; answer \"Done.\"; rest\n";
const NEVER_SET_UP: &str = "{}";

pub struct Newcomer<'a> {
    pub stage: Stage,
    pub desk: Desk,
    pub id: SessionId,
    pub cx: &'a mut VisualTestContext,
}

impl<'a> Newcomer<'a> {
    pub fn begins(cx: &'a mut TestAppContext, room: (f32, f32), panel: bool) -> Self {
        cx.update(|cx| layout_memory::install(None, Layout::default(), cx));
        let stage = Stage::new(ASKS_TWICE);
        let (desk, cx) = stage.opens(cx);
        cx.simulate_resize(size(px(room.0), px(room.1)));
        let config = stage.settings(NEVER_SET_UP);
        desk.cockpit
            .update(cx, |cockpit, _| cockpit.read_greetings_from(Some(config)));
        let id = desk.begins(stage.folder.path(), cx);
        if !panel {
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
            pass(UNTIL_IT_STANDS, cx);
        }
        wait_until(cx, "the first question", |cx| {
            agent_screen(&desk.shell, id, cx).contains("Choose a look")
        });
        frame(cx);
        Self {
            stage,
            desk,
            id,
            cx,
        }
    }

    pub fn is_asked(&mut self) {
        until(self.cx, "the first question to be told", |cx| {
            !headline(cx).is_empty()
        });
    }

    pub fn answers(&mut self) {
        self.cx.update(|window, cx| window.press("enter", cx));
    }

    pub fn examples(&mut self) -> Vec<Option<Pixels>> {
        (0..3)
            .map(|at| bounds(self.cx, ids::first_task(at)).map(|row| row.top()))
            .collect()
    }

    pub fn places(&mut self) -> Vec<Option<Bounds<Pixels>>> {
        (0..3)
            .map(|at| bounds(self.cx, ids::first_task(at)))
            .collect()
    }

    pub fn types_there(&mut self) -> bool {
        self.cx
            .update(|window, cx| self.desk.cockpit.read(cx).types_in_a_terminal(window, cx))
    }

    pub fn panel(&mut self) -> (bool, PanelTab) {
        self.desk.cockpit.read_with(self.cx, |cockpit, _| {
            (cockpit.panel_shown(), cockpit.panel_tab())
        })
    }

    pub fn answers_both(&mut self) {
        self.stage.config(false);
        self.answers();
        wait_until(self.cx, "the second question", |cx| {
            agent_screen(&self.desk.shell, self.id, cx).contains("Trust this folder?")
        });
        self.stage.config(true);
        self.answers();
        self.desk.is_ready(self.id, self.cx);
        frame(self.cx);
    }
}

pub fn ground(id: &'static str, cx: &mut VisualTestContext) -> Option<Background> {
    let place = bounds(cx, id).unwrap();
    fills(place, cx).into_iter().next()
}

pub fn fills(place: Bounds<Pixels>, cx: &mut VisualTestContext) -> Vec<Background> {
    cx.update(|window, _| {
        let place = place.scale(window.scale_factor());
        let painted = window.painted_quads().into_iter();
        let under = painted.filter(|quad| {
            let apart = quad.bounds.origin - place.origin;
            let near = |side: gpui_kit::ScaledPixels| side.0.abs() < 1.5;
            near(apart.x) && near(apart.y) && near(quad.bounds.size.width - place.size.width)
        });
        under
            .map(|quad| quad.background)
            .filter(|ground| !ground.is_transparent())
            .collect()
    })
}
