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
fn the_words_of_a_picture_are_set_in_the_face_of_the_app() {
    let svg = "<svg viewBox='0 0 9 9' font-family='Times'><text font-family='Inter, sans-serif'>a</text>\
               <text font-family='Courier New'>b</text></svg>";
    let found = clean(svg).unwrap().picture.svg;
    assert!(!found.contains("Times"));
    assert!(found.contains("'.SF NS', Inter, sans-serif"));
    assert!(found.contains("'.SF NS Mono', Courier New"));
    assert_eq!(found.matches(" font-family=").count(), 3);
}

#[test]
fn dark_ink_on_the_black_page_is_noticed() {
    let dark = "<svg viewBox=\"0 0 9 9\"><path stroke=\"#111\"/><path stroke=\"black\"/><path fill=\"#1a1a1a\"/></svg>";
    assert!(clean(dark).unwrap().is_dark);
    let light = dark.replace("#111", "#eee").replace("black", "#2ddcc8");
    assert!(!clean(&light).unwrap().is_dark);
}
