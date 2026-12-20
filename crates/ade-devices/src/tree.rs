use std::fmt::Write;

use serde::{Deserialize, Serialize};

const CONTAINERS: [&str; 6] = ["generic", "none", "group", "layout", "view", "other"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Bounds {
    pub fn center(self) -> (i32, i32) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    pub fn is_empty(self) -> bool {
        self.width <= 0 || self.height <= 0
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    #[serde(rename = "ref", default, skip_serializing_if = "String::is_empty")]
    pub reference: String,
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Bounds>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

impl Node {
    pub fn new(role: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            ..Self::default()
        }
    }

    pub fn find(&self, reference: &str) -> Option<&Node> {
        if self.reference == reference {
            return Some(self);
        }
        self.children.iter().find_map(|child| child.find(reference))
    }

    pub fn extent(&self) -> Option<(i32, i32)> {
        let own = self
            .bounds
            .filter(|bounds| !bounds.is_empty())
            .map(|bounds| (bounds.x + bounds.width, bounds.y + bounds.height));
        own.or_else(|| {
            self.children
                .iter()
                .filter_map(Node::extent)
                .reduce(|one, other| (one.0.max(other.0), one.1.max(other.1)))
        })
    }

    pub fn count(&self) -> usize {
        1 + self.children.iter().map(Node::count).sum::<usize>()
    }

    pub fn compact(self) -> Node {
        let mut kept = self.squeezed();
        match kept.len() {
            1 => kept.remove(0),
            _ => Node {
                role: "screen".to_owned(),
                children: kept,
                ..Node::default()
            },
        }
    }

    fn squeezed(mut self) -> Vec<Node> {
        self.children = self.children.into_iter().flat_map(Node::squeezed).collect();
        if self.says_something() {
            if self.repeats_its_only_child() {
                self.children.clear();
            }
            return vec![self];
        }
        self.children
    }

    fn says_something(&self) -> bool {
        let container = CONTAINERS
            .iter()
            .any(|role| self.role.eq_ignore_ascii_case(role));
        !container || !self.name.is_empty() || !self.value.is_empty()
    }

    fn repeats_its_only_child(&self) -> bool {
        match self.children.as_slice() {
            [only] => {
                only.children.is_empty()
                    && only.role.eq_ignore_ascii_case("text")
                    && only.name == self.name
            }
            _ => false,
        }
    }

    pub fn outline(&self) -> String {
        let mut text = String::new();
        self.write_outline(0, &mut text);
        text
    }

    fn write_outline(&self, depth: usize, text: &mut String) {
        let _ = write!(text, "{}- {}", "  ".repeat(depth), self.role);
        if !self.name.is_empty() {
            let _ = write!(text, " {:?}", self.name);
        }
        if !self.value.is_empty() {
            let _ = write!(text, " value={:?}", self.value);
        }
        if !self.states.is_empty() {
            let _ = write!(text, " ({})", self.states.join(", "));
        }
        if !self.reference.is_empty() {
            let _ = write!(text, " [{}]", self.reference);
        }
        text.push('\n');
        for child in &self.children {
            child.write_outline(depth + 1, text);
        }
    }
}
