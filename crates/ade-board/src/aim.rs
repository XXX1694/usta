use ade_devices::{Bounds, Node, Target};

const SHOWN: usize = 6;
const LONGEST_NAME: usize = 40;
const NOTHING: &str = "nothing with a name";
const CONTAINERS: [&str; 7] = [
    "screen", "page", "generic", "none", "group", "layout", "view",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Aim {
    pub role: Option<String>,
    pub name: Option<String>,
    pub id: Option<String>,
    pub nth: Option<usize>,
    pub at: Option<(f32, f32)>,
    pub from: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Element(Node),
    Place((i32, i32)),
}

impl Found {
    pub fn target(&self) -> Target {
        match self {
            Found::Element(node) => Target::Element(node.reference.clone()),
            Found::Place((x, y)) => Target::Point { x: *x, y: *y },
        }
    }

    pub fn node(&self) -> Option<&Node> {
        match self {
            Found::Element(node) => Some(node),
            Found::Place(_) => None,
        }
    }
}

fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tail(id: &str) -> &str {
    id.rsplit_once('/').map_or(id, |(_, tail)| tail)
}

fn everyone(tree: &Node) -> Vec<&Node> {
    let mut all = vec![tree];
    let mut next = 0;
    while let Some(node) = all.get(next).copied() {
        next += 1;
        let at = next;
        for (step, child) in node.children.iter().enumerate() {
            all.insert(at + step, child);
        }
    }
    all
}

fn is_container(node: &Node) -> bool {
    CONTAINERS.contains(&node.role.as_str())
}

pub fn names_on(tree: &Node) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for node in everyone(tree) {
        let name = plain(&node.name);
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

impl Aim {
    pub fn named(role: &str, name: &str) -> Self {
        Self {
            role: Some(role.to_owned()),
            name: Some(name.to_owned()),
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.role.is_none() && self.name.is_none() && self.id.is_none() && self.at.is_none()
    }

    pub fn of(node: &Node, tree: &Node, device: &str) -> Self {
        let name = plain(&node.name);
        let known = |text: &str| (!text.is_empty()).then(|| text.to_owned());
        let mut aim = Self {
            role: Some(node.role.clone()).filter(|_| !is_container(node)),
            name: known(&name),
            id: known(tail(&node.id)).filter(|_| name.is_empty()),
            ..Self::default()
        };
        if aim.name.is_none() && aim.id.is_none() {
            return Self {
                at: node.bounds.and_then(|bounds| share(bounds.center(), tree)),
                from: Some(format!("{} on {device}", one(&node.role))),
                ..Self::default()
            };
        }
        let alike = aim.candidates(tree);
        let same = |other: &&Node| other.reference == node.reference;
        if alike.len() > 1 {
            aim.nth = alike.iter().position(same).map(|at| at + 1);
        }
        aim
    }

    pub fn at_point(point: (i32, i32), tree: &Node, device: &str) -> Self {
        let holds = |bounds: Bounds| {
            let (x, y) = (point.0 - bounds.x, point.1 - bounds.y);
            (0..bounds.width).contains(&x) && (0..bounds.height).contains(&y)
        };
        let under = everyone(tree)
            .into_iter()
            .filter(|node| !node.name.trim().is_empty() && !is_container(node))
            .rfind(|node| node.bounds.is_some_and(holds));
        match under {
            Some(node) => Self::of(node, tree, device),
            None => Self {
                at: share(point, tree),
                from: Some(format!("the point {}, {} on {device}", point.0, point.1)),
                ..Self::default()
            },
        }
    }

    fn candidates<'a>(&self, tree: &'a Node) -> Vec<&'a Node> {
        let all = everyone(tree);
        let pick = |wanted: &dyn Fn(&Node) -> bool| -> Vec<&'a Node> {
            all.iter().copied().filter(|node| wanted(node)).collect()
        };
        let role = self.role.as_deref();
        let has_role = |node: &Node| role.is_none_or(|role| node.role == role);
        if let Some(name) = self.name.as_deref().map(plain) {
            let lower = name.to_lowercase();
            let ways: [&dyn Fn(&Node) -> bool; 3] = [
                &|node| has_role(node) && plain(&node.name) == name,
                &|node| !is_container(node) && plain(&node.name) == name,
                &|node| !is_container(node) && plain(&node.name).to_lowercase() == lower,
            ];
            let found = ways.iter().map(|way| pick(way)).find(|it| !it.is_empty());
            if let Some(found) = found {
                return found;
            }
        }
        if let Some(id) = self.id.as_deref() {
            return pick(&|node| !node.id.is_empty() && tail(&node.id) == tail(id));
        }
        if self.name.is_none() && role.is_some() {
            return pick(&has_role);
        }
        Vec::new()
    }

    pub fn find(&self, tree: &Node) -> Option<Found> {
        let candidates = self.candidates(tree);
        let nth = self.nth.unwrap_or(1).max(1) - 1;
        if let Some(node) = candidates.get(nth) {
            let node = Node {
                children: Vec::new(),
                ..(*node).clone()
            };
            return Some(Found::Element(node));
        }
        let only_a_place = self.name.is_none() && self.id.is_none();
        let (width, height) = tree.extent()?;
        let (x, y) = self.at.filter(|_| only_a_place)?;
        let on = |share: f32, side: i32| ((share * side as f32) as i32).clamp(0, side - 1);
        Some(Found::Place((on(x, width), on(y, height))))
    }

    pub fn words(&self) -> String {
        let which = self
            .nth
            .filter(|nth| *nth > 1)
            .map(|nth| format!(" (number {nth})"))
            .unwrap_or_default();
        let role = self.role.as_deref();
        match (&self.name, role, &self.id, self.at) {
            (Some(name), Some(role), ..) => format!("the {role} \"{}\"{which}", short(name)),
            (Some(name), None, ..) => format!("\"{}\"{which}", short(name)),
            (None, _, Some(id), _) => format!("the element with the identifier {id}{which}"),
            (None, _, None, Some((x, y))) => {
                format!("the place {:.0}%, {:.0}%", x * 100.0, y * 100.0)
            }
            (None, Some(role), None, None) => format!("{}{which}", one(role)),
            (None, None, None, None) => "nothing".to_owned(),
        }
    }

    pub fn missed(&self, tree: &Node) -> String {
        format!(
            "looked for {}, the screen shows {}",
            self.words(),
            self.instead(tree)
        )
    }

    fn instead(&self, tree: &Node) -> String {
        let mut names = names_on(tree);
        if let Some(wanted) = &self.name {
            let wanted: Vec<String> = words_in(wanted);
            names.sort_by_key(|name| {
                let shared = words_in(name)
                    .iter()
                    .filter(|it| wanted.contains(it))
                    .count();
                usize::MAX - shared
            });
        }
        if names.is_empty() {
            return NOTHING.to_owned();
        }
        let more = names.len().saturating_sub(SHOWN);
        let shown: Vec<String> = names
            .iter()
            .take(SHOWN)
            .map(|name| format!("\"{}\"", short(name)))
            .collect();
        let rest = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        format!("{}{rest}", shown.join(", "))
    }
}

fn one(role: &str) -> String {
    let article = if role.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {role}")
}

fn words_in(text: &str) -> Vec<String> {
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

pub(crate) fn short(text: &str) -> String {
    let text = plain(text);
    if text.chars().count() <= LONGEST_NAME {
        return text;
    }
    let kept: String = text.chars().take(LONGEST_NAME).collect();
    format!("{}…", kept.trim_end())
}

fn share(point: (i32, i32), tree: &Node) -> Option<(f32, f32)> {
    let (width, height) = tree.extent()?;
    let of = |at: i32, side: i32| (at as f32 / side as f32 * 1000.0).round() / 1000.0;
    Some((of(point.0, width), of(point.1, height)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(role: &str, name: &str, reference: &str, at: [i32; 4]) -> Node {
        Node {
            name: name.to_owned(),
            reference: reference.to_owned(),
            bounds: Some(Bounds {
                x: at[0],
                y: at[1],
                width: at[2],
                height: at[3],
            }),
            ..Node::new(role)
        }
    }

    fn page() -> Node {
        let mut save = node("button", "Save", "e4", [0, 300, 100, 40]);
        save.id = "com.shop:id/save".to_owned();
        let mut icon = node("button", "", "e6", [300, 0, 100, 100]);
        icon.id = "com.shop:id/close".to_owned();
        Node {
            children: vec![
                node("heading", "Your  cart", "e2", [0, 0, 200, 40]),
                node("button", "Remove", "e3", [0, 100, 100, 40]),
                node("button", "Remove", "e5", [0, 200, 100, 40]),
                save,
                icon,
                node("image", "", "e7", [200, 400, 100, 100]),
            ],
            ..node("screen", "", "e1", [0, 0, 400, 800])
        }
    }

    fn reference(aim: &Aim) -> Option<String> {
        aim.find(&page())
            .and_then(|found| found.node().map(|node| node.reference.clone()))
    }

    #[test]
    fn a_target_is_recorded_by_the_most_stable_thing_it_has() {
        let page = page();
        let of = |at: usize| Aim::of(&page.children[at], &page, "Pixel 9");
        assert_eq!(of(0), Aim::named("heading", "Your cart"));
        assert_eq!(of(2).nth, Some(2));
        assert_eq!(of(4).id.as_deref(), Some("close"));
        let place = of(5);
        assert_eq!(place.at, Some((0.625, 0.563)));
        assert_eq!(place.from.as_deref(), Some("an image on Pixel 9"));
        assert!(place.name.is_none() && place.role.is_none());
        for (at, node) in page.children.iter().enumerate().take(5) {
            assert_eq!(reference(&of(at)), Some(node.reference.clone()));
        }
        assert_eq!(place.find(&page), Some(Found::Place((250, 450))));
    }

    #[test]
    fn a_point_is_turned_into_what_lies_under_it() {
        let page = page();
        assert_eq!(
            Aim::at_point((50, 310), &page, "Pixel 9"),
            Aim::named("button", "Save")
        );
        assert_eq!(
            Aim::at_point((390, 790), &page, "Pixel 9").at,
            Some((0.975, 0.988))
        );
    }

    #[test]
    fn another_role_or_other_letters_still_find_it_but_never_a_place_instead_of_a_name() {
        assert_eq!(
            reference(&Aim::named("link", "Save")).as_deref(),
            Some("e4")
        );
        assert_eq!(
            reference(&Aim::named("button", "SAVE")).as_deref(),
            Some("e4")
        );
        let gone = Aim {
            at: Some((0.5, 0.5)),
            ..Aim::named("button", "Pay")
        };
        assert_eq!(gone.find(&page()), None);
    }

    #[test]
    fn a_miss_says_what_was_there_instead_the_closest_first() {
        let missed = Aim::named("button", "Save all").missed(&page());
        assert_eq!(
            missed,
            "looked for the button \"Save all\", the screen shows \"Save\", \"Your cart\", \
             \"Remove\""
        );
        let empty = Aim::named("button", "Pay").missed(&Node::new("screen"));
        assert!(empty.ends_with(NOTHING), "{empty}");
    }
}
