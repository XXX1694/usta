mod hit;
mod shot;
mod still;

use crate::live::Area;
use crate::private::{is_hidden_already, names_a_password};
use crate::tree::{Bounds, Node};

const SCREEN: &str = "screen";
const WHOLE: f32 = 0.97;
const MASK: &str = "••••";
const SHORTEST_SECRET: usize = 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spot {
    pub area: Area,
    pub paint: i64,
    pub id: Option<String>,
    pub is_private: bool,
}

impl From<Area> for Spot {
    fn from(area: Area) -> Self {
        Self {
            area,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub reference: String,
    pub role: String,
    pub name: String,
    pub id: String,
    pub states: Vec<String>,
    pub bounds: Option<Bounds>,
    pub area: Area,
    pub parent: Option<usize>,
    pub is_private: bool,
    paint: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch {
    parts: Vec<Part>,
    size: Option<(i32, i32)>,
}

fn is_whole(area: Area) -> bool {
    area.width >= WHOLE && area.height >= WHOLE
}

fn in_sight(area: Area) -> Option<Area> {
    let (left, top) = (area.left.max(0.0), area.top.max(0.0));
    let right = (area.left + area.width).min(1.0);
    let bottom = (area.top + area.height).min(1.0);
    (right > left && bottom > top).then_some(Area {
        left,
        top,
        width: right - left,
        height: bottom - top,
    })
}

#[derive(Default)]
struct Walk {
    typed: Vec<String>,
    asks_for_a_password: bool,
}

impl Walk {
    fn is_private(&mut self, node: &Node) -> bool {
        if !node.is_field() {
            self.asks_for_a_password |= names_a_password(&node.name);
            return node.secret;
        }
        let was_asked = std::mem::take(&mut self.asks_for_a_password);
        let is_named_so = names_a_password(&node.name) || names_a_password(&node.id);
        node.secret || is_named_so || (was_asked && says_no_name(node))
    }
}

fn says_no_name(node: &Node) -> bool {
    let name = node.name.trim();
    name.is_empty() || is_hidden_already(name) || name == node.value.trim()
}

fn name_of(node: &Node, is_private: bool) -> String {
    let says_what_is_typed = !node.is_field()
        || is_hidden_already(&node.name)
        || (!node.value.is_empty() && node.name.contains(&node.value));
    match is_private && says_what_is_typed {
        true => String::new(),
        false => node.name.split_whitespace().collect::<Vec<_>>().join(" "),
    }
}

fn typed_into(node: &Node, typed: &mut Vec<String>) {
    let inside = node.children.iter().map(|child| child.name.as_str());
    for text in inside.chain([node.value.as_str()]) {
        let text = text.trim();
        if text.chars().count() >= SHORTEST_SECRET && !is_hidden_already(text) {
            typed.push(text.to_owned());
        }
    }
    for child in &node.children {
        typed_into(child, typed);
    }
}

impl Sketch {
    pub fn of(tree: &Node, spot: impl Fn(&Node) -> Option<Spot>) -> Self {
        let whole = Part {
            role: SCREEN.to_owned(),
            area: Area {
                width: 1.0,
                height: 1.0,
                ..Area::default()
            },
            ..Part::default()
        };
        let mut sketch = Self {
            parts: vec![whole],
            size: tree.extent(),
        };
        let mut walk = Walk::default();
        sketch.take(tree, 0, &spot, &mut walk);
        sketch.without(&walk.typed)
    }

    fn take(
        &mut self,
        node: &Node,
        parent: usize,
        spot: &impl Fn(&Node) -> Option<Spot>,
        walk: &mut Walk,
    ) {
        let found = spot(node);
        let is_told_private = found.as_ref().is_some_and(|spot| spot.is_private);
        let is_private = walk.is_private(node) || is_told_private;
        if is_private {
            typed_into(node, &mut walk.typed);
        }
        let seen = found.and_then(|spot| Some((in_sight(spot.area)?, spot)));
        let at = match seen {
            Some((area, _)) if is_whole(area) && !node.is_field() => {
                let screen = &mut self.parts[0];
                if screen.name.is_empty() {
                    screen.name = name_of(node, is_private);
                }
                parent
            }
            Some((area, spot)) => {
                self.parts.push(Part {
                    reference: node.reference.clone(),
                    role: node.role.clone(),
                    name: name_of(node, is_private),
                    id: spot.id.unwrap_or_else(|| node.id.clone()),
                    states: node.states.clone(),
                    bounds: node.bounds,
                    area,
                    parent: Some(parent),
                    is_private,
                    paint: spot.paint,
                });
                self.parts.len() - 1
            }
            None => parent,
        };
        if node.is_field() || is_private {
            return;
        }
        for child in &node.children {
            self.take(child, at, spot, walk);
        }
    }

    #[must_use]
    pub fn without(mut self, secrets: &[String]) -> Self {
        for part in &mut self.parts {
            for secret in secrets {
                for text in [&mut part.name, &mut part.id] {
                    if text.contains(secret.as_str()) {
                        *text = text.replace(secret.as_str(), MASK);
                    }
                }
            }
        }
        self
    }

    #[must_use]
    pub(crate) fn called(mut self, name: impl Fn(&Part) -> Option<String>) -> Self {
        for part in &mut self.parts {
            if let Some(name) = name(part) {
                part.reference = name;
            }
        }
        self
    }

    pub fn part(&self, at: usize) -> Option<&Part> {
        self.parts.get(at)
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    pub fn size(&self) -> Option<(i32, i32)> {
        self.size
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
