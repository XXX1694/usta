use ade_words as say;
use gpui_kit::{App, font};

use super::shelf::Shelf;
use super::{Fonts, Look};
use crate::theme::{MONO_FONT, UI_FONT};

pub const SYSTEM: &str = "system";
const SERIF: &str = "New York";
const MONO: &str = "monospaced";
#[cfg(target_os = "macos")]
const SERIF_FONT: &str = ".AppleSystemUIFontSerif";
#[cfg(not(target_os = "macos"))]
const SERIF_FONT: &str = SERIF;
const ALWAYS: [&str; 3] = [SYSTEM, SERIF, MONO];
const KNOWN: [&str; 4] = ["Helvetica Neue", "PT Sans", "Georgia", "Charter"];
const NOWHERE: &str = ".usta-has-no-such-font";
const STAND_INS: [&str; 4] = ["Helvetica", "Arial", "IBM Plex Sans", "Lilex"];

pub(super) fn family_of(name: &str) -> &str {
    match name {
        SYSTEM => UI_FONT,
        SERIF => SERIF_FONT,
        MONO => MONO_FONT,
        name => name,
    }
}

pub fn name_of(name: &str) -> &str {
    match name {
        SYSTEM => say::settings::the_system_one(),
        MONO => say::settings::monospaced(),
        name => name,
    }
}

fn is_there(name: &str, cx: &App) -> bool {
    if ALWAYS.contains(&name) {
        return true;
    }
    let shelf = cx.try_global::<Shelf>();
    if let Some(there) = shelf.and_then(Shelf::fonts) {
        return there.contains(name);
    }
    let system = cx.text_system();
    let resolved = |name: &str| system.resolve_font(&font(name.to_owned()));
    STAND_INS.contains(&name) || resolved(name) != resolved(NOWHERE)
}

pub(super) fn with(look: Look, chosen: Option<&str>, cx: &App) -> Look {
    let Fonts { words, code } = look.fonts;
    let words = chosen.map(str::to_owned).or(words);
    Look {
        fonts: Fonts {
            words: words.filter(|name| is_there(name, cx)),
            code: code.filter(|name| is_there(name, cx)),
        },
        ..look
    }
}

pub fn offered(cx: &App) -> Vec<&'static str> {
    let shelf = cx.try_global::<Shelf>();
    let there = shelf.and_then(Shelf::fonts);
    let is_known = |name: &&str| there.is_some_and(|there| there.contains(*name));
    let known = KNOWN.into_iter().filter(is_known);
    ALWAYS.into_iter().chain(known).collect()
}

pub fn lost<'a>(wanted: Option<&'a str>, worn: &Look) -> Option<&'a str> {
    wanted.filter(|wanted| worn.fonts.words.as_deref() != Some(*wanted))
}

#[cfg(test)]
mod tests {
    use super::super::usual;
    use super::*;

    #[test]
    fn a_plain_name_leads_to_a_family_of_macos() {
        assert_eq!(family_of(SYSTEM), UI_FONT);
        assert_eq!(family_of(MONO), MONO_FONT);
        assert_eq!(family_of(SERIF), SERIF_FONT);
        assert_eq!(family_of("Georgia"), "Georgia");
    }

    #[test]
    fn a_font_is_lost_when_the_look_wears_another_one() {
        let mut worn = usual().clone();
        assert_eq!(lost(Some("Kesh Sans"), &worn), Some("Kesh Sans"));
        assert_eq!(lost(None, &worn), None);
        worn.fonts.words = Some("Kesh Sans".to_owned());
        assert_eq!(lost(Some("Kesh Sans"), &worn), None);
    }

    #[gpui_kit::test]
    fn a_family_that_is_not_on_this_mac_is_not_worn(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            let asks = |words: &str| Look {
                fonts: Fonts {
                    words: Some(words.to_owned()),
                    code: Some("Kesh Mono".to_owned()),
                },
                ..usual().clone()
            };
            let worn = |look, chosen| with(look, chosen, cx).fonts;
            assert_eq!(worn(asks("Kesh Sans"), None), Fonts::default());
            assert_eq!(worn(asks("Helvetica"), Some("Kesh Sans")).words, None);
            for name in [SYSTEM, SERIF, MONO, "Helvetica"] {
                let words = worn(asks("Kesh Sans"), Some(name)).words;
                assert_eq!(words.as_deref(), Some(name));
            }
        });
    }

    #[gpui_kit::test]
    fn only_what_stands_on_this_mac_is_offered(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(offered(cx), ALWAYS, "the list is not read yet");
            cx.set_global(Shelf::where_there_is("Georgia"));
            assert_eq!(offered(cx), [SYSTEM, SERIF, MONO, "Georgia"]);
            assert!(is_there("Georgia", cx) && is_there(SERIF, cx));
            assert!(!is_there("Charter", cx) && !is_there("Helvetica", cx));
        });
    }
}
