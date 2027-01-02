use std::collections::HashMap;

use ade_core::asked::revealed;
use ade_words as say;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, TestSupportExt, div};

use crate::tokens::{Type, space};
use crate::{fill, ids};

const NAMED: usize = 3;
const LISTED: usize = 12;
const LONGEST: usize = 80;
const SEEN_ANYWAY: usize = 24;
const KEPT_BEFORE: usize = 10;
const BETWEEN: &str = " · ";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Loss {
    count: usize,
    lines: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Losses {
    pub places: Vec<[Loss; 2]>,
    pub all: [Loss; 2],
}

impl Loss {
    fn between(goes: &str, stays: &str) -> Self {
        let mut kept: HashMap<&str, usize> = HashMap::new();
        for line in stays.lines() {
            *kept.entry(line.trim_end()).or_default() += 1;
        }
        let mut loss = Self::default();
        for line in goes.lines().map(str::trim_end) {
            match kept.get_mut(line) {
                Some(left) if *left > 0 => *left -= 1,
                _ if line.is_empty() => {}
                _ => loss.takes(line.trim_start()),
            }
        }
        loss
    }

    fn takes(&mut self, line: &str) {
        self.count += 1;
        if self.lines.len() < LISTED {
            self.lines
                .push(revealed(line).chars().take(LONGEST).collect());
        }
    }

    fn with(&mut self, other: &Self) {
        let room = LISTED.saturating_sub(self.lines.len());
        self.lines.extend(other.lines.iter().take(room).cloned());
        self.count += other.count;
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub(super) fn listed(&self) -> String {
        let more = self.count - self.lines.len();
        let more = (more > 0).then(|| say::code::more_lines(more));
        let lines: Vec<String> = self.lines.iter().cloned().chain(more).collect();
        lines.join("\n")
    }

    fn named(&self, beside: &Self) -> String {
        let named = &self.lines[..self.lines.len().min(NAMED)];
        let cut = named
            .iter()
            .map(|line| where_it_differs(line, &beside.lines));
        cut.collect::<Vec<_>>().join(BETWEEN)
    }
}

fn where_it_differs(line: &str, beside: &[String]) -> String {
    let shared = |other: &String| {
        let pairs = line.chars().zip(other.chars());
        pairs.take_while(|(one, two)| one == two).count()
    };
    let shared = beside.iter().map(shared).max().unwrap_or_default();
    if shared < SEEN_ANYWAY {
        return line.to_owned();
    }
    let letters: Vec<char> = line.chars().collect();
    let mut from = shared - KEPT_BEFORE;
    while from > 0 && letters[from - 1].is_alphanumeric() {
        from -= 1;
    }
    let end: String = letters[from..].iter().collect();
    format!("…{end}")
}

impl Losses {
    pub(super) fn of<'a>(places: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        let mut losses = Self::default();
        for (mine, theirs) in places {
            let here = [Loss::between(theirs, mine), Loss::between(mine, theirs)];
            for (all, one) in losses.all.iter_mut().zip(&here) {
                all.with(one);
            }
            losses.places.push(here);
        }
        losses
    }
}

pub(super) fn both_ways(
    place: &'static str,
    names: [&str; 2],
    losses: &[Loss; 2],
    cx: &App,
) -> Option<Div> {
    let ids = ["mine", "theirs"].map(|side| ids::merge_drops(place, side));
    let cells = of_both(ids, names, losses, cx);
    let rows = v_flex().w_full().min_w_0();
    (!cells.is_empty()).then(|| {
        rows.children(
            cells
                .into_iter()
                .map(|cell| div().w_full().min_w_0().child(cell)),
        )
    })
}

pub(super) fn of_both(
    [mine_at, theirs_at]: [ElementId; 2],
    [mine, theirs]: [&str; 2],
    [of_mine, of_theirs]: &[Loss; 2],
    cx: &App,
) -> Vec<AnyElement> {
    let told = [
        loses(mine_at, mine, [of_mine, of_theirs], cx),
        loses(theirs_at, theirs, [of_theirs, of_mine], cx),
    ];
    told.into_iter().flatten().collect()
}

fn loses(id: ElementId, side: &str, [loss, beside]: [&Loss; 2], cx: &App) -> Option<AnyElement> {
    if loss.count == 0 {
        return None;
    }
    let told = SharedString::from(say::code::drops(side, loss.count));
    let (named, listed) = (loss.named(beside), SharedString::from(loss.listed()));
    let theme = cx.theme();
    let line = h_flex()
        .id(id)
        .min_w_0()
        .gap(space::S2)
        .overflow_hidden()
        .type_note()
        .text_color(fill::idle(cx))
        .aria_label(SharedString::from(format!("{told}: {named}")))
        .tooltip(move |window, cx| Tooltip::new(listed.clone()).build(window, cx))
        .child(div().flex_none().child(told))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_family(theme.mono_font_family.clone())
                .text_color(theme.muted_foreground)
                .child(SharedString::from(named)),
        );
    Some(line.test_support().into_any_element())
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, here};

    use super::*;

    fn told(loss: &Loss) -> (usize, Vec<&str>) {
        (loss.count, loss.lines.iter().map(String::as_str).collect())
    }

    #[test]
    fn only_what_stands_nowhere_on_the_other_side_is_lost() {
        let mine = "{\n  price: 1500,\n\n  size: 300,\n}\n";
        let theirs = "{\n  price: 1400,\n}\n";
        let losses = Losses::of([(mine, theirs)].into_iter());
        let [[here, there]] = losses.places.as_slice() else {
            panic!("there is one place");
        };
        assert_eq!(told(here), (1, vec!["price: 1400,"]));
        assert_eq!(told(there), (2, vec!["price: 1500,", "size: 300,"]));
        assert_eq!(&losses.all, &[here.clone(), there.clone()]);
        let twice = Loss::between("a\na\n", "a\n");
        assert_eq!(told(&twice), (1, vec!["a"]), "the second one is lost");
        assert_eq!(Loss::between("a\n", "b\na\n"), Loss::default());
    }

    #[test]
    fn a_long_line_is_named_from_where_the_other_side_parts_with_it() {
        let two = "return `${(price.cents / 100).toFixed(2)} €`;";
        let none = "return `${(price.cents / 100).toFixed(0)} €`;";
        let [here] = [Losses::of([(two, none)].into_iter()).all];
        assert_eq!(here[0].named(&here[1]), "…100).toFixed(0)} €`;");
        assert_eq!(here[1].named(&here[0]), "…100).toFixed(2)} €`;");
    }

    #[test]
    fn a_sign_nobody_sees_is_named_in_what_is_lost() {
        let loss = Loss::between("price\u{202e}1500\n", "");
        assert_eq!(told(&loss), (1, vec!["price⟨U+202E⟩1500"]));
    }

    #[test]
    fn many_lines_are_counted_and_only_some_are_named() {
        let _english = here(Tongue::English);
        let many: String = (0..20).map(|line| format!("line {line}\n")).collect();
        let places = [(many.as_str(), ""), (many.as_str(), "")];
        let losses = Losses::of(places.into_iter());
        let [kept, dropped] = &losses.all;
        assert_eq!((kept.count, dropped.count), (0, 40));
        assert_eq!(dropped.named(kept), "line 0 · line 1 · line 2");
        assert_eq!(dropped.listed().lines().count(), LISTED + 1);
        assert!(dropped.listed().ends_with("28 more lines"));
    }
}
