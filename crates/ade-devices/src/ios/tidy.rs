use crate::tree::{Bounds, Node};

const SAYING_NOTHING: [&str; 3] = ["image", "text", "scrollarea"];
const ACTED_ON: [&str; 5] = ["button", "cell", "link", "switch", "textbox"];

struct Seen(Vec<(String, String, String, Bounds)>);

pub(super) fn tidy(mut tree: Node) -> Node {
    let mut seen = Seen(Vec::new());
    tidy_children(&mut tree, &mut seen);
    tree
}

fn tidy_children(parent: &mut Node, seen: &mut Seen) {
    let children = std::mem::take(&mut parent.children);
    for mut child in children {
        let again = seen.notes(&child);
        tidy_children(&mut child, seen);
        if again || repeats(&child, parent) {
            parent.children.append(&mut child.children);
        } else if !(child.children.is_empty() && says_nothing(&child)) {
            parent.children.push(child);
        }
    }
}

fn says_nothing(node: &Node) -> bool {
    node.name.is_empty() && node.value.is_empty() && SAYING_NOTHING.contains(&node.role.as_str())
}

fn repeats(child: &Node, parent: &Node) -> bool {
    let same_name =
        child.name == parent.name || (child.name.is_empty() && child.role == parent.role);
    let same_value = child.value.is_empty() || child.value == parent.value;
    let covered = child.role == parent.role || ACTED_ON.contains(&parent.role.as_str());
    covered && same_name && same_value && !parent.name.is_empty() && child.states == parent.states
}

impl Seen {
    fn notes(&mut self, node: &Node) -> bool {
        let Some(bounds) = node.bounds.filter(|bounds| !bounds.is_empty()) else {
            return false;
        };
        if node.name.is_empty() {
            return false;
        }
        let known = self.0.iter().any(|(role, name, value, at)| {
            *at == bounds && *name == node.name && *role == node.role && *value == node.value
        });
        if !known {
            self.0.push((
                node.role.clone(),
                node.name.clone(),
                node.value.clone(),
                bounds,
            ));
        }
        known
    }
}
