use gpui_kit::{Context, KeyDownEvent, Window};

use super::TeamView;
use crate::motion::now;

impl TeamView {
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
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
        if self.film.is_some() && self.film_key(key, cx) {
            return true;
        }
        match key {
            "enter" | "space" | "right" if !event.is_held => match self.walk.here() {
                Some(member) => self.open_member(member, cx),
                None => return false,
            },
            "up" | "down" | "home" | "end" => {
                self.walk.step(key);
            }
            _ => return false,
        }
        true
    }

    fn film_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let at = now(cx);
        match (key, &mut self.film) {
            ("space", _) => self.toggle_film(cx),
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
