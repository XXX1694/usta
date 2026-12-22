use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::device::Target;
use crate::live::Area;

const FOCUSED: &str = "focused";
const FIELDS: [&str; 5] = [
    "textbox",
    "searchbox",
    "searchfield",
    "combobox",
    "spinbutton",
];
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
    #[serde(skip)]
    pub secret: bool,
    #[serde(skip)]
    pub id: String,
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

    pub fn is_field(&self) -> bool {
        FIELDS.contains(&self.role.as_str())
    }

    pub fn focused_field(&self) -> Option<&Node> {
        let focused = self.states.iter().any(|state| state == FOCUSED);
        if focused && self.is_field() {
            return Some(self);
        }
        self.children.iter().find_map(Node::focused_field)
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

    pub fn place_of(&self, target: &Target) -> Option<Area> {
        let (width, height) = self.extent()?;
        let bounds = match target {
            Target::Point { x, y } => Bounds {
                x: *x,
                y: *y,
                ..Bounds::default()
            },
            Target::Element(reference) if reference.is_empty() => return None,
            Target::Element(reference) => self
                .find(reference)?
                .bounds
                .filter(|bounds| !bounds.is_empty())?,
        };
        let share = |of: i32, whole: i32| of as f32 / whole as f32;
        Some(Area {
            left: share(bounds.x, width),
            top: share(bounds.y, height),
            width: share(bounds.width, width),
            height: share(bounds.height, height),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(reference: &str, x: i32, y: i32, width: i32, height: i32) -> Node {
        Node {
            reference: reference.to_owned(),
            bounds: Some(Bounds {
                x,
                y,
                width,
                height,
            }),
            ..Node::new("button")
        }
    }

    #[test]
    fn the_field_with_the_focus_is_a_field_and_not_the_page_around_it() {
        let focused = |role: &str, children| Node {
            states: vec![FOCUSED.to_owned()],
            children,
            ..Node::new(role)
        };
        let page = focused("page", vec![Node::new("textbox")]);
        assert_eq!(page.focused_field(), None);
        let page = focused(
            "page",
            vec![Node::new("button"), focused("textbox", vec![])],
        );
        assert_eq!(page.focused_field(), page.children.last());
    }

    #[test]
    fn the_place_of_an_element_is_a_share_of_the_screen() {
        let tree = Node {
            children: vec![placed("e2", 100, 200, 200, 100), placed("e3", 0, 0, 0, 0)],
            ..placed("e1", 0, 0, 400, 800)
        };
        let place = tree.place_of(&Target::Element("e2".to_owned()));
        assert_eq!(
            place,
            Some(Area {
                left: 0.25,
                top: 0.25,
                width: 0.5,
                height: 0.125
            })
        );
        assert_eq!(tree.place_of(&Target::Element("e3".to_owned())), None);
        assert_eq!(tree.place_of(&Target::Element("e9".to_owned())), None);
        let point = tree.place_of(&Target::Point { x: 200, y: 400 });
        assert_eq!(point.map(|area| (area.left, area.top)), Some((0.5, 0.5)));
        assert_eq!(
            Node::new("page").place_of(&Target::Point { x: 1, y: 1 }),
            None
        );
    }
}
