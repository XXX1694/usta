use roxmltree::Node;
use svgtypes::{
    Length, LengthListParser, LengthUnit, PointsParser, SimplePathSegment, SimplifyingPathParser,
    Transform,
};

const NAMED: &str = "stroke-dasharray";
const GLYPH: f64 = 32_000.0;
const UNKNOWN: f64 = 4_000.0;
const ROUND: f64 = 6.3;

type Spot = (f64, f64);

#[derive(Clone, Copy, Default)]
pub(super) struct Dashes {
    bare: f64,
    stroked: f64,
    cut: f64,
    count: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Cut {
    Unsaid,
    Whole,
    Every(f64),
}

impl Dashes {
    pub(super) fn takes(&mut self, times: f64, other: Dashes) {
        self.bare += times * other.bare;
        self.stroked += times * other.stroked;
        self.cut += times * other.cut;
        self.count += times * other.count;
    }

    pub(super) fn lays(&mut self, reach: f64) {
        self.bare += reach;
    }

    pub(super) fn count(self) -> f64 {
        self.count
    }

    pub(super) fn meets(&mut self, stated: &[(&str, &str)]) {
        match cut(stated) {
            Cut::Every(dash) => {
                self.count += self.stroked / dash;
                self.cut += self.bare / dash;
                (self.stroked, self.bare) = (0.0, 0.0);
            }
            Cut::Whole => (self.stroked, self.bare) = (0.0, 0.0),
            Cut::Unsaid => {}
        }
        match is_stroked(stated) {
            Some(true) => {
                self.count += self.cut;
                self.stroked += self.bare;
                (self.cut, self.bare) = (0.0, 0.0);
            }
            Some(false) => (self.cut, self.bare) = (0.0, 0.0),
            None => {}
        }
    }
}

fn said<'a>(stated: &'a [(&str, &str)], name: &'a str) -> impl Iterator<Item = &'a str> {
    let named = stated.iter().filter(move |(at, _)| *at == name);
    let values = named.map(|(_, value)| value.trim());
    values.filter(|value| !value.eq_ignore_ascii_case("inherit"))
}

fn is_stroked(stated: &[(&str, &str)]) -> Option<bool> {
    let mut strokes = said(stated, "stroke").map(|value| !value.eq_ignore_ascii_case("none"));
    let first = strokes.next()?;
    Some(first || strokes.any(|is_stroked| is_stroked))
}

fn cut(stated: &[(&str, &str)]) -> Cut {
    let finer = |one: Cut, other: Cut| match (one, other) {
        (Cut::Every(one), Cut::Every(other)) => Cut::Every(one.min(other)),
        (Cut::Every(dash), _) | (_, Cut::Every(dash)) => Cut::Every(dash),
        _ => Cut::Whole,
    };
    let cuts = said(stated, NAMED).map(dash);
    cuts.reduce(finer).unwrap_or(Cut::Unsaid)
}

fn dash(value: &str) -> Cut {
    let lengths: Vec<Length> = LengthListParser::from(value).flatten().collect();
    if lengths.iter().any(|length| length.number < 0.0) {
        return Cut::Whole;
    }
    let known = |length: &Length| match length.unit {
        LengthUnit::Em | LengthUnit::Ex | LengthUnit::Percent => 0.0,
        _ => length.number,
    };
    let is_sound = lengths.iter().all(|length| known(length) == length.number);
    let sum: f64 = lengths.iter().map(known).sum();
    match (lengths.iter().any(|length| length.number > 0.0), is_sound) {
        (false, _) => Cut::Whole,
        (true, false) => Cut::Every(f64::MIN_POSITIVE),
        (true, true) => Cut::Every(2.0 * sum / lengths.len() as f64),
    }
}

pub(super) fn length(value: &str, whole: f64) -> f64 {
    let Ok(length) = value.trim().parse::<Length>() else {
        return 0.0;
    };
    let long = length.number.abs();
    match length.unit {
        LengthUnit::None | LengthUnit::Px => long,
        LengthUnit::Percent => long * whole / 100.0,
        LengthUnit::Em | LengthUnit::Ex => long * UNKNOWN,
        _ => long * 96.0,
    }
}

pub(super) fn grown(value: &str) -> f64 {
    let Ok(turned) = value.parse::<Transform>() else {
        return 1.0;
    };
    let (a, b, c, d) = (turned.a, turned.b, turned.c, turned.d);
    let (sum, twice) = (a * a + b * b + c * c + d * d, 2.0 * (a * d - b * c));
    let widest = ((sum + (sum * sum - twice * twice).max(0.0).sqrt()) / 2.0).sqrt();
    match widest.is_finite() {
        true => widest.max(1.0),
        false => f64::INFINITY,
    }
}

fn apart(from: Spot, to: Spot) -> f64 {
    (to.0 - from.0).hypot(to.1 - from.1)
}

fn along(path: &str) -> f64 {
    let (mut at, mut begun, mut long) = ((0.0, 0.0), (0.0, 0.0), 0.0);
    for segment in SimplifyingPathParser::from(path).map_while(Result::ok) {
        let stops: [Option<Spot>; 3] = match segment {
            SimplePathSegment::MoveTo { x, y } => {
                (at, begun) = ((x, y), (x, y));
                continue;
            }
            SimplePathSegment::LineTo { x, y } => [Some((x, y)), None, None],
            SimplePathSegment::Quadratic { x1, y1, x, y } => [Some((x1, y1)), Some((x, y)), None],
            SimplePathSegment::CurveTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => [Some((x1, y1)), Some((x2, y2)), Some((x, y))],
            SimplePathSegment::ClosePath => [Some(begun), None, None],
        };
        for stop in stops.into_iter().flatten() {
            long += apart(at, stop);
            at = stop;
        }
    }
    long
}

fn between(points: &str, closes: bool) -> f64 {
    let spots: Vec<Spot> = PointsParser::from(points).collect();
    let long: f64 = spots.windows(2).map(|pair| apart(pair[0], pair[1])).sum();
    match (closes, spots.first(), spots.last()) {
        (true, Some(first), Some(last)) => long + apart(*last, *first),
        _ => long,
    }
}

pub(super) fn reach(node: &Node<'_, '_>, (wide, tall): (f64, f64)) -> f64 {
    let told = |name: &str| node.attribute(name).unwrap_or_default();
    let across = |name: &str| length(told(name), wide);
    let down = |name: &str| length(told(name), tall);
    let long = match node.tag_name().name() {
        "path" => along(told("d")),
        "polyline" => between(told("points"), false),
        "polygon" => between(told("points"), true),
        "line" => across("x1") + across("x2") + down("y1") + down("y2"),
        "rect" => 2.0 * (across("width") + down("height")),
        "circle" => ROUND * across("r").max(down("r")),
        "ellipse" => ROUND * across("rx").max(down("ry")),
        _ => 0.0,
    };
    match long.is_nan() {
        true => f64::INFINITY,
        false => long,
    }
}

pub(super) fn of_text(letters: u64) -> f64 {
    letters as f64 * GLYPH
}
