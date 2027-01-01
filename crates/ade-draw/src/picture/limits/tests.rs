use std::time::{Duration, Instant};

use super::super::clean;

mod honest;

const SHAPE: &str = "<path d=\"M0 0h9\"/>";

fn multiplied(levels: usize, each: usize, last: usize, base: &str, head: &str) -> String {
    let mut svg = format!("<svg viewBox=\"0 0 600 360\">{head}<g id=\"a0\">{base}</g>");
    for level in 1..=levels {
        let copies = if level == levels { last } else { each };
        let below = format!("<use href=\"#a{}\"/>", level - 1);
        svg.push_str(&format!("<g id=\"a{level}\">{}</g>", below.repeat(copies)));
    }
    svg + "</svg>"
}

fn nested(depth: usize, inside: &str, head: &str) -> String {
    let (open, close) = ("<g>".repeat(depth), "</g>".repeat(depth));
    format!("<svg viewBox=\"0 0 90 40\">{head}{open}{inside}{close}</svg>")
}

fn marked(vertices: usize, shapes: usize, by: &str) -> String {
    format!(
        "<svg viewBox=\"0 0 600 360\"><defs><marker id=\"m\" markerWidth=\"4\" \
         markerHeight=\"4\">{}</marker></defs><path d=\"M0 0{}\" stroke=\"#eee\" fill=\"none\" \
         {by}/></svg>",
        "<path d=\"M0 0h1\"/>".repeat(shapes),
        "l1 0".repeat(vertices)
    )
}

fn layered(kind: &str, named: &str, depth: usize, fan: usize) -> String {
    let rect = |x: usize, paint: String| {
        format!("<rect x=\"{x}\" width=\"600\" height=\"360\" stroke=\"#fff\" {paint}/>")
    };
    let sized = match kind {
        "pattern" => " patternUnits=\"userSpaceOnUse\" width=\"9\" height=\"9\"",
        _ => "",
    };
    let mut body = format!(
        "<defs><{kind} id=\"m0\"{sized}>{}</{kind}>",
        rect(0, String::new())
    );
    for level in 1..=depth {
        let below = format!("{named}=\"url(#m{})\"", level - 1);
        let rects: String = (0..fan).map(|x| rect(x, below.clone())).collect();
        body.push_str(&format!("<{kind} id=\"m{level}\"{sized}>{rects}</{kind}>"));
    }
    let top = rect(0, format!("{named}=\"url(#m{depth})\""));
    format!("<svg viewBox=\"0 0 600 360\">{body}</defs>{top}</svg>")
}

fn words(letters: usize) -> String {
    let text: String = "lantern queue night worker report ".repeat(letters / 34 + 1);
    format!(
        "<text x=\"0\" y=\"20\" font-size=\"3\">{}</text>",
        &text[..letters]
    )
}

fn heavy() -> Vec<(&'static str, String, &'static str)> {
    let wordy = format!("<path d=\"M0 0h9\" {}/>", attributes(112));
    let crawl = format!("<style>x {}path{{a:b}}</style>", "g ".repeat(14));
    let many: String = (0..22_000).map(|n| format!("c{n}{{a:b}}")).collect();
    let lists = format!("{}a{{{}}}", "a,".repeat(3_000), "a:b;".repeat(2_000));
    let long = format!("<path d=\"M0 0{}\"/>", " 1".repeat(3_000));
    let clipped = "<rect width=\"9\" height=\"9\" clip-path=\"url(#c)\"/>".repeat(130);
    let hatched = "<rect width=\"9\" height=\"9\"/>".repeat(250);
    let shaded = "<rect width=\"9\" height=\"9\" fill=\"url(#g)\"/>".repeat(250);
    let veiled = "<rect width=\"9\" height=\"9\" opacity=\".5\"/>".repeat(1_001);
    let tile = |sized: &str, around: &str| {
        format!(
            "<svg viewBox=\"0 0 600 360\"><pattern id=\"p\" {sized}><rect width=\"9\" \
             height=\"9\"/></pattern><g {around}><rect width=\"60\" height=\"36\" \
             fill=\"url(#p)\"/></g></svg>"
        )
    };
    let own = "patternUnits=\"userSpaceOnUse\"";
    let outlined = format!(
        "<svg viewBox=\"0 0 600 360\"><g stroke=\"#eee\" stroke-dasharray=\"1\">{}</g></svg>",
        words(40)
    );
    let inherited = "<defs><marker id=\"m\"><path d=\"M0 0h1\"/></marker></defs>";
    vec![
        ("one rule over thirty groups", nested(30, SHAPE, &crawl), "deeper than 16"),
        (
            "rules that crawl over many shapes",
            nested(12, &SHAPE.repeat(900), "<style>g g g g g g path{fill:red}</style>"),
            "asks too much",
        ),
        (
            "a text in two thousand copies",
            multiplied(3, 10, 20, &words(1_500), ""),
            "letters of text",
        ),
        ("a long text", format!("<svg viewBox=\"0 0 600 360\">{}</svg>", words(250_000)), "One <text>"),
        ("markers at every point", marked(10_000, 300, "marker-mid=\"url(#m)\""), "shapes"),
        (
            "markers passed on",
            format!(
                "<svg viewBox=\"0 0 9 9\">{inherited}<g marker-mid=\"url(#m)\">{long}</g></svg>"
            ),
            "shapes",
        ),
        ("masks six deep", layered("mask", "mask", 6, 4), "one level deep"),
        ("masks eight deep", layered("mask", "mask", 8, 4), "one level deep"),
        ("patterns sixty deep", layered("pattern", "fill", 60, 10), "one level deep"),
        ("clip paths in clip paths", layered("clipPath", "clip-path", 2, 2), "one level deep"),
        ("many attributes in a million copies", multiplied(6, 10, 10, &wordy, ""), "shapes"),
        ("six levels of ten", multiplied(6, 10, 10, SHAPE, ""), "shapes"),
        ("two levels of 55 over 700", multiplied(2, 55, 55, &SHAPE.repeat(700), ""), "shapes"),
        (
            "a sheet of 22,000 rules",
            multiplied(3, 10, 10, SHAPE, &format!("<style>{many}</style>")),
            "<style> is too heavy",
        ),
        (
            "lists the reader copies",
            nested(1, SHAPE, &format!("<style>{lists}</style>")),
            "<style> is too heavy",
        ),
        (
            "a shape that leads back to itself",
            "<svg viewBox=\"0 0 9 9\"><g id=\"a\"><use href=\"#b\"/></g><g id=\"b\">\
             <use href=\"#a\"/></g></svg>"
                .to_owned(),
            "leads back",
        ),
        ("a long path in a hundred copies", multiplied(1, 100, 100, &long, ""), "numbers"),
        (
            "a clip path on 130 shapes",
            format!(
                "<svg viewBox=\"0 0 9 9\"><clipPath id=\"c\"><rect width=\"9\" height=\"9\"/>\
                 </clipPath>{clipped}</svg>"
            ),
            "more than 120 times",
        ),
        (
            "a pattern as the ink of a group",
            format!(
                "<svg viewBox=\"0 0 9 9\"><pattern id=\"p\" width=\"3\" height=\"3\" {own}>\
                 <rect width=\"1\" height=\"1\"/></pattern><g fill=\"url(#p)\">{hatched}</g></svg>"
            ),
            "paint more than 240 shapes",
        ),
        (
            "a gradient on 250 shapes",
            format!(
                "<svg viewBox=\"0 0 9 9\"><linearGradient id=\"g\"><stop offset=\"0\" \
                 stop-color=\"#2ddcc8\"/></linearGradient>{shaded}</svg>"
            ),
            "paint more than 240 shapes",
        ),
        (
            "a gradient from a sheet on 250 shapes",
            format!(
                "<svg viewBox=\"0 0 9 9\"><style>rect{{fill:url(#g)}}</style><linearGradient \
                 id=\"g\"><stop offset=\"0\" stop-color=\"#2ddcc8\"/></linearGradient>{}</svg>",
                "<rect width=\"9\" height=\"9\"/>".repeat(250)
            ),
            "paint more than 240 shapes",
        ),
        (
            "a tile ten times the picture",
            tile(&format!("{own} width=\"6000\" height=\"6000\""), ""),
            "larger than the picture",
        ),
        (
            "a tile as large as the picture, enlarged by a group",
            tile(
                &format!("{own} width=\"600\" height=\"360\""),
                "transform=\"translate(4 4) scale(10)\"",
            ),
            "larger than the picture",
        ),
        (
            "a tile enlarged by a style",
            tile(
                &format!("{own} width=\"600\" height=\"360\""),
                "style=\"transform:scale(3)\"",
            ),
            "larger than the picture",
        ),
        (
            "a tile enlarged by its own transform",
            tile(
                &format!("{own} width=\"60\" height=\"36\" patternTransform=\"scale(40)\""),
                "",
            ),
            "larger than the picture",
        ),
        (
            "a tile in percent of the picture, enlarged",
            tile(
                &format!("{own} width=\"100%\" height=\"100%\""),
                "transform=\"matrix(3 0 0 3 0 0)\"",
            ),
            "larger than the picture",
        ),
        (
            "a tile enlarged by the viewBox of a symbol",
            format!(
                "<svg viewBox=\"0 0 600 360\"><pattern id=\"p\" {own} width=\"6\" height=\"6\">\
                 <rect width=\"3\" height=\"3\"/></pattern><symbol id=\"s\" viewBox=\"0 0 1 \
                 1\"><rect width=\"1\" height=\"1\" fill=\"url(#p)\"/></symbol><use href=\"#s\" \
                 width=\"600\" height=\"360\"/></svg>"
            ),
            "larger than the picture",
        ),
        (
            "a tile enlarged by the viewBox of an inner svg",
            format!(
                "<svg viewBox=\"0 0 600 360\"><pattern id=\"p\" {own} width=\"6\" height=\"6\">\
                 <rect width=\"3\" height=\"3\"/></pattern><svg viewBox=\"0 0 1 1\" \
                 width=\"600\" height=\"360\"><rect width=\"1\" height=\"1\" \
                 fill=\"url(#p)\"/></svg></svg>"
            ),
            "larger than the picture",
        ),
        (
            "a tile in a marker, enlarged by the width of the line",
            format!(
                "<svg viewBox=\"0 0 600 360\"><pattern id=\"p\" {own} width=\"6\" height=\"6\">\
                 <rect width=\"3\" height=\"3\"/></pattern><marker id=\"m\" markerWidth=\"4\" \
                 markerHeight=\"4\"><rect width=\"4\" height=\"4\" fill=\"url(#p)\"/></marker>\
                 <path d=\"M0 0H9\" stroke=\"#eee\" stroke-width=\"900\" \
                 marker-end=\"url(#m)\"/></svg>"
            ),
            "larger than the picture",
        ),
        (
            "a tile as large as the shape it fills",
            tile("width=\"1\" height=\"1\"", ""),
            "patternUnits",
        ),
        (
            "nine veils over one another",
            format!(
                "<svg viewBox=\"0 0 9 9\">{}{SHAPE}{}</svg>",
                "<g opacity=\".9\">".repeat(9),
                "</g>".repeat(9)
            ),
            "nested more than 8 deep",
        ),
        (
            "veils from a sheet over every group",
            nested(9, SHAPE, "<style>g{opacity:.9}</style>"),
            "nested more than 8 deep",
        ),
        (
            "a thousand veils",
            format!("<svg viewBox=\"0 0 9 9\">{veiled}</svg>"),
            "shapes are seen through",
        ),
        ("letters with a dashed outline", outlined, "dashes"),
        (
            "a list of a thousand fine dashes",
            format!(
                "<svg viewBox=\"0 0 4000 4000\"><path d=\"M0 0H4000V4000H0z\" stroke=\"#eee\" \
                 stroke-dasharray=\"{}\"/></svg>",
                "0.01 ".repeat(1_000)
            ),
            "dashes",
        ),
        (
            "dashes in a unit only the renderer knows",
            "<svg viewBox=\"0 0 4000 4000\" font-size=\"0.001\"><path d=\"M0 0H4000\" \
             stroke=\"#eee\" stroke-dasharray=\"1em\"/></svg>"
                .to_owned(),
            "dashes",
        ),
        (
            "fine dashes on long lines",
            format!(
                "<svg viewBox=\"0 0 4000 4000\">{}</svg>",
                "<path d=\"M0 0L4000 4000L0 1L4000 4000\" stroke=\"#eee\" \
                 stroke-dasharray=\"0.09\"/>"
                    .repeat(10)
            ),
            "dashes",
        ),
        (
            "fine dashes from a sheet",
            format!(
                "<svg viewBox=\"0 0 4000 4000\"><style>path{{stroke-dasharray:.2 .2}}</style>{}</svg>",
                "<path d=\"M0 0L4000 4000L0 1L4000 4000\" stroke=\"#eee\"/>".repeat(10)
            ),
            "dashes",
        ),
        (
            "a mask named in a sheet",
            "<svg viewBox=\"0 0 9 9\"><style>.a{mask:url(#m)}</style><mask id=\"m\">\
             <rect width=\"9\" height=\"9\"/></mask><rect class=\"a\" width=\"9\" height=\"9\"/></svg>"
                .to_owned(),
            "named in <style>",
        ),
    ]
}

fn attributes(count: usize) -> String {
    let names: Vec<String> = (0..count).map(|n| format!("data-a{n}=\"1\"")).collect();
    names.join(" ")
}

#[test]
fn every_heavy_picture_is_refused_and_told_which_limit_it_broke() {
    for (name, svg, limit) in heavy() {
        let why = clean(&svg).unwrap_err().0;
        assert!(why.contains(limit), "{name}: {why}");
    }
}

#[test]
#[ignore = "a speed: run alone"]
fn sharp_every_heavy_picture_is_refused_within_a_fifth_of_a_second() {
    for (name, svg, _) in heavy() {
        let begun = Instant::now();
        let refused = clean(&svg).is_err();
        let took = begun.elapsed();
        println!("{name}: {} KB, refused in {took:?}", svg.len() / 1024);
        assert!(
            refused && took < Duration::from_millis(200),
            "{name}: {took:?}"
        );
    }
}

fn three_times_the_largest_real_one() -> String {
    let arrow = "<marker id=\"arrow\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\">\
                 <path d=\"M0 0L6 3L0 6z\"/></marker>";
    let head = format!(
        "<defs>{arrow}<linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#2ddcc8\"/>\
         <stop offset=\"1\" stop-color=\"#9b9b9b\"/></linearGradient><clipPath id=\"round\">\
         <rect width=\"580\" height=\"340\" rx=\"8\"/></clipPath></defs><style>.t{{font-size:12px}}\
         .n{{fill:#9b9b9b}} g.card text{{font-weight:600}} .bar{{fill:url(#g)}}</style>"
    );
    let card = |at: usize| {
        format!(
            "<g class=\"card\" transform=\"translate({at} 0)\"><rect class=\"bar\" width=\"40\" \
             height=\"20\" clip-path=\"url(#round)\"/><text class=\"t\" y=\"14\">Queue of the \
             night {at}</text><line x1=\"0\" y1=\"0\" x2=\"9\" y2=\"9\" stroke=\"#9b9b9b\" \
             marker-end=\"url(#arrow)\"/><path d=\"M0 0C10 10 20 10 30 0L40 5.5 50 6.25z\"/></g>"
        )
    };
    let cards: String = (0..80).map(card).collect();
    nested(11, &cards, &head)
}

#[test]
fn an_infographic_three_times_the_largest_real_one_is_drawn() {
    let asked = three_times_the_largest_real_one();
    let elements = asked.matches('<').count() - asked.matches("</").count();
    assert!(
        asked.len() > 20_000 && elements > 330,
        "{} {elements}",
        asked.len()
    );
    let found = clean(&asked).unwrap();
    assert!(found.left_out.is_empty(), "{:?}", found.left_out);
    let text = format!(
        "<svg viewBox=\"0 0 600 360\">{}</svg>",
        words(2_000).repeat(10)
    );
    assert!(clean(&text).is_ok());
    let copied = multiplied(2, 10, 30, &SHAPE.repeat(10), "");
    assert!(clean(&copied).is_ok());
    let dashed = format!(
        "<svg viewBox=\"0 0 600 360\"><style>.d{{stroke-dasharray:4 4}}</style><g \
         stroke-dasharray=\"2 3\">{}</g>{}{}</svg>",
        "<line x1=\"500\" y1=\"300\" x2=\"560\" y2=\"300\"/>".repeat(40),
        "<path class=\"d\" d=\"M20 40C60 40 80 90 120 90L300 200\"/>".repeat(20),
        words(600)
    );
    assert!(clean(&dashed).is_ok(), "{:?}", clean(&dashed).err());
    let veiled = format!(
        "<svg viewBox=\"0 0 9 9\"><style>.dim{{opacity:.6}} text{{fill-opacity:.8}}</style><g \
         opacity=\".9\"><g><g clip-path=\"url(#c)\"><g><g><rect class=\"dim\" width=\"9\" \
         height=\"9\" style=\"stroke-opacity:.5\"/><text>a</text></g></g></g></g></g>{}</svg>",
        "<g opacity=\".9\"><rect width=\"9\" height=\"9\"/></g>".repeat(40)
    );
    assert!(clean(&veiled).is_ok());
}
