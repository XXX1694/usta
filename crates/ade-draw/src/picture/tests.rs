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

fn read_again(asked: &str) -> String {
    let kept = clean(asked).unwrap().picture.svg;
    let read = roxmltree::Document::parse(&kept);
    assert!(read.is_ok(), "{:?} in {kept}", read.err());
    kept
}

#[test]
fn the_ink_the_picture_names_for_itself_is_written_once() {
    let asked = "<svg viewBox=\"0 0 600 90\" font-size=\"12\" fill=\"#9b9b9b\" color=\"#2ddcc8\">\
                 <rect width=\"9\" height=\"9\"/><text y=\"30\">a</text></svg>";
    let kept = read_again(asked);
    assert_eq!(kept.matches(" fill=").count(), 1, "{kept}");
    assert_eq!(kept.matches(" color=").count(), 1, "{kept}");
    assert!(kept.contains(" fill=\"#9b9b9b\"") && kept.contains(" color=\"#2ddcc8\""));
    let only_fill =
        read_again("<svg viewBox=\"0 0 9 9\" fill=\"#9b9b9b\"><rect width=\"9\"/></svg>");
    assert!(only_fill.contains(" color=\"#ededed\"") && !only_fill.contains(" fill=\"#ededed\""));
    let plain = read_again("<svg viewBox=\"0 0 9 9\"><rect width=\"9\" height=\"9\"/></svg>");
    assert!(plain.contains(" fill=\"#ededed\" color=\"#ededed\""));
}

#[test]
fn an_ink_that_is_left_out_leaves_the_ink_of_the_page() {
    let asked =
        "<svg viewBox=\"0 0 9 9\" fill=\"url(https://example.com/#a)\"><rect width=\"9\"/></svg>";
    let found = clean(asked).unwrap();
    assert_eq!(found.left_out, ["an outside link"]);
    assert_eq!(found.picture.svg.matches(" fill=\"#ededed\"").count(), 1);
    assert!(roxmltree::Document::parse(&found.picture.svg).is_ok());
}

#[test]
fn a_link_written_in_both_ways_is_kept_once() {
    let asked = "<svg viewBox=\"0 0 9 9\" xmlns:xlink=\"http://www.w3.org/1999/xlink\">\
                 <defs><path id=\"a\" d=\"M0 0h9\"/></defs><use href=\"#a\" xlink:href=\"#a\"/></svg>";
    let kept = read_again(asked);
    assert_eq!(kept.matches(" href=\"#a\"").count(), 1, "{kept}");
}

#[test]
fn what_is_kept_of_a_picture_can_be_read_again() {
    let awkward = [
        "<svg viewBox='0 0 9 9' fill='#111' stroke='#eee' color='red' font-size='9'><path d='M0 0'/></svg>",
        "<svg viewBox='0 0 9 9' FILL='#111' fill='#222'><path d='M0 0'/></svg>",
        "<svg viewBox='0 0 9 9' xml:space='preserve' xmlns:a='urn:a' a:fill='x' fill='#222'><path a:d='M0 0' d='M1 1'/></svg>",
        "<svg viewBox='0 0 9 9'><text x='1' X='2'>a &amp; b &lt; c \" d ' e</text><title>]]&gt;</title></svg>",
        "<svg viewBox='0 0 9 9'><style>.a{fill:#eee} /* &lt;b&gt; \" */</style><path class='a' d='M0 0'/></svg>",
        "<svg viewBox='0 0 9 9'><path d='M0 0' fill='&quot;&lt;&amp;&#9;&#10;'/><text>&#9;&#10;&#13;</text></svg>",
        "<svg viewBox='0 0 9 9' xmlns:xlink='http://www.w3.org/1999/xlink'><linearGradient id='g' xlink:href='#h' href='#h'/>\
         <linearGradient id='h'/><rect fill='url(#g)'/></svg>",
    ];
    for asked in awkward {
        read_again(asked);
    }
}
