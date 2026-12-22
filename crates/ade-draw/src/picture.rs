use std::collections::BTreeMap;
use std::fmt::Write as _;

use roxmltree::{Document, Node};

use crate::model::Picture;

const HEAVIEST: usize = 256 * 1024;
const MOST: usize = 4_000;
const DEEPEST: usize = 32;
const USES: usize = 120;
const LARGEST: f32 = 4_000.0;
const SPACE: &str = "http://www.w3.org/2000/svg";
const LINKS: &str = "http://www.w3.org/1999/xlink";
const INK: &str = "#ededed";
const FONT: &str = "-apple-system, SF Pro Text, Helvetica Neue, Helvetica, Arial, sans-serif";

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

struct Broom {
    out: String,
    left_out: BTreeMap<String, usize>,
    count: usize,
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
         {width} {height}\" fill=\"{INK}\" color=\"{INK}\" font-family=\"{FONT}\""
    );
    for attribute in root.attributes() {
        let known = ["width", "height", "viewBox", "class", "id", "x", "y"];
        if !known.contains(&attribute.name()) {
            broom.attribute(
                &root,
                attribute.namespace(),
                attribute.name(),
                attribute.value(),
            );
        }
    }
    broom.out.push('>');
    for child in root.children() {
        broom.sweep(child, 1)?;
    }
    broom.out.push_str("</svg>");
    if broom.count == 0 {
        return no("Nothing is left to draw: use shapes, paths and text.");
    }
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

fn points_inside(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    let links = value.match_indices("url(");
    let mut inside = links.map(|(at, _)| value[at + 4..].trim_start_matches(['"', '\'', ' ']));
    inside.all(|link| link.starts_with('#'))
        && !value.contains("@import")
        && !value.contains("javascript:")
        && !value.contains("data:")
}

impl Broom {
    fn leave(&mut self, what: impl Into<String>) {
        *self.left_out.entry(what.into()).or_default() += 1;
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
            if points_inside(text) {
                let _ = write!(self.out, "<style>{}</style>", safe(text));
            } else {
                self.leave("style");
            }
            return Ok(());
        }
        if name == "use" {
            self.uses += 1;
            let within = |name: &str| node.ancestors().any(|it| it.has_tag_name((SPACE, name)));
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
        for attribute in node.attributes() {
            self.attribute(
                &node,
                attribute.namespace(),
                attribute.name(),
                attribute.value(),
            );
        }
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

    fn attribute(&mut self, node: &Node<'_, '_>, space: Option<&str>, name: &str, value: &str) {
        let is_link = name == "href";
        if space.is_some_and(|space| space != LINKS) || (space.is_some() && !is_link) {
            return;
        }
        if name.to_ascii_lowercase().starts_with("on") {
            self.leave(name.chars().take(24).collect::<String>());
            return;
        }
        if (is_link && !value.trim().starts_with('#')) || !points_inside(value) {
            self.leave("an outside link");
            return;
        }
        if matches!(name, "fill" | "stroke") {
            self.weigh(node, value);
        }
        let _ = write!(self.out, " {name}=\"{}\"", safe(value));
    }

    fn weigh(&mut self, node: &Node<'_, '_>, value: &str) {
        let Some(bright) = brightness(value) else {
            return;
        };
        if bright < 0.16 {
            self.dark += 1;
        } else if node.is_element() {
            self.light += 1;
        }
    }
}

fn brightness(value: &str) -> Option<f32> {
    let value = value.trim().to_ascii_lowercase();
    if value == "black" {
        return Some(0.0);
    }
    let hex = value.strip_prefix('#')?;
    let digits: Vec<u32> = hex
        .chars()
        .map(|it| it.to_digit(16))
        .collect::<Option<_>>()?;
    let part = |ix: usize| match digits.len() {
        3 | 4 => Some(digits[ix] * 17),
        6 | 8 => Some(digits[ix * 2] * 16 + digits[ix * 2 + 1]),
        _ => None,
    };
    let (red, green, blue) = (part(0)?, part(1)?, part(2)?);
    Some((red as f32 * 0.3 + green as f32 * 0.59 + blue as f32 * 0.11) / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_keeps_its_shapes_and_loses_what_is_not_drawn() {
        let found = clean(
            "<?xml version=\"1.0\"?><svg viewBox=\"0 0 200 100\" onload=\"x()\"><script>alert(1)</script>\
             <defs><linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#2ddcc8\"/></linearGradient></defs>\
             <rect width=\"50\" height=\"20\" fill=\"url(#g)\" onclick=\"y()\"/>\
             <image href=\"https://example.com/a.png\"/><image href=\"data:image/png;base64,AA\"/>\
             <a href=\"https://example.com\"><text>go</text></a>\
             <foreignObject><div>hi</div></foreignObject><text x=\"1\" y=\"9\">A &lt; B</text>\
             <rect fill=\"url(https://example.com/#x)\"/><use href=\"other.svg#a\"/></svg>",
        )
        .unwrap();
        let svg = &found.picture.svg;
        for gone in [
            "script",
            "alert",
            "onclick",
            "onload",
            "example.com",
            "base64",
            "div",
            "image",
        ] {
            assert!(!svg.contains(gone), "{gone} is still in {svg}");
        }
        assert!(svg.contains("url(#g)") && svg.contains("A &lt; B"));
        assert!(svg.contains("fill=\"#ededed\""));
        assert_eq!((found.picture.width, found.picture.height), (200.0, 100.0));
        assert_eq!(
            found.left_out,
            [
                "a",
                "an outside link ×2",
                "foreignObject",
                "image ×2",
                "onclick",
                "onload",
                "script"
            ]
        );
        assert!(roxmltree::Document::parse(svg).is_ok());
    }

    #[test]
    fn a_picture_has_limits_and_says_them() {
        let why = |text: &str| clean(text).unwrap_err().0;
        assert!(why("<svg><rect/></svg>").contains("viewBox"));
        assert!(why("<svg viewBox=\"0 0 10 9000\"><rect/></svg>").contains("viewBox"));
        assert!(why("<html/>").contains("<svg>"));
        assert!(why("<svg viewBox=\"0 0 9 9\"><script/></svg>").contains("Nothing"));
        assert!(why(&"x".repeat(HEAVIEST + 1)).contains("KB"));
        let many = format!(
            "<svg viewBox=\"0 0 9 9\">{}</svg>",
            "<path/>".repeat(MOST + 1)
        );
        assert!(why(&many).contains("elements"));
        let deep = format!(
            "<svg viewBox=\"0 0 9 9\">{}{}</svg>",
            "<g>".repeat(DEEPEST + 2),
            "</g>".repeat(DEEPEST + 2)
        );
        assert!(why(&deep).contains("nested"));
        let bomb =
            "<!DOCTYPE svg [<!ENTITY a \"aaaa\">]><svg viewBox=\"0 0 9 9\"><text>&a;</text></svg>";
        assert!(clean(bomb).is_err());
    }

    #[test]
    fn a_shape_cannot_multiply_itself() {
        let nested = "<svg viewBox=\"0 0 9 9\"><defs><g id=\"a\"><path d=\"M0 0\"/><use href=\"#a\"/></g></defs>\
                      <use href=\"#a\"/></svg>";
        let found = clean(nested).unwrap();
        assert_eq!(found.picture.svg.matches("<use").count(), 1);
        assert_eq!(found.left_out, ["use"]);
    }

    #[test]
    fn dark_ink_on_the_black_page_is_noticed() {
        let dark = "<svg viewBox=\"0 0 9 9\"><path stroke=\"#111\"/><path stroke=\"black\"/><path fill=\"#1a1a1a\"/></svg>";
        assert!(clean(dark).unwrap().is_dark);
        let light = dark.replace("#111", "#eee").replace("black", "#2ddcc8");
        assert!(!clean(&light).unwrap().is_dark);
    }
}
