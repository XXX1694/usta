use std::collections::BTreeMap;
use std::fmt::Write as _;

use roxmltree::{Document, Node};

use crate::model::Picture;
use ink::{DARK, INK, INKS, brightness};
use kept::{Checked, Left, checked, stays_inside};
use limits::{DEEPEST, HEAVIEST, MOST};

pub use ink::{Change, Judged, Refusal, Seen, Sight};

mod dashes;
mod ink;
mod kept;
mod limits;
mod load;
mod style;
mod tile;

const USES: usize = 120;
const LARGEST: f32 = 4_000.0;
const SPACE: &str = "http://www.w3.org/2000/svg";
const LINKS: &str = "http://www.w3.org/1999/xlink";
const FONT: &str = "-apple-system, '.SF NS', 'SF Pro Text', 'Helvetica Neue', Arial, sans-serif";
const OF_THE_FRAME: [&str; 8] = [
    "width",
    "height",
    "viewBox",
    "class",
    "id",
    "x",
    "y",
    "font-family",
];
const DRAWN: [&str; 23] = [
    "svg",
    "g",
    "defs",
    "symbol",
    "use",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "text",
    "tspan",
    "linearGradient",
    "radialGradient",
    "stop",
    "clipPath",
    "marker",
    "pattern",
    "mask",
    "style",
    "title",
];
const SILENT: [&str; 2] = ["desc", "metadata"];

#[derive(Clone, Debug, PartialEq)]
pub struct Cleaned {
    pub picture: Picture,
    pub left_out: Vec<String>,
    pub is_dark: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unclean(pub String);

impl std::fmt::Display for Unclean {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn no<T>(why: impl Into<String>) -> Result<T, Unclean> {
    Err(Unclean(why.into()))
}

pub fn painted_on_at_most(svg: &str) -> Result<u64, Unclean> {
    limits::kept(svg)
}

struct Broom {
    out: String,
    left_out: BTreeMap<String, usize>,
    count: u64,
    uses: usize,
    dark: usize,
    light: usize,
}

pub fn clean(source: &str) -> Result<Cleaned, Unclean> {
    if source.len() > HEAVIEST {
        return no(format!("The SVG is over {} KB.", HEAVIEST / 1024));
    }
    let start = source.find("<svg").unwrap_or(0);
    let spaced;
    let mut text = source[start..].trim();
    if !text.contains("xmlns=") {
        spaced = text.replacen("<svg", &format!("<svg xmlns=\"{SPACE}\""), 1);
        text = &spaced;
    }
    let linked;
    if text.contains("xlink:") && !text.contains("xmlns:xlink") {
        linked = text.replacen("<svg", &format!("<svg xmlns:xlink=\"{LINKS}\""), 1);
        text = &linked;
    }
    let document = match Document::parse(text) {
        Ok(document) => document,
        Err(error) => return no(format!("The SVG cannot be read: {error}.")),
    };
    let root = document.root_element();
    if root.tag_name().name() != "svg" {
        return no("The text must be one <svg> element.");
    }
    let (left, top, width, height) = frame(&root)?;
    let mut broom = Broom {
        out: String::with_capacity(text.len()),
        left_out: BTreeMap::new(),
        count: 0,
        uses: 0,
        dark: 0,
        light: 0,
    };
    let _ = write!(
        broom.out,
        "<svg xmlns=\"{SPACE}\" width=\"{width}\" height=\"{height}\" viewBox=\"{left} {top} \
         {width} {height}\""
    );
    let own = broom.kept(&root, &OF_THE_FRAME);
    for ink in INKS {
        if !own.iter().any(|(name, _)| *name == ink) {
            let _ = write!(broom.out, " {ink}=\"{INK}\"");
        }
    }
    let _ = write!(broom.out, " font-family=\"{FONT}\"");
    broom.write(&own);
    broom.out.push('>');
    for child in root.children() {
        broom.sweep(child, 1)?;
    }
    broom.out.push_str("</svg>");
    if broom.count == 0 {
        return no("Nothing is left to draw: use shapes, paths and text.");
    }
    limits::check(&broom.out)?;
    Ok(Cleaned {
        picture: Picture {
            svg: broom.out,
            width,
            height,
        },
        left_out: broom
            .left_out
            .into_iter()
            .map(|(name, count)| match count {
                1 => name,
                _ => format!("{name} ×{count}"),
            })
            .collect(),
        is_dark: broom.dark > broom.light * 2 && broom.dark > 2,
    })
}

fn number(text: &str) -> Option<f32> {
    let text = text.trim().trim_end_matches("px");
    text.parse().ok().filter(|value: &f32| value.is_finite())
}

fn frame(root: &Node<'_, '_>) -> Result<(f32, f32, f32, f32), Unclean> {
    let sizes = root.attribute("viewBox").map(|frame| {
        frame
            .split([' ', ',', '\n', '\t'])
            .filter(|part| !part.is_empty())
            .filter_map(number)
            .collect::<Vec<f32>>()
    });
    let (left, top, width, height) = match sizes.as_deref() {
        Some([left, top, width, height]) => (*left, *top, *width, *height),
        _ => {
            let side = |name: &str| root.attribute(name).and_then(number);
            match (side("width"), side("height")) {
                (Some(width), Some(height)) => (0.0, 0.0, width, height),
                _ => return no("The <svg> needs a viewBox, for example viewBox=\"0 0 600 360\"."),
            }
        }
    };
    let is_sound = width >= 1.0 && height >= 1.0 && width <= LARGEST && height <= LARGEST;
    if !is_sound || height / width > 6.0 || width / height > 30.0 {
        return no(format!(
            "The viewBox must be between 1 and {LARGEST} on each side and not a thin strip."
        ));
    }
    Ok((left, top, width, height))
}

fn safe(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

impl Broom {
    fn leave(&mut self, what: impl Into<String>) {
        *self.left_out.entry(what.into()).or_default() += 1;
    }

    fn leave_for(&mut self, why: Left, name: &str) {
        match why {
            Left::Foreign => {}
            Left::Handler => self.leave(name.chars().take(24).collect::<String>()),
            Left::Outside => self.leave("an outside link"),
            Left::Escaped => self.leave("a backslash escape"),
        }
    }

    fn sweep(&mut self, node: Node<'_, '_>, depth: usize) -> Result<(), Unclean> {
        if node.is_text() {
            let parent = node.parent().map(|parent| parent.tag_name().name());
            if matches!(parent, Some("text" | "tspan" | "title")) {
                self.out.push_str(&safe(node.text().unwrap_or_default()));
            }
            return Ok(());
        }
        if !node.is_element() {
            return Ok(());
        }
        let name = node.tag_name().name();
        if SILENT.contains(&name) {
            return Ok(());
        }
        if !DRAWN.contains(&name) {
            self.leave(name.chars().take(24).collect::<String>());
            return Ok(());
        }
        if depth > DEEPEST {
            return no(format!("The SVG is nested deeper than {DEEPEST} levels."));
        }
        if name == "style" {
            let text = node.text().unwrap_or_default();
            match stays_inside(text) {
                Ok(()) => {
                    let _ = write!(self.out, "<style>{}</style>", safe(text));
                }
                Err(Left::Escaped) => self.leave("style with a backslash escape"),
                Err(_) => self.leave("style"),
            }
            return Ok(());
        }
        if name == "use" {
            self.uses += 1;
            let within = |name: &str| node.ancestors().any(|it| it.tag_name().name() == name);
            if self.uses > USES || within("defs") || within("symbol") {
                self.leave("use");
                return Ok(());
            }
        }
        self.count += 1;
        if self.count > MOST {
            return no(format!("The SVG has over {MOST} elements."));
        }
        let _ = write!(self.out, "<{name}");
        let own = self.kept(&node, &[]);
        self.write(&own);
        if !node.has_children() {
            self.out.push_str("/>");
            return Ok(());
        }
        self.out.push('>');
        for child in node.children() {
            self.sweep(child, depth + 1)?;
        }
        let _ = write!(self.out, "</{name}>");
        Ok(())
    }

    fn kept<'a>(&mut self, node: &Node<'a, '_>, passed: &[&str]) -> Vec<(&'a str, Checked)> {
        let mut own: Vec<(&str, Checked)> = Vec::new();
        for attribute in node.attributes() {
            let (name, value) = (attribute.name(), attribute.value());
            if passed.contains(&name) {
                continue;
            }
            let checked = match checked(attribute.namespace(), name, value) {
                Ok(checked) => checked,
                Err(why) => {
                    self.leave_for(why, name);
                    continue;
                }
            };
            if own.iter().any(|(written, _)| *written == name) {
                continue;
            }
            if matches!(name, "fill" | "stroke") {
                self.weigh(node, value);
            }
            own.push((name, checked));
        }
        own
    }

    fn write(&mut self, own: &[(&str, Checked)]) {
        for (name, value) in own {
            let _ = write!(self.out, " {name}=\"{}\"", safe(value.as_str()));
        }
    }

    fn weigh(&mut self, node: &Node<'_, '_>, value: &str) {
        let Some(bright) = brightness(value) else {
            return;
        };
        if bright < DARK {
            self.dark += 1;
        } else if node.is_element() {
            self.light += 1;
        }
    }
}

#[cfg(test)]
mod tests;
