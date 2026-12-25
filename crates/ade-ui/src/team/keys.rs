use gpui_kit::{Context, KeyDownEvent, Window};

use super::TeamView;
use super::plan::Place;
use crate::shortcuts::FocusComposer;

impl TeamView {
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.keystroke.modifiers.modified() {
            return false;
        }
        let key = event.keystroke.key.as_str();
        if self.member.is_some() {
            match key {
                "escape" | "left" => self.close_member(cx),
                "up" | "down" => self.scroll_page(key == "down"),
                _ => return false,
            }
            return true;
        }
        let holds = self.walk.is_focused(window);
        if self.is_a_score(cx) && self.time_key(key, holds, window, cx) {
            return true;
        }
        match key {
            "right" if !event.is_held => match self.walk.here() {
                Some(Place::Member(member)) => self.open_member(member, cx),
                Some(Place::Talk) => self.turn_the_talk(cx),
                Some(fold) => self.open_fold(fold, cx),
                None => return false,
            },
            "enter" | "space" if holds && !event.is_held => match self.walk.here() {
                Some(Place::Member(member)) => self.press_member(member, window, cx),
                Some(Place::Talk) | None => return false,
                Some(fold) => self.open_fold(fold, cx),
            },
            "up" | "down" | "home" | "end" => {
                self.walk.step(key);
                self.walked = true;
                window.focus(self.walk.focus(), cx);
            }
            _ => return false,
        }
        true
    }

    fn time_key(
        &mut self,
        key: &str,
        holds: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let is_live = self.film.is_none();
        match key {
            "left" | "right" => self.steps_in_time(key == "right", cx),
            "space" if !is_live || !holds => self.toggle_film(cx),
            "escape" if is_live => window.dispatch_action(Box::new(FocusComposer), cx),
            "escape" => self.close_film(cx),
            _ => return false,
        }
        true
    }
}
