use std::collections::HashMap;

use roxmltree::{Document, Node, NodeId};

use super::load::Load;
use super::{Unclean, dashes, no, style};

pub(super) const HEAVIEST: usize = 256 * 1024;
pub(super) const MOST: u64 = 4_000;
pub(super) const DEEPEST: usize = 16;
const KEPT_HEAVIEST: usize = 2 * 1024 * 1024;
const LETTERS: u64 = 20_000;
const LINE: u64 = 2_000;
const POINTS: u64 = 250_000;
const LAYERS: u64 = 120;
const SHADED: u64 = 240;
const COPIED_DEEP: usize = 64;
const TEMPLATES: usize = 8;
const SEEN_THROUGH: u64 = 8;
const VEILS: u64 = 1_000;
const DASHES: f64 = 200_000.0;
const LAYERED: [&str; 3] = ["mask", "clipPath", "pattern"];
const SHADES: [&str; 2] = ["linearGradient", "radialGradient"];
const POINTED: [&str; 4] = ["path", "line", "polyline", "polygon"];
const MARKS: [&str; 3] = ["marker-start", "marker-mid", "marker-end"];
const FITTED: [&str; 2] = ["svg", "symbol"];
const OWN_UNITS: &str = "A pattern needs patternUnits=\"userSpaceOnUse\", with its width and \
                         height in the units of the picture.";

struct Scale<'a, 'input> {
    named: HashMap<&'a str, Node<'a, 'input>>,
    known: HashMap<NodeId, Load>,
    open: Vec<NodeId>,
    on_every_line: u64,
    sheets: style::Sheets<'a>,
    sides: (f64, f64),
}

pub(super) fn kept(svg: &str) -> Result<u64, Unclean> {
    if svg.len() > KEPT_HEAVIEST {
        return no(format!("The SVG is over {} KB.", KEPT_HEAVIEST / 1024));
    }
    check(svg)
}

pub(super) fn check(svg: &str) -> Result<u64, Unclean> {
    let document = match Document::parse(svg) {
        Ok(document) => document,
        Err(error) => return no(format!("The SVG cannot be read: {error}.")),
    };
    let elements = || document.descendants().filter(Node::is_element);
    let mut scale = Scale {
        named: HashMap::new(),
        known: HashMap::new(),
        open: Vec::new(),
        on_every_line: 0,
        sheets: style::Sheets::default(),
        sides: sides(&document.root_element()),
    };
    for node in elements() {
        if let Some(id) = node.attribute("id") {
            scale.named.entry(id).or_insert(node);
        }
    }
    let sheets: Vec<&str> = elements()
        .filter(|node| node.tag_name().name() == "style")
        .filter_map(|node| node.text())
        .collect();
    let heavy = sheets.iter().map(|sheet| sheet.len()).sum::<usize>() > style::HEAVIEST;
    if heavy
        || sheets
            .iter()
            .any(|sheet| style::copied(sheet) > style::COPIED)
    {
        return no(format!(
            "The <style> is too heavy: keep it under {} KB, with short lists of selectors.",
            style::HEAVIEST / 1024
        ));
    }
    let in_style = sheets.iter().flat_map(|sheet| scale.named_in(sheet));
    if in_style.into_iter().any(|node| is_layer(&node)) {
        return no(
            "A mask, clip path or pattern is named in <style>: name it in an attribute \
                   of the shape, for example mask=\"url(#m)\".",
        );
    }
    scale.sheets = style::Sheets::read(&sheets);
    let deepest = elements().map(|node| node.ancestors().count()).max();
    let deepest = deepest.unwrap_or(1) as u64;
    let heavy = "The <style> asks too much of the renderer for this many shapes: use fewer rules, \
                 and selectors of one part such as .name.";
    if scale.sheets.tried(elements().count() as u64, deepest) > style::TRIED {
        return no(heavy);
    }
    let inherited = elements().any(|node| {
        let is_pointed = POINTED.contains(&node.tag_name().name());
        let mut named = node.attributes().map(|it| (it.name(), it.value()));
        named.any(|(name, value)| match name {
            "style" => value.contains("marker"),
            _ => !is_pointed && MARKS.contains(&name),
        })
    });
    if inherited || sheets.iter().any(|sheet| sheet.contains("marker")) {
        let markers = elements().filter(|node| node.tag_name().name() == "marker");
        for marker in markers {
            let inside = scale.load(marker)?.shapes;
            scale.on_every_line = scale.on_every_line.max(inside);
        }
        scale.known.clear();
        scale.on_every_line = scale.on_every_line.max(1);
    }
    let whole = scale.load(document.root_element())?;
    let tried = scale.sheets.tried(whole.shapes, deepest);
    let tried = tried.saturating_add(whole.styled);
    let dashed = whole.dashes.count();
    let broken = if whole.letters > LETTERS {
        format!("The SVG holds over {LETTERS} letters of text, once every <use> is counted.")
    } else if whole.laid > LAYERS {
        format!("Masks and clip paths are laid over shapes more than {LAYERS} times.")
    } else if whole.shaded > SHADED {
        format!(
            "Gradients and patterns paint more than {SHADED} shapes; one that is the fill of a \
             group counts once for every shape in it."
        )
    } else if whole.tile > scale.sides.0 * scale.sides.1 {
        "The tile of a pattern is larger than the picture, once the transforms around it are \
         counted: give the pattern a small width and height, and use it outside a <symbol>, a \
         <marker> and a nested <svg> with a viewBox."
            .to_owned()
    } else if whole.shapes > MOST {
        format!(
            "The SVG draws over {MOST} shapes, once every <use>, marker, mask and pattern is \
             counted."
        )
    } else if whole.veiled > SEEN_THROUGH {
        format!(
            "Shapes one sees through (opacity, mask, clip-path, filter) are nested more than \
             {SEEN_THROUGH} deep."
        )
    } else if whole.veils > VEILS {
        format!(
            "Over {VEILS} shapes are seen through (opacity, mask, clip-path, filter), once \
             every <use> is counted: use fill-opacity, or fewer of them."
        )
    } else if dashed.is_nan() || dashed > DASHES {
        format!(
            "The dashed lines would be cut into over {DASHES} dashes: use longer dashes, in \
             plain numbers."
        )
    } else if whole.points > POINTS {
        format!("The paths hold over {POINTS} numbers, once every <use> is counted.")
    } else if tried > style::TRIED {
        heavy.to_owned()
    } else {
        return Ok(whole.pixels());
    };
    no(broken)
}

fn sides(root: &Node<'_, '_>) -> (f64, f64) {
    let side = |name: &str| root.attribute(name).and_then(|it| it.parse::<f64>().ok());
    (side("width").unwrap_or(0.0), side("height").unwrap_or(0.0))
}

fn is_layer(node: &Node<'_, '_>) -> bool {
    LAYERED.contains(&node.tag_name().name())
}

fn numbers(text: &str) -> u64 {
    let mut count = 0;
    let mut before = [' ', ' '];
    for sign in text.chars() {
        let goes_on =
            before[1].is_ascii_digit() || (before[1] == '.' && before[0].is_ascii_digit());
        count += u64::from(sign.is_ascii_digit() && !goes_on);
        before = [before[1], sign];
    }
    count
}

fn points(node: &Node<'_, '_>) -> u64 {
    let of = |name: &str| node.attribute(name).unwrap_or_default();
    match node.tag_name().name() {
        "line" => 2,
        "path" => numbers(of("d")) + of("d").matches(['z', 'Z']).count() as u64 + 1,
        "polyline" | "polygon" => numbers(of("points")) / 2 + 1,
        _ => 0,
    }
}

impl<'a, 'input> Scale<'a, 'input> {
    fn named_in(&self, value: &str) -> Vec<Node<'a, 'input>> {
        let low = value.to_ascii_lowercase();
        let links = low.match_indices("url(").filter_map(|(at, _)| {
            let link = value[at + 4..].trim_start_matches(['"', '\'', ' ']);
            let id = link.strip_prefix('#')?;
            let till = id.find([')', '"', '\'', ' ']).unwrap_or(id.len());
            self.named.get(&id[..till]).copied()
        });
        links.collect()
    }

    fn load(&mut self, node: Node<'a, 'input>) -> Result<Load, Unclean> {
        if let Some(known) = self.known.get(&node.id()) {
            return Ok(*known);
        }
        if self.open.contains(&node.id()) {
            return no("A <use>, a marker or a pattern leads back to itself.");
        }
        if self.open.len() >= COPIED_DEEP {
            return no(format!(
                "Shapes are nested and copied through more than {COPIED_DEEP} levels."
            ));
        }
        self.open.push(node.id());
        let weighed = self.weigh(node);
        self.open.pop();
        let load = weighed?;
        self.known.insert(node.id(), load);
        Ok(load)
    }

    fn says(&self, node: Node<'a, 'input>) -> Vec<(&'a str, &'a str)> {
        let mut stated = Vec::new();
        for attribute in node.attributes() {
            match attribute.name() {
                "style" => stated.extend(style::said(attribute.value())),
                name => stated.push((name, attribute.value())),
            }
        }
        stated.extend(self.sheets.say_of(node));
        stated
    }

    fn tile(&self, pattern: Node<'a, 'input>) -> Result<f64, Unclean> {
        let told = |name: &str| {
            let mut at = Some(pattern);
            for _ in 0..TEMPLATES {
                let node = at?;
                if let Some(value) = node.attribute(name) {
                    return Some(value);
                }
                let link = node.attribute("href")?.strip_prefix('#')?;
                at = self.named.get(link).copied();
            }
            None
        };
        if told("patternUnits") != Some("userSpaceOnUse") {
            return no(OWN_UNITS);
        }
        let wide = told("width").map_or(0.0, |it| dashes::length(it, self.sides.0));
        let tall = told("height").map_or(0.0, |it| dashes::length(it, self.sides.1));
        let grown = told("patternTransform").map_or(1.0, dashes::grown);
        Ok(wide * tall * grown * grown)
    }

    fn weigh(&mut self, node: Node<'a, 'input>) -> Result<Load, Unclean> {
        let name = node.tag_name().name();
        let mut load = Load {
            shapes: 1,
            ..Load::default()
        };
        for child in node.children() {
            if child.is_element() {
                let inside = self.load(child)?;
                load.takes(1, inside);
            } else if matches!(name, "text" | "tspan") {
                let letters = child.text().unwrap_or_default().chars().count() as u64;
                load.letters = load.letters.saturating_add(letters);
                load.dashes.lays(dashes::of_text(letters));
            }
        }
        if name == "text" && load.letters > LINE {
            return no(format!("One <text> holds over {LINE} letters."));
        }
        let points = points(&node);
        load.points = load.points.saturating_add(points);
        load.dashes.lays(dashes::reach(&node, self.sides));
        let link = node
            .attribute("href")
            .and_then(|link| link.strip_prefix('#'));
        if let Some(linked) = link.and_then(|id| self.named.get(id).copied()) {
            let mut copied = self.load(linked)?;
            copied.laid += u64::from(name != "use" && is_layer(&linked));
            load.takes(1, copied);
        }
        let stated = self.says(node);
        load.styled = load
            .styled
            .saturating_add(node.attribute("style").map_or(0, style::declared));
        let painted = load.shapes;
        for (at, value) in &stated {
            for named in self.named_in(value) {
                let kind = named.tag_name().name();
                let is_marker = kind == "marker" && MARKS.contains(at);
                let times = match *at {
                    "marker-mid" if is_marker => points,
                    "mask" | "clip-path" => 1,
                    _ if is_marker => 1,
                    _ => painted,
                };
                if SHADES.contains(&kind) {
                    load.shaded = load.shaded.saturating_add(times);
                    continue;
                }
                if !is_marker && !is_layer(&named) {
                    continue;
                }
                let mut inside = self.load(named)?;
                match kind {
                    "pattern" => {
                        (inside.shaded, inside.tiled) = (inside.shaded + 1, inside.tiled + 1);
                        inside.tile = inside.tile.max(self.tile(named)?);
                    }
                    "mask" | "clipPath" => inside.laid = inside.laid.saturating_add(1),
                    _ => {}
                }
                load.takes(times, inside);
            }
        }
        if load.tile > 0.0 {
            let turned = stated.iter().filter(|(at, _)| *at == "transform");
            let grown: f64 = turned.map(|(_, value)| dashes::grown(value)).product();
            load.tile *= grown * grown;
            let is_inner = node.parent_element().is_some();
            let fits = FITTED.contains(&name) && node.has_attribute("viewBox");
            if name == "marker" || (is_inner && fits) {
                load.tile = f64::INFINITY;
            }
        }
        load.dashes.meets(&stated);
        let is_veil = stated.iter().any(|(at, _)| style::is_veil(at));
        load.veiled += u64::from(is_veil);
        load.veils = load.veils.saturating_add(u64::from(is_veil));
        if POINTED.contains(&name) {
            let marks = (points + 2).saturating_mul(self.on_every_line);
            load.shapes = load.shapes.saturating_add(marks);
        }
        if is_layer(&node) && (load.laid > 0 || load.tiled > 0) {
            return no(
                "A mask, clip path or pattern uses another one inside it: Usta draws them one \
                 level deep.",
            );
        }
        Ok(load)
    }
}

#[cfg(test)]
mod tests;
