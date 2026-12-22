use std::ops::Range;

use ade_devices::live::{Act, Key, Modifiers, Press};
use gpui_kit::{
    App, Bounds, Context, Entity, InputHandler, KeyDownEvent, Keystroke, Pixels, Point,
    UTF16Selection, Window,
};

use super::screen::Screen;
use crate::shortcuts::FocusComposer;

impl Screen {
    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stroke = &event.keystroke;
        if stroke.key == "escape" && !stroke.modifiers.modified() {
            cx.stop_propagation();
            window.blur(cx);
            window.dispatch_action(Box::new(FocusComposer), cx);
            return;
        }
        if !self.status().source.grip.types || !self.can_be_touched() {
            return;
        }
        if stroke.modifiers.platform && stroke.key == "v" {
            cx.stop_propagation();
            let pasted = cx.read_from_clipboard().and_then(|item| item.text());
            if let Some(text) = pasted.filter(|text| !text.is_empty()) {
                self.live.hand().send(Act::Text(text));
            }
        } else if let Some(press) = press_of(stroke) {
            cx.stop_propagation();
            self.live.hand().send(Act::Press(press));
        }
    }

    fn type_text(&mut self, text: &str) {
        if self.can_be_touched() && !text.is_empty() {
            self.live.hand().send(Act::Text(text.to_owned()));
        }
    }
}

fn press_of(stroke: &Keystroke) -> Option<Press> {
    let held = stroke.modifiers;
    let with = Modifiers {
        command: held.platform,
        control: held.control,
        option: held.alt,
        shift: held.shift,
    };
    let key = match stroke.key.as_str() {
        "enter" => Key::Enter,
        "tab" => Key::Tab,
        "escape" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "left" => Key::Left,
        "right" => Key::Right,
        "up" => Key::Up,
        "down" => Key::Down,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        other if held.platform || held.control => {
            let mut letters = other.chars();
            let letter = letters.next()?;
            letters.next().is_none().then_some(Key::Letter(letter))?
        }
        _ => return None,
    };
    Some(Press { key, with })
}

pub(super) struct Typed {
    screen: Entity<Screen>,
    bounds: Bounds<Pixels>,
    marked: usize,
}

impl Typed {
    pub(super) fn by(screen: Entity<Screen>) -> Self {
        Self {
            screen,
            bounds: Bounds::default(),
            marked: 0,
        }
    }

    pub(super) fn within(self, bounds: Bounds<Pixels>) -> Self {
        Self { bounds, ..self }
    }
}

impl InputHandler for Typed {
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut App,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: 0..0,
            reversed: false,
        })
    }

    fn marked_text_range(&mut self, _: &mut Window, _: &mut App) -> Option<Range<usize>> {
        (self.marked > 0).then_some(0..self.marked)
    }

    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<String> {
        None
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut App,
    ) {
        self.marked = 0;
        self.screen.update(cx, |screen, _| screen.type_text(text));
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        new_text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) {
        self.marked = new_text.encode_utf16().count();
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut App) {
        self.marked = 0;
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Bounds<Pixels>> {
        Some(self.bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<usize> {
        None
    }

    fn apple_press_and_hold_enabled(&mut self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(keystroke: &'static str) -> Option<Press> {
        press_of(&Keystroke::parse(keystroke).ok()?)
    }

    #[test]
    fn keys_go_as_presses_and_letters_as_text() {
        assert_eq!(press("enter"), Some(Press::plain(Key::Enter)));
        assert_eq!(press("tab"), Some(Press::plain(Key::Tab)));
        assert_eq!(press("a"), None);
        assert_eq!(press("shift-a"), None);
        assert_eq!(press("alt-a"), None);
        assert_eq!(press("space"), None);
        let all = press("cmd-a").map(|press| (press.key, press.with.command));
        assert_eq!(all, Some((Key::Letter('a'), true)));
        let word = press("alt-shift-left").map(|press| (press.key, press.with));
        let with = Modifiers {
            option: true,
            shift: true,
            ..Modifiers::default()
        };
        assert_eq!(word, Some((Key::Left, with)));
    }
}
