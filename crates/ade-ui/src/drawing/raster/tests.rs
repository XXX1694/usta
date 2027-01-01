use ade_draw::Body;
use gpui_kit::TestAppContext;
use serde_json::json;

use super::judge;

const KEPT_BY_AN_OLDER_USTA: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" \
    height=\"40\" viewBox=\"0 0 90 40\" fill=\"#ededed\" fill=\"#9b9b9b\"><rect width=\"80\" \
    height=\"30\"/></svg>";

fn kept(svg: &str) -> String {
    let asked = json!({ "id": "a", "title": "A", "svg": svg });
    let wish = ade_draw::ask::read("draw_picture", &asked, &|_| Err(String::new())).unwrap();
    match wish.drawing.body {
        Body::Picture(picture) => picture.svg,
        other => panic!("a picture was asked for, not {other:?}"),
    }
}

fn multiplied(levels: usize, each: usize, shapes: usize) -> String {
    let mut svg = String::from("<svg viewBox=\"0 0 90 40\"><g id=\"a0\">");
    svg.push_str(&"<path d=\"M0 0h9\"/>".repeat(shapes));
    svg.push_str("</g>");
    for level in 1..=levels {
        let below = format!("<use href=\"#a{}\"/>", level - 1);
        svg.push_str(&format!("<g id=\"a{level}\">{}</g>", below.repeat(each)));
    }
    svg + "</svg>"
}

#[gpui_kit::test]
fn the_renderer_of_the_window_says_why_it_refuses_a_picture(cx: &mut TestAppContext) {
    let judge = cx.update(|cx| judge(cx));
    let plain = kept("<svg viewBox=\"0 0 90 40\" fill=\"#9b9b9b\"><rect width=\"80\"/></svg>");
    assert_eq!(judge(&plain), Ok(()));
    assert_eq!(judge(&kept(&multiplied(2, 10, 1))), Ok(()));
    for asked in [multiplied(6, 10, 1), multiplied(2, 55, 700)] {
        let why = judge(&kept(&asked)).unwrap_err();
        assert!(why.contains("nodes limit reached"), "{why}");
    }
    let why = judge(KEPT_BY_AN_OLDER_USTA).unwrap_err();
    assert!(
        why.contains("'fill'") && why.contains("already defined"),
        "{why}"
    );
}
