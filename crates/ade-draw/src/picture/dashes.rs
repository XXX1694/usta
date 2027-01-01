use roxmltree::Node;

const NAMED: &str = "stroke-dasharray";
const GLYPH: f64 = 32_000.0;

fn read(text: &str) -> Vec<f64> {
    let mut found = Vec::new();
    let mut word = String::new();
    for sign in text.chars().chain([' ']) {
        let fits = match sign {
            '0'..='9' => true,
            '.' => !word.contains(['.', 'e', 'E']),
            'e' | 'E' => {
                word.contains(|it: char| it.is_ascii_digit()) && !word.contains(['e', 'E'])
            }
            '-' | '+' => word.is_empty() || word.ends_with(['e', 'E']),
            _ => false,
        };
        if !fits {
            found.extend(word.parse::<f64>().ok().map(f64::abs));
            word.clear();
        }
        if fits || matches!(sign, '-' | '+' | '.') {
            word.push(sign);
        }
    }
    found
}

pub(super) fn reach(node: &Node<'_, '_>) -> f64 {
    let sum = |names: &[&str]| {
        let named = names.iter().filter_map(|name| node.attribute(*name));
        named.flat_map(read).sum::<f64>()
    };
    match node.tag_name().name() {
        "path" => 4.0 * sum(&["d"]),
        "polyline" | "polygon" => 4.0 * sum(&["points"]),
        "line" => 2.0 * sum(&["x1", "y1", "x2", "y2"]),
        "rect" => 2.0 * sum(&["width", "height"]),
        "circle" | "ellipse" => 7.0 * sum(&["r", "rx", "ry"]),
        _ => 0.0,
    }
}

pub(super) fn of_text(letters: u64) -> f64 {
    letters as f64 * GLYPH
}

fn period(value: &str) -> Option<f64> {
    let dashes = read(value);
    let turns = if dashes.len() % 2 == 1 { 2.0 } else { 1.0 };
    let period = dashes.iter().sum::<f64>() * turns;
    (period > 0.0).then_some(period)
}

pub(super) fn finest(node: &Node<'_, '_>) -> Option<f64> {
    let own = node.attribute(NAMED).and_then(period);
    let styled = node.attribute("style").and_then(finest_in);
    [own, styled].into_iter().flatten().reduce(f64::min)
}

pub(super) fn finest_in(style: &str) -> Option<f64> {
    let named = style.match_indices(NAMED).filter_map(|(at, _)| {
        let value = &style[at + NAMED.len()..];
        let till = value.find([';', '}']).unwrap_or(value.len());
        period(&value[..till])
    });
    named.reduce(f64::min)
}
