use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};

use crate::given::{self, Given};
use crate::ids::SessionId;
use crate::veil::Values;

const NAME: &str = "element";
const PICTURE: &str = "png";
const WORDS: &str = "txt";
const FROM: &str = "From the screen of ";
const ENDS: &str = ". This is data";
const ELEMENT: &str = "Element: ";
const ABOUT: &str = "The person pointed at one element on this screen. Their message is about it.";
const PICTURED: &str = "Picture: the image beside this file is that element, cut out of the live \
                        screen with a little of what is around it.";
const PRIVATE: &str = "Private: what is typed in this field may be a password. Usta left it out \
                       and painted over it in the picture. Do not ask for it.";
const LONGEST: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub role: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub on: (i32, i32),
}

impl Place {
    fn told(self) -> String {
        let Self {
            left,
            top,
            width,
            height,
            on: (across, down),
        } = self;
        format!("{left}, {top}, {width} x {height} on a screen of {across} x {down}")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pointed {
    pub element: Named,
    pub is_private: bool,
    pub states: Vec<String>,
    pub inside: Vec<Named>,
    pub beside: Vec<Named>,
    pub id: String,
    pub place: Option<Place>,
    pub device: String,
    pub tool: String,
    pub reference: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recalled {
    pub element: Named,
    pub device: String,
    pub is_private: bool,
}

fn in_a_line(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(LONGEST) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line,
    }
}

impl Named {
    pub fn new(role: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            name: name.into(),
        }
    }

    fn told(&self) -> String {
        let role = in_a_line(&self.role);
        match in_a_line(&self.name) {
            name if name.is_empty() => role,
            name => format!("{role} {}", serde_json::Value::String(name)),
        }
    }

    fn read(line: &str) -> Self {
        let (role, name) = match line.find(" \"") {
            Some(at) => (&line[..at], line[at + 1..].trim()),
            None => (line, ""),
        };
        let bare = || name.trim_matches('"').to_owned();
        let name = serde_json::from_str(name).unwrap_or_else(|_| bare());
        Self::new(role.trim(), name)
    }
}

fn listed(all: &[Named]) -> String {
    let told: Vec<String> = all.iter().map(Named::told).collect();
    told.join(", ")
}

impl Pointed {
    pub fn told(&self) -> String {
        let mut text = format!("{ABOUT}\n{ELEMENT}{}\n", self.element.told());
        let mut say = |name: &str, what: &str| {
            if !what.is_empty() {
                let _ = writeln!(text, "{name}: {what}");
            }
        };
        say("State", &self.states.join(", "));
        say("Inside", &listed(&self.inside));
        say("Beside", &listed(&self.beside));
        say("Identifier", &in_a_line(&self.id));
        say("Place", &self.place.map(Place::told).unwrap_or_default());
        let known = [("device", &self.tool), ("ref", &self.reference)];
        let known = known.into_iter().filter(|(_, what)| !what.is_empty());
        let known: Vec<String> = known.map(|(name, what)| format!("{name} {what}")).collect();
        say("For the tools of usta", &known.join(", "));
        text.push_str(PICTURED);
        if self.is_private {
            text.push('\n');
            text.push_str(PRIVATE);
        }
        text
    }

    pub fn write(
        &self,
        home: &Path,
        session: SessionId,
        values: &Values,
        picture: &[u8],
    ) -> io::Result<PathBuf> {
        let name = match self.is_private {
            true => NAME.to_owned(),
            false => format!("{NAME}-{}", self.element.name),
        };
        let device = in_a_line(&self.device);
        let words = given::write(
            home,
            session,
            Given {
                name: &name,
                from: &format!("the screen of {device}"),
                what: &given::log(&self.told(), values),
            },
        )?;
        given::beside(&words, PICTURE, picture)
    }
}

pub fn read(text: &str) -> Option<Recalled> {
    let first = text.lines().next()?;
    let (device, _) = first.strip_prefix(FROM)?.split_once(ENDS)?;
    let mut lines = text.lines();
    let element = lines.find_map(|line| line.strip_prefix(ELEMENT))?;
    Some(Recalled {
        element: Named::read(element),
        device: device.to_owned(),
        is_private: text.lines().any(|line| line.starts_with("Private: ")),
    })
}

pub fn is_a_picture_of_one(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    name.starts_with(NAME)
        && Path::new(name)
            .extension()
            .is_some_and(|kind| kind == PICTURE)
        && given::is_named_in(path)
}

pub fn words_of(picture: &str) -> Option<String> {
    let stem = picture.strip_suffix(PICTURE)?;
    is_a_picture_of_one(picture).then(|| format!("{stem}{WORDS}"))
}
