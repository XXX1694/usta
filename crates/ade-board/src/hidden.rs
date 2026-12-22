use std::borrow::Cow;
use std::collections::BTreeMap;

use ade_devices::Node;

use crate::aim::Aim;
use crate::scenario::{Act, Expect, Step};

const SHORTEST_PART: usize = 3;

struct Hidden<'a> {
    name: &'a str,
    value: &'a str,
    plain: Vec<char>,
}

fn is_between(letter: char) -> bool {
    let is_unseen =
        matches!(u32::from(letter), 0xad | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x2069);
    let is_a_dash = matches!(u32::from(letter), 0x2d | 0x2010..=0x2015 | 0x2212);
    letter.is_whitespace() || is_a_dash || is_unseen || "().,/".contains(letter)
}

fn plain(text: &str) -> Vec<char> {
    text.chars()
        .filter(|letter| !is_between(*letter))
        .flat_map(char::to_lowercase)
        .collect()
}

fn longest_first(values: &BTreeMap<String, String>) -> Vec<Hidden<'_>> {
    let mut known: Vec<Hidden<'_>> = values
        .iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(name, value)| Hidden {
            name,
            value,
            plain: plain(value),
        })
        .collect();
    known.sort_by_key(|hidden| usize::MAX - hidden.value.len());
    known
}

impl Hidden<'_> {
    fn is_all_of(&self, text: &str, plain_text: &[char]) -> bool {
        text.trim() == self.value.trim() || (!self.plain.is_empty() && self.plain == plain_text)
    }

    fn starts(&self, text: &str) -> Option<usize> {
        if self.plain.len() >= SHORTEST_PART {
            return self.starts_loosely(text);
        }
        let is_long = self.value.chars().count() >= SHORTEST_PART;
        (is_long && text.starts_with(self.value)).then_some(self.value.len())
    }

    fn starts_loosely(&self, text: &str) -> Option<usize> {
        let mut wanted = self.plain.iter();
        for (at, letter) in text.char_indices() {
            if is_between(letter) {
                if at == 0 {
                    return None;
                }
                continue;
            }
            if !letter
                .to_lowercase()
                .all(|given| wanted.next() == Some(&given))
            {
                return None;
            }
            if wanted.as_slice().is_empty() {
                return Some(at + letter.len_utf8());
            }
        }
        None
    }
}

fn is_covered(text: &str, known: &[Hidden<'_>]) -> Option<usize> {
    let (name, _) = text.strip_prefix('{')?.split_once('}')?;
    let is_known = known.iter().any(|hidden| hidden.name == name);
    is_known.then_some(name.len() + 2)
}

pub(crate) fn hide(text: &str, values: &BTreeMap<String, String>) -> String {
    let known = longest_first(values);
    let plain_text = plain(text);
    if let Some(all) = known.iter().find(|it| it.is_all_of(text, &plain_text)) {
        return format!("{{{}}}", all.name);
    }
    let mut shown = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(letter) = rest.chars().next() {
        let found = known
            .iter()
            .find_map(|hidden| Some((hidden.name, hidden.starts(rest)?)));
        let passed = if let Some(length) = is_covered(rest, &known) {
            shown.push_str(&rest[..length]);
            length
        } else if let Some((name, length)) = found {
            shown.push('{');
            shown.push_str(name);
            shown.push('}');
            length
        } else {
            shown.push(letter);
            letter.len_utf8()
        };
        rest = &rest[passed..];
    }
    shown
}

fn cover(text: &mut String, values: &BTreeMap<String, String>) -> bool {
    if text.is_empty() {
        return false;
    }
    let shown = hide(text, values);
    let has_changed = shown != *text;
    *text = shown;
    has_changed
}

pub(crate) fn hide_in(page: &mut Node, values: &BTreeMap<String, String>) -> bool {
    if values.is_empty() {
        return false;
    }
    let mut showed = cover(&mut page.name, values);
    showed |= cover(&mut page.value, values);
    for child in &mut page.children {
        showed |= hide_in(child, values);
    }
    showed
}

pub(crate) fn as_the_page_is_read<'a>(
    step: &'a Step,
    values: &BTreeMap<String, String>,
) -> Cow<'a, Step> {
    if values.is_empty() {
        return Cow::Borrowed(step);
    }
    let mut step = step.clone();
    let named = |aim: &mut Aim| {
        if let Some(name) = &mut aim.name {
            cover(name, values);
        }
    };
    match &mut step.act {
        Act::Tap(aim) | Act::WaitFor(aim) => named(aim),
        Act::Type { into: on, .. } | Act::Swipe { on, .. } => on.iter_mut().for_each(named),
        Act::Check { of, expect, .. } => {
            named(of);
            if let Expect::Text(text) | Expect::Value(text) = expect {
                cover(text, values);
            }
        }
        Act::Open(_) | Act::Press(_) | Act::Wait(_) | Act::Note(_) => {}
    }
    step.own.values_mut().for_each(named);
    Cow::Owned(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(known: &[(&str, &str)]) -> BTreeMap<String, String> {
        let known = known.iter();
        known
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn a_value_is_hidden_wherever_it_shows_and_a_short_one_only_when_it_stands_alone() {
        let values = values(&[
            ("user", "aigerim"),
            ("mail", "aigerim@example.com"),
            ("floor", "7"),
        ]);
        assert_eq!(hide("Hello aigerim!", &values), "Hello {user}!");
        assert_eq!(hide("aigerim@example.com", &values), "{mail}");
        assert_eq!(hide("17 tickets", &values), "17 tickets");
        assert_eq!(hide("7", &values), "{floor}");
    }

    #[test]
    fn a_value_is_hidden_however_the_screen_writes_it() {
        let values = values(&[
            ("card", "4242424242424242"),
            ("phone", "+7 701 123 45 67"),
            ("iban", "KZ86 125K ZT50 0410 0100"),
            ("dashes", "---"),
        ]);
        for shown in [
            "4242 4242 4242 4242",
            "4242-4242-4242-4242",
            "4242\u{a0}4242\u{202f}4242\u{2011}4242",
        ] {
            assert_eq!(hide(shown, &values), "{card}");
            let within = hide(&format!("Card {shown}, valid"), &values);
            assert_eq!(within, "Card {card}, valid");
        }
        assert_eq!(hide("Call +7 (701) 123-45-67.", &values), "Call {phone}.");
        assert_eq!(hide("kz86125kzt5004100100", &values), "{iban}");
        assert_eq!(hide("a --- b", &values), "a {dashes} b");
        assert_eq!(hide("4242 4242 4242", &values), "4242 4242 4242");
    }

    #[test]
    fn what_is_hidden_already_stays_as_it_is() {
        let values = values(&[("password", "password"), ("user", "word")]);
        let once = hide("My password is password, a word", &values);
        assert_eq!(once, "My {password} is {password}, a {user}");
        assert_eq!(hide(&once, &values), once);
    }
}
