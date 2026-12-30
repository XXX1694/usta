use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Action, App, Div, Keystroke, SharedString, Window, div};

use crate::tokens::{Type, size, space};

const HELD: &str = "⌃⌥⇧⌘";
const BETWEEN: char = '+';

fn split(keys: &str) -> Vec<String> {
    let mut caps: Vec<String> = Vec::new();
    let mut rest = keys;
    while let Some(held) = rest.chars().next().filter(|key| HELD.contains(*key)) {
        caps.push(held.to_string());
        rest = &rest[held.len_utf8()..];
    }
    let words = rest.split(BETWEEN).filter(|word| !word.is_empty());
    caps.extend(words.map(str::to_owned));
    if rest.ends_with(BETWEEN) {
        caps.push(BETWEEN.to_string());
    }
    caps
}

pub fn first_keys(action: &dyn Action, window: &Window) -> Option<String> {
    let binding = window.bindings_for_action(action).into_iter().next()?;
    let stroke = binding.keystrokes().first()?;
    Some(Kbd::format(&Keystroke {
        modifiers: *stroke.modifiers(),
        key: stroke.key().into(),
        key_char: None,
    }))
}

pub fn key_caps(action: &dyn Action, window: &Window, cx: &App) -> Option<Div> {
    first_keys(action, window).map(|keys| caps(&keys, cx))
}

pub fn caps_of(stroke: &'static str, cx: &App) -> Option<Div> {
    let stroke = Keystroke::parse(stroke).ok()?;
    Some(caps(&Kbd::format(&stroke), cx))
}

pub fn caps(keys: &str, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .flex_none()
        .gap(space::S0_5)
        .children(split(keys).into_iter().map(|key| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(size::KEY)
                .min_w(size::ICON)
                .type_caption()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(key))
        }))
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn every_held_key_gets_a_cap_of_its_own() {
        assert_eq!(split("⇧⌘F"), ["⇧", "⌘", "F"]);
        assert_eq!(split("⌃Tab"), ["⌃", "Tab"]);
        assert_eq!(split("⌘⏎"), ["⌘", "⏎"]);
        assert_eq!(split("Ctrl+Shift+P"), ["Ctrl", "Shift", "P"]);
        assert_eq!(split("⌘+"), ["⌘", "+"]);
    }
}
