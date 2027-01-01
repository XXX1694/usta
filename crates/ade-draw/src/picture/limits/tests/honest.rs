use crate::picture::clean;
use crate::picture::limits::kept;

use super::{three_times_the_largest_real_one, words};

fn honest() -> Vec<(&'static str, String)> {
    let framed = |inside: &str| format!("<svg viewBox=\"0 0 600 360\">{inside}</svg>");
    let ticks: String = (0..12)
        .map(|at| {
            let (y, label) = (60 + at * 22, 12 - at);
            format!(
                "<line x1=\"70\" y1=\"{y}\" x2=\"560\" y2=\"{y}\"/><text x=\"20\" y=\"{y}\" \
                 stroke=\"none\">{label},000</text>"
            )
        })
        .collect();
    let wave: Vec<String> = (0..500)
        .map(|at| {
            let across = f64::from(at);
            format!(
                "{:.1},{:.1}",
                60.0 + across,
                170.0 + 90.0 * (across / 9.0).sin()
            )
        })
        .collect();
    let cells: String = (0..300)
        .map(|at| {
            let fill = match at % 7 {
                0 | 3 | 5 => "url(#hatch)",
                _ => "#14524b",
            };
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"20\" height=\"18\" fill=\"{fill}\"/>",
                20 + (at % 25) * 22,
                30 + (at / 25) * 20
            )
        })
        .collect();
    let labels: String = (0..24)
        .map(|at| {
            format!("<text transform=\"rotate(-45 {at} 300)\" x=\"{at}\" y=\"300\">week</text>")
        })
        .collect();
    let hatch = "<defs><pattern id=\"hatch\" width=\"6\" height=\"6\" \
                 patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\"><path \
                 d=\"M0 6L6 0\" stroke=\"#9b9b9b\"/></pattern></defs>";
    vec![
        (
            "a dashed grid with its tick labels in one group",
            framed(&format!(
                "<g stroke=\"#2a2a2a\" stroke-dasharray=\"3 3\">{ticks}</g>"
            )),
        ),
        (
            "a dashed note box with its three lines in one group",
            framed(
                "<g stroke=\"#9b9b9b\" stroke-dasharray=\"4 4\" fill=\"none\"><rect x=\"40\" \
                 y=\"200\" width=\"520\" height=\"110\" rx=\"8\"/><text x=\"60\" y=\"232\" \
                 stroke=\"none\" fill=\"#ededed\">If the limit is reached</text><text x=\"60\" \
                 y=\"256\" stroke=\"none\" fill=\"#9b9b9b\">The night sleeps until the limit \
                 resets,</text><text x=\"60\" y=\"280\" stroke=\"none\" fill=\"#9b9b9b\">then takes \
                 the same task again.</text></g>",
            ),
        ),
        (
            "a dashed group whose words have no outline at all",
            framed(
                "<g stroke-dasharray=\"4 4\"><rect x=\"40\" y=\"40\" width=\"200\" height=\"90\" \
                 stroke=\"#9b9b9b\" fill=\"none\"/><text x=\"60\" y=\"92\">A note of forty \
                 letters, or a few more than that</text></g>",
            ),
        ),
        (
            "one dotted line of 500 points",
            framed(&format!(
                "<polyline points=\"{}\" fill=\"none\" stroke=\"#2ddcc8\" stroke-width=\"2\" \
                 stroke-dasharray=\"1 3\" stroke-linecap=\"round\"/>",
                wave.join(" ")
            )),
        ),
        (
            "a hatch on 130 of 300 cells",
            framed(&format!("{hatch}{cells}")),
        ),
        (
            "a hatch beside slanted labels and an enlarged mark",
            framed(&format!(
                "{hatch}{labels}<g transform=\"translate(40 30) scale(1.5)\"><rect width=\"80\" \
                 height=\"40\" fill=\"url(#hatch)\"/></g>"
            )),
        ),
        (
            "a dimmed card in two fading groups, clipped",
            framed(
                "<g opacity=\"0.9\"><g opacity=\"0.8\"><g clip-path=\"url(#c)\"><rect x=\"40\" \
                 y=\"40\" width=\"300\" height=\"200\" fill=\"#2ddcc8\" opacity=\"0.5\"/></g></g></g>\
                 <defs><clipPath id=\"c\"><rect x=\"60\" y=\"60\" width=\"200\" height=\"120\" \
                 rx=\"10\"/></clipPath></defs>",
            ),
        ),
        (
            "a headline in dashed outline letters",
            framed(
                "<text x=\"40\" y=\"90\" font-size=\"48\" fill=\"none\" stroke=\"#ededed\" \
                 stroke-dasharray=\"3 2\">NIGHT QUEUE</text>",
            ),
        ),
    ]
}

#[test]
fn honest_pictures_the_limits_once_refused_are_drawn() {
    for (name, svg) in honest() {
        let found = clean(&svg);
        assert!(found.is_ok(), "{name}: {:?}", found.err());
    }
}

#[test]
fn a_heavy_picture_is_painted_on_fewer_pixels_not_on_none() {
    let most = |inside: &str| {
        let svg = format!("<svg viewBox=\"0 0 600 360\">{inside}</svg>");
        kept(&clean(&svg).unwrap().picture.svg).unwrap()
    };
    assert_eq!(most("<rect width=\"9\" height=\"9\"/>"), 3_000_000_000);
    let many = "<rect width=\"9\" height=\"9\"/>".repeat(3_999);
    assert_eq!(most(&many), 1_500_000);
    assert_eq!(
        most("<rect width=\"9\" height=\"9\" fill-opacity=\".5\"/>"),
        3_000_000_000
    );
    let veils = |deep: usize| {
        let (open, close) = ("<g opacity=\".9\">".repeat(deep), "</g>".repeat(deep));
        most(&format!("{open}<rect width=\"9\" height=\"9\"/>{close}"))
    };
    assert_eq!(
        [1, 2, 3, 4, 8].map(veils),
        [2_666_666, 2_000_000, 1_600_000, 1_333_333, 800_000]
    );
    let behind_one_veil = "<defs><mask id=\"m\"><rect x=\"-1200\" y=\"-1200\" width=\"3000\" \
                           height=\"3000\" fill=\"#fff\"/></mask><clipPath id=\"c\"><rect \
                           x=\"-1200\" y=\"-1200\" width=\"3000\" height=\"3000\"/></clipPath>\
                           </defs><g opacity=\"0.9\" mask=\"url(#m)\" clip-path=\"url(#c)\"><rect \
                           x=\"60\" y=\"60\" width=\"300\" height=\"200\"/></g>";
    assert_eq!(most(behind_one_veil), 2_666_666);
    let dimmed = "<rect width=\"9\" height=\"9\" opacity=\".5\"/>".repeat(360);
    assert_eq!(most(&dimmed), 520_000_000 / 360);
    let shaded = "<rect width=\"9\" height=\"9\" fill=\"url(#g)\"/>".repeat(130);
    let gradient = "<linearGradient id=\"g\"><stop offset=\"0\" stop-color=\"#2ddcc8\"/>\
                    </linearGradient>";
    assert_eq!(most(&format!("{gradient}{shaded}")), 120_000_000 / 130);
}

#[test]
fn a_picture_kept_before_the_limits_is_weighed_as_it_stands() {
    let cleaned = |svg: &str| kept(&clean(svg).unwrap().picture.svg);
    assert_eq!(cleaned(&three_times_the_largest_real_one()), Ok(1_500_000));
    let heavy = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 9 9\">{}</svg>",
        words(2_500)
    );
    assert!(kept(&heavy).unwrap_err().0.contains("One <text>"));
    assert!(kept("<svg").unwrap_err().0.contains("cannot be read"));
}
