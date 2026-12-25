use std::fmt::Write as _;

use crate::model::Picture;

pub type Shade = [u8; 4];

const PAINTS: [&str; 6] = [
    "fill",
    "stroke",
    "stop-color",
    "color",
    "flood-color",
    "lighting-color",
];
const NO_COLOUR: [&str; 7] = [
    "none",
    "currentcolor",
    "inherit",
    "initial",
    "transparent",
    "context-fill",
    "context-stroke",
];
const STYLE: &str = "<style>";
const STYLE_ENDS: &str = "</style>";
const MASK: &str = "<mask";

fn shade(word: &str) -> Option<Shade> {
    let word = word.to_ascii_lowercase();
    match word.as_str() {
        "black" => return Some([0, 0, 0, u8::MAX]),
        "white" => return Some([u8::MAX; 4]),
        _ => {}
    }
    let hex = word.strip_prefix('#')?;
    let digits: Vec<u8> = hex
        .chars()
        .map(|digit| digit.to_digit(16).and_then(|it| u8::try_from(it).ok()))
        .collect::<Option<_>>()?;
    let part = |ix: usize| match digits.len() {
        3 | 4 => digits.get(ix).map(|digit| digit * 17),
        6 | 8 => Some(digits.get(ix * 2)? * 16 + digits.get(ix * 2 + 1)?),
        _ => None,
    };
    let [red, green, blue] = [part(0)?, part(1)?, part(2)?];
    Some([red, green, blue, part(3).unwrap_or(u8::MAX)])
}

fn written([red, green, blue, seen]: Shade) -> String {
    let mut hex = format!("#{red:02x}{green:02x}{blue:02x}");
    if seen != u8::MAX {
        let _ = write!(hex, "{seen:02x}");
    }
    hex
}

fn paint(value: &str, to: &dyn Fn(Shade) -> Option<Shade>) -> Option<String> {
    let lead = value.len() - value.trim_start().len();
    let (before, rest) = value.split_at(lead);
    let end = rest.find([' ', '!']).unwrap_or(rest.len());
    let (word, after) = rest.split_at(end);
    let is_plain = word.is_empty() || NO_COLOUR.contains(&word.to_ascii_lowercase().as_str());
    if is_plain || word.starts_with("url(") {
        return Some(value.to_owned());
    }
    let colour = written(to(shade(word)?)?);
    Some(format!("{before}{colour}{after}"))
}

fn styled(text: &str, to: &dyn Fn(Shade) -> Option<Shade>) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    for piece in text.split_inclusive([';', '{', '}']) {
        let ends = piece.len() - usize::from(piece.ends_with([';', '{', '}']));
        let (told, mark) = piece.split_at(ends);
        let painted = told.split_once(':').filter(|(name, _)| {
            let name = name.trim().to_ascii_lowercase();
            mark != "{" && PAINTS.contains(&name.as_str())
        });
        match painted {
            Some((name, value)) => {
                let _ = write!(out, "{name}:{}", paint(value, to)?);
            }
            None => out.push_str(told),
        }
        out.push_str(mark);
    }
    Some(out)
}

fn tag(text: &str, to: &dyn Fn(Shade) -> Option<Shade>) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("=\"") {
        let name = rest[..at].rsplit([' ', '\n', '\t']).next()?.to_owned();
        let begins = at + 2;
        let ends = begins + rest[begins..].find('"')?;
        out.push_str(&rest[..begins]);
        let value = &rest[begins..ends];
        match name.as_str() {
            "style" => out.push_str(&styled(value, to)?),
            name if PAINTS.contains(&name) => out.push_str(&paint(value, to)?),
            _ => out.push_str(value),
        }
        rest = &rest[ends..];
    }
    out.push_str(rest);
    Some(out)
}

fn whole(svg: &str, to: &dyn Fn(Shade) -> Option<Shade>) -> Option<String> {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let ends = rest.find('>')? + 1;
        out.push_str(&tag(&rest[..ends], to)?);
        let is_style = &rest[..ends] == STYLE;
        rest = &rest[ends..];
        if is_style {
            let ends = rest.find(STYLE_ENDS)?;
            out.push_str(&styled(&rest[..ends], to)?);
            rest = &rest[ends..];
        }
    }
    out.push_str(rest);
    Some(out)
}

impl Picture {
    pub fn tinted(&self, to: &dyn Fn(Shade) -> Option<Shade>) -> Option<Self> {
        if self.svg.contains(MASK) {
            return None;
        }
        Some(Self {
            svg: whole(&self.svg, to)?,
            ..self.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::clean;

    fn turned(body: &str) -> Option<String> {
        let source = format!("<svg viewBox=\"0 0 9 9\">{body}</svg>");
        let picture = clean(&source).unwrap().picture;
        let flips = |[red, green, blue, seen]: Shade| {
            (red == green && green == blue).then(|| [255 - red, 255 - green, 255 - blue, seen])
        };
        picture.tinted(&flips).map(|picture| picture.svg)
    }

    #[test]
    fn every_way_to_name_a_colour_is_turned() {
        let svg = turned(
            "<style>.a{fill:#111;stroke : white}</style><path d=\"M0 0\" stroke=\"#ededed\" \
             style=\"fill:#00000080;opacity:.5\"/><rect class=\"a\" fill=\"none\"/>",
        )
        .unwrap();
        for part in [
            "fill=\"#121212\"",
            ".a{fill:#eeeeee;stroke : #000000}",
            "stroke=\"#121212\"",
            "style=\"fill:#ffffff80;opacity:.5\"",
            "fill=\"none\"",
        ] {
            assert!(svg.contains(part), "{part} in {svg}");
        }
    }

    #[test]
    fn a_word_an_id_and_a_link_that_look_like_a_colour_stay() {
        let svg = turned(
            "<defs><linearGradient id=\"fade\"><stop stop-color=\"#000\"/></linearGradient></defs>\
             <rect fill=\"url(#fade)\"/><text>issue #111, fill:#222</text>",
        )
        .unwrap();
        for part in [
            "id=\"fade\"",
            "url(#fade)",
            "issue #111, fill:#222",
            "stop-color=\"#ffffff\"",
        ] {
            assert!(svg.contains(part), "{part} in {svg}");
        }
    }

    #[test]
    fn white_in_a_mask_means_seen_so_a_picture_with_one_is_left_alone() {
        let masked = "<defs><mask id=\"m\"><rect fill=\"#fff\"/></mask></defs><rect \
                      mask=\"url(#m)\" fill=\"#111\"/>";
        assert_eq!(turned(masked), None);
        assert!(turned("<rect fill=\"#111\"/><text>a &lt;mask&gt; here</text>").is_some());
    }

    #[test]
    fn a_picture_with_a_colour_nobody_knows_is_left_alone() {
        assert_eq!(turned("<path fill=\"#ff8800\"/>"), None);
        assert_eq!(turned("<path fill=\"rebeccapurple\"/>"), None);
        assert_eq!(turned("<path style=\"stroke:rgb(1,2,3)\"/>"), None);
    }
}
