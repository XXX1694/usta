use ade_draw::picture::Seen;
use gpui_kit::TestAppContext;

use super::{Darkroom, SHAPES, inked, kept};

const BOXES: &str = "<rect x=\"40\" y=\"60\" width=\"200\" height=\"90\" rx=\"8\"/><rect x=\"360\" \
    y=\"60\" width=\"200\" height=\"90\" rx=\"8\"/><path d=\"M240 105H360\"/><circle cx=\"300\" \
    cy=\"250\" r=\"60\"/>";
const WORDS: &str = "<text x=\"100\" y=\"112\" fill=\"#ededed\" stroke=\"none\">Queue</text><text \
    x=\"415\" y=\"112\" fill=\"#ededed\" stroke=\"none\">Worker</text><text x=\"278\" y=\"256\" \
    fill=\"#9b9b9b\" stroke=\"none\">night</text>";
const LOGO: &str = "<svg viewBox=\"0 0 600 360\" fill=\"#000\"><path d=\"M120 300 L300 40 L480 \
    300 Z\"/><circle cx=\"300\" cy=\"230\" r=\"46\" fill=\"#ff8800\"/></svg>";

const BEHIND_A_FRAME: &str = "<rect x=\"20\" y=\"20\" width=\"560\" height=\"320\" rx=\"12\"/>\
    <circle cx=\"200\" cy=\"180\" r=\"70\" fill=\"#2ddcc8\"/><rect x=\"340\" y=\"120\" width=\"160\" \
    height=\"120\" rx=\"10\" fill=\"#ff8800\"/>";

fn framed(root: &str, inside: &str) -> String {
    format!("<svg viewBox=\"0 0 600 360\" {root}>{inside}</svg>")
}

fn outlined(root: &str) -> String {
    framed(
        &format!("{root} font-size=\"18\""),
        &format!("{BOXES}{WORDS}"),
    )
}

fn fine_as_written() -> Vec<(&'static str, String)> {
    let bars: String = (0..8)
        .map(|at| {
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"36\" height=\"{}\" fill=\"#2a7fff\" \
                 stroke=\"none\"/><text x=\"{}\" y=\"320\" fill=\"#000\" stroke=\"none\">Q{}</text>",
                90 + at * 60,
                280 - at * 28,
                20 + at * 28,
                96 + at * 60,
                at + 1
            )
        })
        .collect();
    let tracks: String = (0..6)
        .map(|at| {
            let y = 40 + at * 50;
            format!(
                "<rect x=\"120\" y=\"{y}\" width=\"440\" height=\"24\" rx=\"4\"/><rect x=\"120\" \
                 y=\"{y}\" width=\"{}\" height=\"24\" rx=\"4\" fill=\"#2ddcc8\"/><text x=\"20\" \
                 y=\"{}\" fill=\"#9b9b9b\">night {at}</text>",
                60 + at * 70,
                y + 17
            )
        })
        .collect();
    vec![
        (
            "an outline, fill none on the root",
            outlined("fill=\"none\" stroke=\"#ededed\" stroke-width=\"2\""),
        ),
        (
            "an outline in the current colour",
            outlined("fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\""),
        ),
        (
            "boxes of the colour of the page with light borders",
            outlined("fill=\"#050505\" stroke=\"#ededed\" stroke-width=\"2\""),
        ),
        (
            "black boxes with light borders and words in them",
            outlined("fill=\"#000\" stroke=\"#ededed\" stroke-width=\"2\""),
        ),
        (
            "cards of the palette",
            outlined("fill=\"#141414\" stroke=\"#4a4a4a\""),
        ),
        (
            "tracks of the palette behind bars",
            framed("fill=\"#141414\" font-size=\"14\"", &tracks),
        ),
        (
            "dark shapes on a white ground of their own",
            framed(
                "fill=\"#111\" font-size=\"18\"",
                "<rect width=\"600\" height=\"360\" fill=\"#ffffff\"/><rect x=\"40\" y=\"60\" \
                 width=\"200\" height=\"90\" rx=\"8\"/><circle cx=\"430\" cy=\"110\" r=\"60\"/><text \
                 x=\"40\" y=\"250\">Dark words on a light sheet</text><text x=\"60\" y=\"112\" \
                 fill=\"#fff\">Queue</text>",
            ),
        ),
        (
            "a chart with a black axis on white",
            framed(
                "fill=\"none\" stroke=\"#000\" font-size=\"14\"",
                &format!(
                    "<rect width=\"600\" height=\"360\" fill=\"#fff\" stroke=\"none\"/><path \
                     d=\"M60 40V300H560\"/>{bars}"
                ),
            ),
        ),
        (
            "a grey root",
            framed(
                "fill=\"#9b9b9b\" font-size=\"18\"",
                "<rect x=\"40\" y=\"60\" width=\"200\" height=\"90\" fill=\"#141414\"/><text \
                 x=\"60\" y=\"112\">Queue</text><text x=\"60\" y=\"250\" fill=\"#ededed\">a grey \
                 root</text><path d=\"M40 200H300\" stroke=\"#9b9b9b\" stroke-width=\"4\"/>",
            ),
        ),
        (
            "fill none on the root, every shape names its own",
            framed(
                "fill=\"none\" font-size=\"18\"",
                "<rect x=\"40\" y=\"60\" width=\"200\" height=\"90\" fill=\"#141414\" \
                 stroke=\"#4a4a4a\"/><text x=\"60\" y=\"112\" fill=\"#ededed\">Queue</text><path \
                 d=\"M240 105H360\" stroke=\"#2ddcc8\" stroke-width=\"2\"/>",
            ),
        ),
        (
            "a teal line chart, fill none",
            framed(
                "fill=\"none\" stroke=\"#2ddcc8\" stroke-width=\"3\" stroke-linejoin=\"round\"",
                "<path d=\"M60 300 L160 180 L260 230 L360 90 L460 150 L560 60\"/><circle \
                 cx=\"360\" cy=\"90\" r=\"10\"/><rect x=\"40\" y=\"30\" width=\"540\" height=\"300\" \
                 rx=\"12\" stroke=\"#4a4a4a\" stroke-width=\"1\"/>",
            ),
        ),
        (
            "tinted panels",
            framed(
                "fill=\"#2ddcc8\" fill-opacity=\"0.12\" font-size=\"18\"",
                "<rect x=\"40\" y=\"60\" width=\"240\" height=\"200\" rx=\"10\"/><rect x=\"320\" \
                 y=\"60\" width=\"240\" height=\"200\" rx=\"10\"/><text x=\"70\" y=\"120\" \
                 fill=\"#ededed\" fill-opacity=\"1\">Day</text><text x=\"350\" y=\"120\" \
                 fill=\"#ededed\" fill-opacity=\"1\">Night</text><circle cx=\"56\" cy=\"114\" \
                 r=\"8\" fill=\"#ededed\" fill-opacity=\"1\"/>",
            ),
        ),
        (
            "a transparent root",
            outlined("fill=\"transparent\" stroke=\"#9b9b9b\" stroke-width=\"2\""),
        ),
    ]
}

#[gpui_kit::test]
fn a_picture_that_is_seen_is_kept_as_its_author_wrote_it(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    for (name, svg) in fine_as_written() {
        let judged = room.settle(&kept(&svg)).unwrap();
        assert_eq!(judged.sight.seen(), Seen::Well, "{name}");
        assert_eq!(judged.lit, None, "{name}");
        assert!(!judged.is_black_in_parts, "{name}");
    }
}

#[gpui_kit::test]
fn a_frame_in_an_ink_one_sees_through_is_not_filled_whatever_the_spelling(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    for root in [
        "fill=\"rgba(0,0,0,0)\"",
        "fill=\"#0000\"",
        "fill=\"#00000000\"",
        "fill=\"hsla(0, 0%, 0%, 0)\"",
        "fill=\"currentColor\" color=\"#0000\"",
        "fill=\"rgba(0,0,0,0.02)\"",
    ] {
        let judged = room.settle(&kept(&framed(root, BEHIND_A_FRAME))).unwrap();
        assert_eq!(judged.sight.seen(), Seen::Well, "{root}");
        assert_eq!(judged.lit, None, "{root}");
    }
}

#[gpui_kit::test]
fn what_is_black_on_the_black_page_is_drawn_in_the_ink_of_the_page(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let roots = [
        ("fill=\"#000\" color=\"#000\"", Seen::Hardly),
        ("fill=\"black\" color=\"black\"", Seen::Hardly),
        ("fill=\"rgb(0,0,0)\" color=\"rgb(0,0,0)\"", Seen::Hardly),
        ("fill=\"currentColor\" color=\"#0a0a0a\"", Seen::Hardly),
        ("color=\"#050505\" fill=\"currentColor\"", Seen::Hardly),
        ("fill=\"#141414\" color=\"#141414\"", Seen::Hardly),
    ];
    let mut dark: Vec<_> = roots
        .iter()
        .map(|(root, stands_out)| (*root, inked(root), *stands_out))
        .collect();
    dark.push(("a black mark and an orange dot", kept(LOGO), Seen::Well));
    let beside = framed(
        "fill=\"#000\"",
        "<rect x=\"20\" y=\"20\" width=\"200\" height=\"90\"/><circle cx=\"400\" cy=\"80\" \
         r=\"50\"/><rect x=\"300\" y=\"200\" width=\"200\" height=\"90\"/><path d=\"M20 200H160\" \
         stroke=\"#ededed\" stroke-width=\"6\"/>",
    );
    dark.push((
        "black shapes beside a light line",
        kept(&beside),
        Seen::Well,
    ));
    for (name, picture, stands_out) in dark {
        let judged = room.settle(&picture).unwrap();
        assert_eq!(judged.sight.seen(), stands_out, "{name}");
        let lit = judged.lit.expect(name);
        assert_eq!(Some(&lit), picture.in_the_ink_of_the_page().as_ref());
        let shown = room.judge(&lit).unwrap();
        assert!(shown.seen * 10 > shown.painted * 9, "{name}: {shown:?}");
        assert!(shown.seen > judged.sight.seen * 2, "{name}: {shown:?}");
    }
}

#[gpui_kit::test]
fn a_picture_dark_by_the_inks_of_its_shapes_is_not_repainted(cx: &mut TestAppContext) {
    let room = cx.update(Darkroom::of);
    let own = SHAPES.replace("<rect", "<rect fill=\"#000\"");
    let own = own.replace("<circle", "<circle fill=\"#0a0a0a\"");
    let own = own.replace("<text", "<text fill=\"#050505\"");
    let own = own.replace("stroke=\"currentColor\"", "stroke=\"#000\"");
    for root in ["fill=\"#000\"", "fill=\"none\"", ""] {
        let judged = room.settle(&kept(&framed(root, &own))).unwrap();
        assert_eq!(judged.sight.seen(), Seen::Hardly, "{root}");
        assert_eq!(judged.lit, None, "{root}");
    }
}
