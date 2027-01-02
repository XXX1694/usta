use ade_core::pointed::Recalled;
use ade_words as say;

use crate::before::step_told;

type Kind = (&'static [&'static str], fn() -> &'static str);

const LOOK: &str = "look";

const KINDS: [Kind; 17] = [
    (&[LOOK], say::before::before_and_after),
    (&["screen", "page", "application"], say::point::whole_screen),
    (
        &["button", "imagebutton", "popupbutton"],
        say::point::button,
    ),
    (&["link"], say::point::link),
    (
        &[
            "textbox",
            "searchbox",
            "searchfield",
            "textarea",
            "textfield",
            "combobox",
            "spinbutton",
        ],
        say::point::field,
    ),
    (&["text", "paragraph", "status"], say::point::text),
    (&["heading"], say::point::heading),
    (&["image", "figure", "icon"], say::point::image),
    (&["switch"], say::point::switch),
    (&["checkbox"], say::point::checkbox),
    (&["radio", "radiobutton"], say::point::radio),
    (&["tab"], say::point::tab),
    (&["cell", "row", "listitem", "option"], say::point::row),
    (&["list", "table", "grid", "listbox"], say::point::list),
    (&["menuitem", "menu"], say::point::menu),
    (
        &["slider", "progressbar", "progressindicator"],
        say::point::slider,
    ),
    (
        &["dialog", "alertdialog", "sheet", "alert"],
        say::point::dialog,
    ),
];

pub(crate) fn kind_of(role: &str) -> &'static str {
    let mut kinds = KINDS.iter();
    let known = kinds.find(|(roles, _)| roles.iter().any(|known| role.eq_ignore_ascii_case(known)));
    known.map_or_else(say::point::element, |(_, word)| word())
}

pub(crate) fn is_a_look(element: &Recalled) -> bool {
    element.element.role.eq_ignore_ascii_case(LOOK)
}

fn called(element: &Recalled) -> String {
    match is_a_look(element) {
        true => step_told(&element.element.name),
        false => element.element.name.clone(),
    }
}

pub(crate) fn name_of_an_element(element: &Recalled) -> (String, String) {
    let kind = kind_of(&element.element.role).to_owned();
    let device = element.device.split(" (").next().unwrap_or_default();
    match called(element) {
        name if name.is_empty() => (kind, device.to_owned()),
        name => (name, format!("{kind} · {device}")),
    }
}

pub(crate) fn name_and_kind_of_an_element(element: &Recalled) -> String {
    let kind = kind_of(&element.element.role);
    match called(element) {
        name if name.is_empty() => kind.to_owned(),
        name => format!("{name} · {kind}"),
    }
}

#[cfg(test)]
mod tests {
    use ade_core::pointed::Named;

    use super::*;

    #[test]
    fn a_kind_is_a_word_a_person_knows_and_never_the_name_of_a_role() {
        assert_eq!(kind_of("button"), "Button");
        assert_eq!(kind_of("StaticTextThing"), "Element");
        assert_eq!(kind_of("Application"), "Whole screen");
    }

    #[test]
    fn a_compared_step_is_called_by_its_words_without_the_word_of_the_scenario() {
        let look = Recalled {
            element: Named::new("look", "Check: The last currency comes first"),
            device: "Harbor phone (ios)".to_owned(),
            is_private: false,
        };
        assert_eq!(name_of_an_element(&look).0, "The last currency comes first");
    }

    #[test]
    fn an_element_is_called_by_its_name_and_without_one_by_its_kind() {
        let recalled = |name: &str| Recalled {
            element: Named::new("button", name),
            device: "Harbor phone (ios)".to_owned(),
            is_private: false,
        };
        let named = |name| name_of_an_element(&recalled(name));
        let words = |title: &str, note: &str| (title.to_owned(), note.to_owned());
        assert_eq!(named("Sign in"), words("Sign in", "Button · Harbor phone"));
        assert_eq!(named(""), words("Button", "Harbor phone"));
        let in_a_line = |name| name_and_kind_of_an_element(&recalled(name));
        assert_eq!(in_a_line("Sign in"), "Sign in · Button");
        assert_eq!(in_a_line(""), "Button");
    }
}
