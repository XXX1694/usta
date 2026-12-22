use std::collections::HashMap;

use ade_devices::Node;

const MASK: &str = "••••";
const MOST_LINES: usize = 14;
const MOST_SHARE: usize = 3;
const MOST_GONE: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Changes {
    Nothing,
    Few { lines: Vec<String>, kept: usize },
    AnotherScreen,
}

fn everyone(tree: &Node) -> Vec<&Node> {
    let mut all = vec![tree];
    all.extend(tree.children.iter().flat_map(everyone));
    all
}

fn line_of(node: &Node) -> String {
    let alone = Node {
        children: Vec::new(),
        ..node.clone()
    };
    alone.outline().trim_end().to_owned()
}

fn by_reference(tree: &Node) -> HashMap<&str, &Node> {
    let referred = everyone(tree)
        .into_iter()
        .filter(|node| !node.reference.is_empty());
    referred
        .map(|node| (node.reference.as_str(), node))
        .collect()
}

fn before_was(then: &Node, now: &Node) -> String {
    let mut was = Vec::new();
    if then.name != now.name {
        was.push(format!("{:?}", then.name));
    }
    if then.value != now.value {
        was.push(format!("value={:?}", then.value));
    }
    if then.states != now.states {
        let states = then.states.join(", ");
        was.push(if states.is_empty() {
            "without a state".to_owned()
        } else {
            states
        });
    }
    format!(", was {}", was.join(" "))
}

pub(super) fn changes(before: &Node, now: &Node) -> Changes {
    let (then, today) = (by_reference(before), everyone(now));
    let mut lines = Vec::new();
    let mut kept = 0;
    for node in &today {
        match then.get(node.reference.as_str()) {
            Some(known) if line_of(known) == line_of(node) => kept += 1,
            Some(known) => lines.push(format!("{}{}", line_of(node), before_was(known, node))),
            None if node.reference.is_empty() => {}
            None => lines.push(format!("{}, new", line_of(node))),
        }
    }
    let present = by_reference(now);
    let is_gone =
        |node: &&Node| !node.reference.is_empty() && !present.contains_key(node.reference.as_str());
    let gone: Vec<&Node> = everyone(before).into_iter().filter(is_gone).collect();
    if lines.is_empty() && gone.is_empty() {
        return Changes::Nothing;
    }
    let moved = lines.len() + gone.len();
    if kept == 0 || lines.len() > MOST_LINES || moved * MOST_SHARE > today.len().max(MOST_LINES) * 2
    {
        return Changes::AnotherScreen;
    }
    let named = gone.iter().filter(|node| !node.name.is_empty());
    let named: Vec<String> = named.map(|node| line_of(node)).collect();
    lines.extend(
        named
            .iter()
            .take(MOST_GONE)
            .map(|line| format!("{line}, gone")),
    );
    let more = gone.len().saturating_sub(named.len().min(MOST_GONE));
    if more > 0 {
        lines.push(format!("- and {more} more gone"));
    }
    Changes::Few { lines, kept }
}

pub(super) fn covered(text: &mut String, secrets: &[String]) {
    for secret in secrets {
        if text.contains(secret.as_str()) {
            *text = text.replace(secret.as_str(), MASK);
        }
    }
}

pub(super) fn hidden(mut tree: Node, secrets: &[String]) -> Node {
    covered(&mut tree.name, secrets);
    covered(&mut tree.value, secrets);
    let children = std::mem::take(&mut tree.children);
    tree.children = children
        .into_iter()
        .map(|child| hidden(child, secrets))
        .collect();
    tree
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(role: &str, name: &str, reference: &str) -> Node {
        Node {
            name: name.to_owned(),
            reference: reference.to_owned(),
            ..Node::new(role)
        }
    }

    fn page(children: Vec<Node>) -> Node {
        Node {
            children,
            ..node("page", "Cart", "e1")
        }
    }

    fn rows(from: usize, count: usize) -> Vec<Node> {
        (from..from + count)
            .map(|at| node("text", &format!("Row {at}"), &format!("e{at}")))
            .collect()
    }

    #[test]
    fn a_small_change_is_told_line_by_line_with_what_was_before() {
        let mut before = rows(10, 9);
        before.push(Node {
            states: vec!["disabled".to_owned()],
            ..node("button", "Pay", "e5")
        });
        before.push(node("text", "No tickets yet", "e6"));
        let mut now = rows(10, 9);
        now.push(node("button", "Pay", "e5"));
        now.push(node("text", "1 ticket", "e30"));
        let told = changes(&page(before.clone()), &page(now));
        let Changes::Few { lines, kept } = told else {
            panic!("{told:?}");
        };
        assert_eq!(kept, 10);
        assert_eq!(
            lines,
            [
                "- button \"Pay\" [e5], was disabled",
                "- text \"1 ticket\" [e30], new",
                "- text \"No tickets yet\" [e6], gone",
            ]
        );
        assert_eq!(
            changes(&page(before.clone()), &page(before)),
            Changes::Nothing
        );
    }

    #[test]
    fn another_screen_is_not_told_as_a_list_of_changes() {
        let told = changes(&page(rows(10, 12)), &page(rows(50, 12)));
        assert_eq!(told, Changes::AnotherScreen);
    }

    #[test]
    fn a_secret_is_covered_wherever_the_screen_shows_it() {
        let shown = Node {
            value: "it is hunter2!".to_owned(),
            ..node("text", "hunter2", "e2")
        };
        let covered = hidden(page(vec![shown]), &["hunter2".to_owned()]);
        assert_eq!(covered.children[0].name, "••••");
        assert_eq!(covered.children[0].value, "it is ••••!");
    }
}
