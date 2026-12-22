use std::collections::BTreeMap;

use ade_devices::Node;

const SHORTEST_PART: usize = 3;

pub(crate) fn hide(text: &str, values: &BTreeMap<String, String>) -> String {
    let mut shown = text.to_owned();
    let mut longest_first: Vec<(&String, &String)> = values.iter().collect();
    longest_first.sort_by_key(|(_, value)| usize::MAX - value.len());
    for (name, value) in longest_first {
        let is_long = value.chars().count() >= SHORTEST_PART;
        if is_long && shown.contains(value.as_str()) {
            shown = shown.replace(value.as_str(), &format!("{{{name}}}"));
        } else if !value.is_empty() && shown.trim() == value {
            shown = format!("{{{name}}}");
        }
    }
    shown
}

pub(crate) fn hide_in(page: &mut Node, values: &BTreeMap<String, String>) {
    if values.is_empty() {
        return;
    }
    for text in [&mut page.name, &mut page.value] {
        if !text.is_empty() {
            *text = hide(text, values);
        }
    }
    for child in &mut page.children {
        hide_in(child, values);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_hidden_wherever_it_shows_and_a_short_one_only_when_it_stands_alone() {
        let values = BTreeMap::from([
            ("user".to_owned(), "aigerim".to_owned()),
            ("mail".to_owned(), "aigerim@example.com".to_owned()),
            ("floor".to_owned(), "7".to_owned()),
        ]);
        assert_eq!(hide("Hello aigerim!", &values), "Hello {user}!");
        assert_eq!(hide("aigerim@example.com", &values), "{mail}");
        assert_eq!(hide("17 tickets", &values), "17 tickets");
        assert_eq!(hide("7", &values), "{floor}");
    }
}
