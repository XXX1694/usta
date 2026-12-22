use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use crate::tree::Node;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Kind {
    role: String,
    name: String,
    id: String,
}

struct Seen {
    kind: Kind,
    own: u64,
    speaks: bool,
    around: u64,
    beside: Rc<[u64]>,
    reference: String,
}

#[derive(Debug, Default)]
pub(crate) struct Steady {
    known: Option<Node>,
    given: u64,
}

fn words_of(node: &Node, words: &mut DefaultHasher) {
    (&node.role, &node.name).hash(words);
    for child in &node.children {
        words_of(child, words);
    }
}

fn heard(node: &Node) -> u64 {
    let mut words = DefaultHasher::new();
    words_of(node, &mut words);
    words.finish()
}

fn says_something(node: &Node) -> bool {
    !node.name.is_empty() || node.children.iter().any(says_something)
}

fn walk(node: &Node, parent: u64, beside: &Rc<[u64]>, seen: &mut Vec<Seen>) {
    let own = heard(node);
    seen.push(Seen {
        kind: Kind {
            role: node.role.clone(),
            name: node.name.clone(),
            id: node.id.clone(),
        },
        own,
        speaks: says_something(node),
        around: own.rotate_left(1) ^ parent,
        beside: Rc::clone(beside),
        reference: node.reference.clone(),
    });
    let speaking = node.children.iter().filter(|child| says_something(child));
    let inside: Rc<[u64]> = speaking.map(heard).collect();
    for child in &node.children {
        walk(child, own, &inside, seen);
    }
}

fn seen_in(page: &Node) -> Vec<Seen> {
    let mut seen = Vec::new();
    walk(page, 0, &Rc::from([]), &mut seen);
    seen
}

impl Seen {
    fn is_in_other_company(&self, now: &Seen) -> bool {
        let others = |seen: &Seen| -> Vec<u64> {
            let beside = seen.beside.iter().copied();
            beside.filter(|other| *other != seen.own).collect()
        };
        let (then, today) = (others(self), others(now));
        let in_both = then.iter().any(|other| today.contains(other));
        !then.is_empty() && !today.is_empty() && !in_both
    }
}

fn grouped<K: Eq + Hash>(seen: &[Seen], by: impl Fn(&Seen) -> K) -> HashMap<K, Vec<usize>> {
    let mut groups: HashMap<K, Vec<usize>> = HashMap::new();
    for (at, one) in seen.iter().enumerate() {
        groups.entry(by(one)).or_default().push(at);
    }
    groups
}

fn number_in(reference: &str) -> u64 {
    reference
        .strip_prefix('e')
        .and_then(|number| number.parse().ok())
        .unwrap_or_default()
}

fn kept(before: &[Seen], now: &[Seen]) -> Vec<Option<String>> {
    let mut kept = vec![None; now.len()];
    let (old, new) = (
        grouped(before, |seen| seen.kind.clone()),
        grouped(now, |seen| seen.kind.clone()),
    );
    let around = |all: &[Seen], places: &[usize], wanted: u64| -> Vec<usize> {
        let alike = places.iter().copied();
        alike.filter(|at| all[*at].around == wanted).collect()
    };
    let saying = |all: &[Seen], places: &[usize], wanted: u64| -> Vec<usize> {
        let alike = places.iter().copied();
        alike.filter(|at| all[*at].own == wanted).collect()
    };
    for (kind, places) in &new {
        let Some(known) = old.get(kind) else { continue };
        if let ([one], [other]) = (known.as_slice(), places.as_slice()) {
            if !before[*one].is_in_other_company(&now[*other]) {
                kept[*other] = Some(before[*one].reference.clone());
            }
            continue;
        }
        for at in places {
            let words = now[*at].own;
            let (then, today) = (saying(before, known, words), saying(now, places, words));
            if now[*at].speaks
                && let ([one], [_]) = (then.as_slice(), today.as_slice())
            {
                kept[*at] = Some(before[*one].reference.clone());
                continue;
            }
            let here = now[*at].around;
            let (then, today) = (around(before, known, here), around(now, places, here));
            if then.len() == today.len()
                && let Some(place) = today.iter().position(|other| other == at)
            {
                kept[*at] = Some(before[then[place]].reference.clone());
            }
        }
    }
    kept
}

impl Steady {
    pub(crate) fn named(&mut self, mut page: Node) -> Node {
        let now = seen_in(&page);
        let mut references = match &self.known {
            Some(known) => kept(&seen_in(known), &now),
            None => now
                .iter()
                .map(|seen| Some(seen.reference.clone()))
                .collect(),
        };
        let most = references.iter().flatten().map(|it| number_in(it)).max();
        self.given = self.given.max(most.unwrap_or_default());
        for reference in references.iter_mut().filter(|it| it.is_none()) {
            self.given += 1;
            *reference = Some(format!("e{}", self.given));
        }
        let mut references = references.into_iter().flatten();
        rename(&mut page, &mut references);
        self.known = Some(page.clone());
        page
    }
}

fn rename(node: &mut Node, references: &mut impl Iterator<Item = String>) {
    if let Some(reference) = references.next() {
        node.reference = reference;
    }
    for child in &mut node.children {
        rename(child, references);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbered(rows: &[(&str, &[&str])]) -> Node {
        let mut number = 1;
        let mut next = || {
            number += 1;
            format!("e{number}")
        };
        let mut children = Vec::new();
        for (role, names) in rows {
            let reference = next();
            let inside = names.iter().map(|name| Node {
                name: (*name).to_owned(),
                reference: next(),
                ..Node::new(if *name == "Remove" { "button" } else { "text" })
            });
            children.push(Node {
                children: inside.collect(),
                reference,
                ..Node::new(*role)
            });
        }
        Node {
            reference: "e1".to_owned(),
            children,
            ..Node::new("screen")
        }
    }

    fn listed(node: &Node) -> Vec<(String, String)> {
        let mut all = vec![(node.name.clone(), node.reference.clone())];
        all.extend(node.children.iter().flat_map(listed));
        all
    }

    fn reference<'a>(all: &'a [(String, String)], name: &str, nth: usize) -> &'a str {
        let mut named = all.iter().filter(|(known, _)| known == name);
        &named.nth(nth).expect("it is there").1
    }

    const APPLE: (&str, &[&str]) = ("row", &["Apple", "Remove"]);
    const PEAR: (&str, &[&str]) = ("row", &["Pear", "Remove"]);
    const PLUM: (&str, &[&str]) = ("row", &["Plum", "Remove"]);

    #[test]
    fn what_is_the_same_keeps_its_reference_when_something_comes_before_it() {
        let mut steady = Steady::default();
        let first = listed(&steady.named(numbered(&[APPLE, PEAR])));
        assert_eq!(reference(&first, "Pear", 0), "e6");
        let second = listed(&steady.named(numbered(&[PLUM, APPLE, PEAR])));
        assert_eq!(
            reference(&second, "Apple", 0),
            reference(&first, "Apple", 0)
        );
        assert_eq!(reference(&second, "Pear", 0), "e6");
        assert_eq!(
            reference(&second, "Remove", 2),
            reference(&first, "Remove", 1)
        );
        let fresh = reference(&second, "Remove", 0);
        assert!(first.iter().all(|(_, known)| known != fresh), "{second:?}");
    }

    #[test]
    fn a_row_without_a_name_is_known_by_its_words_when_the_page_around_it_loads() {
        let row = |words: &'static [&'static str]| ("button", words);
        let (net, apps) = (row(&["Network", "Wi-Fi"]), row(&["Apps", "Recent"]));
        let mut steady = Steady::default();
        let first = steady.named(numbered(&[net, apps, row(&["Storage"])]));
        let second = steady.named(numbered(&[net, apps, row(&["Storage", "85% used"])]));
        let references = |page: &Node| -> Vec<String> {
            page.children
                .iter()
                .map(|row| row.reference.clone())
                .collect()
        };
        assert_eq!(references(&second)[..2], references(&first)[..2]);
        assert_ne!(references(&second)[2], references(&first)[2]);
    }

    #[test]
    fn a_neighbour_never_takes_over_the_reference_of_what_is_gone() {
        let mut steady = Steady::default();
        let first = listed(&steady.named(numbered(&[APPLE, PEAR])));
        let second = listed(&steady.named(numbered(&[PEAR])));
        assert_eq!(
            reference(&second, "Remove", 0),
            reference(&first, "Remove", 1)
        );
        let third = listed(&steady.named(numbered(&[PLUM])));
        for nth in 0..2 {
            let gone = reference(&first, "Remove", nth);
            assert_ne!(
                reference(&third, "Remove", 0),
                gone,
                "it belongs to another row"
            );
        }
        let twins = [("row", ["Remove"].as_slice()), ("row", &["Remove"])];
        let twins = listed(&steady.named(numbered(&twins)));
        assert_ne!(
            reference(&twins, "Remove", 0),
            reference(&twins, "Remove", 1)
        );
    }
}
