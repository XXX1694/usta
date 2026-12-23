use gpui_kit::{Context, KeyDownEvent, Window};

use super::TeamView;
use super::plan::Place;
use crate::motion::now;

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
        if self.film.is_some() && self.film_key(key, holds, cx) {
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

    fn film_key(&mut self, key: &str, holds: bool, cx: &mut Context<Self>) -> bool {
        let at = now(cx);
        match (key, &mut self.film) {
            ("space", _) if holds => self.toggle_film(cx),
            ("left" | "right", Some(film)) => {
                film.step(key == "right", at);
                self.stepping = None;
            }
            ("escape", _) => self.close_film(cx),
            _ => return false,
        }
        true
    }
}
