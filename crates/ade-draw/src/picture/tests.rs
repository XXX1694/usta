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
        "<path/>".repeat(MOST as usize + 1)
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

fn linked(links: &str) -> Cleaned {
    let asked = format!(
        "<svg viewBox=\"0 0 9 9\" xmlns:xlink=\"http://www.w3.org/1999/xlink\">\
         <path id=\"a\" d=\"M0 0h9\"/><use {links}/></svg>"
    );
    let found = clean(&asked).unwrap();
    assert!(roxmltree::Document::parse(&found.picture.svg).is_ok());
    found
}

#[test]
fn of_two_spellings_of_a_link_only_a_checked_one_is_kept() {
    let outside = "http://e.example/a.svg#x";
    let orders = [
        format!("href=\"#a\" xlink:href=\"{outside}\""),
        format!("xlink:href=\"{outside}\" href=\"#a\""),
        format!("xlink:href=\"#a\" href=\"{outside}\""),
        format!("href=\"{outside}\" xlink:href=\"#a\""),
    ];
    for links in orders {
        let found = linked(&links);
        let svg = &found.picture.svg;
        assert!(!svg.contains("e.example"), "{links}: {svg}");
        assert_eq!(
            svg.matches("<use href=\"#a\"/>").count(),
            1,
            "{links}: {svg}"
        );
        assert_eq!(found.left_out, ["an outside link"], "{links}");
    }
    let found = linked(&format!("href=\"{outside}\" xlink:href=\"{outside}?b\""));
    assert!(
        found.picture.svg.contains("<use/>"),
        "{}",
        found.picture.svg
    );
    assert_eq!(found.left_out, ["an outside link ×2"]);
}

#[test]
fn a_style_that_could_fetch_is_left_out_however_it_is_spelled() {
    let sheets = [
        "@\\69mport \"http://e.example/a.css\";",
        ".a{fill:u\\72l(http://e.example/a.svg#x)}",
        ".a{background:image-set(\"http://e.example/a.png\" 1x)}",
        ".a{background:-webkit-image-set(\"http://e.example/a.png\" 1x)}",
        ".a{background-image:image(\"http://e.example/a.png\")}",
        ".a{background:cross-fade(\"http://e.example/a.png\", red)}",
        "@font-face{font-family:x;src:src(\"http://e.example/a.woff\")}",
    ];
    for sheet in sheets {
        let asked = format!(
            "<svg viewBox='0 0 9 9'><style>{sheet}</style><path class='a' d='M0 0'/></svg>"
        );
        let found = clean(&asked).unwrap();
        assert!(!found.picture.svg.contains("e.example"), "{sheet}");
        assert!(!found.picture.svg.contains("<style"), "{sheet}");
        assert_eq!(found.left_out.len(), 1, "{sheet}: {:?}", found.left_out);
    }
    let attribute = "<svg viewBox='0 0 9 9'><path d='M0 0' style='fill:u\\72l(http://e.example/#x)'/>\
                     <path d='M1 1' style='background:image-set(\"http://e.example/a.png\" 1x)'/></svg>";
    let found = clean(attribute).unwrap();
    assert!(
        !found.picture.svg.contains("e.example"),
        "{}",
        found.picture.svg
    );
    assert_eq!(found.picture.svg.matches(" style=").count(), 0);
    let plain = "<svg viewBox='0 0 9 9'><style>.a{fill:url(#g);font-family:'SF Pro'}</style>\
                 <linearGradient id='g'/><path class='a' d='M0 0'/></svg>";
    let found = clean(plain).unwrap();
    assert!(found.picture.svg.contains("<style>") && found.left_out.is_empty());
}

#[test]
fn a_shape_inside_defs_is_not_multiplied_whatever_the_picture_says_of_its_space() {
    let nested = "<svg viewBox=\"0 0 9 9\" data-x=\"xmlns=\"><defs><g id=\"a\"><path d=\"M0 0\"/>\
                  <use href=\"#b\"/></g></defs><symbol id=\"b\"><use href=\"#a\"/></symbol>\
                  <use href=\"#a\"/></svg>";
    let found = clean(nested).unwrap();
    assert_eq!(
        found.picture.svg.matches("<use").count(),
        1,
        "{}",
        found.picture.svg
    );
    assert_eq!(found.left_out, ["use ×2"]);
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

#[test]
fn a_picture_can_be_drawn_again_in_the_ink_of_the_page() {
    let asked = "<svg viewBox='0 0 9 9' fill='#000' color='black' stroke='#111'>\
                 <rect width='9' fill='#000' aria-label='a &quot; fill=&quot;b'/></svg>";
    let dark = clean(asked).unwrap().picture;
    let lit = dark.in_the_ink_of_the_page().unwrap();
    assert!(roxmltree::Document::parse(&lit.svg).is_ok());
    assert!(
        lit.svg
            .contains(" fill=\"#ededed\" color=\"#ededed\" stroke=\"#111\">")
    );
    assert!(
        lit.svg.contains("<rect width=\"9\" fill=\"#000\""),
        "{}",
        lit.svg
    );
    assert_eq!((lit.width, lit.height), (dark.width, dark.height));
    assert_eq!(lit.in_the_ink_of_the_page(), None);
    let plain = clean("<svg viewBox='0 0 9 9'><rect width='9' fill='#000'/></svg>").unwrap();
    assert_eq!(plain.picture.in_the_ink_of_the_page(), None);
}

#[test]
fn what_a_renderer_saw_says_how_much_of_a_picture_stands_out() {
    let of = |painted, seen| Sight {
        all: 1_000_000,
        painted,
        seen,
    };
    assert_eq!(of(0, 0).seen(), Seen::Nothing);
    assert_eq!(of(499, 499).seen(), Seen::Nothing);
    assert_eq!(of(600_000, 499).seen(), Seen::Hardly);
    assert_eq!(of(600_000, 500).seen(), Seen::Well);
    assert_eq!(Sight::default().seen(), Seen::Nothing);
}

#[test]
fn none_and_transparent_on_the_root_are_no_ink_to_change() {
    let rooted = |root: &str| {
        let asked = format!("<svg viewBox='0 0 9 9' {root}><path d='M0 0h9'/></svg>");
        clean(&asked).unwrap().picture
    };
    for root in [
        "fill='none' stroke='#ededed'",
        "fill='NONE' stroke='currentColor'",
        "fill='transparent' stroke='#000'",
        "fill=' none ' color='transparent'",
        "fill='url(#g)'",
        "fill='#ededed' color='#ededed'",
        "fill='#9b9b9b' color='#2ddcc8'",
        "stroke='#000'",
    ] {
        assert_eq!(rooted(root).in_the_ink_of_the_page(), None, "{root}");
    }
    let lit = rooted("fill='none' color='#000' stroke='currentColor'");
    let lit = lit.in_the_ink_of_the_page().unwrap().svg;
    assert!(
        lit.contains(" fill=\"none\" color=\"#ededed\" stroke=\"currentColor\">"),
        "{lit}"
    );
    let lit = rooted("fill='rgb(0,0,0)' fill-opacity='.5'");
    let lit = lit.in_the_ink_of_the_page().unwrap().svg;
    assert!(
        lit.contains(" fill=\"#ededed\" fill-opacity=\".5\">"),
        "{lit}"
    );
}

#[test]
fn the_ink_of_the_page_is_taken_only_for_what_was_black_and_hides_nothing() {
    let of = |painted, seen| Sight {
        all: 1_000_000,
        painted,
        seen,
    };
    let none = Change::default();
    let (unseen, lit) = (of(200_000, 0), of(200_000, 200_000));
    assert!(unseen.wants_the_ink_of_the_page(lit, none));
    assert!(of(200_000, 400).wants_the_ink_of_the_page(lit, none));
    assert!(!unseen.wants_the_ink_of_the_page(of(200_000, 400), none));
    assert!(!of(0, 0).wants_the_ink_of_the_page(lit, none));

    let outline = of(200_000, 19_000);
    let flooded = of(200_000, 200_000);
    assert!(!outline.wants_the_ink_of_the_page(flooded, none));
    let logo = Change {
        taken: 180_000,
        unseen: 178_000,
        edges: 1_200,
        lost: 0,
        gained: 4_000,
    };
    assert!(outline.wants_the_ink_of_the_page(flooded, logo));
    let words_lost = Change { lost: 600, ..logo };
    assert!(!outline.wants_the_ink_of_the_page(flooded, words_lost));
    let a_card_of_the_palette = Change {
        unseen: 2_000,
        ..logo
    };
    assert!(!outline.wants_the_ink_of_the_page(flooded, a_card_of_the_palette));
    let little_more = Change {
        gained: 1_100,
        ..logo
    };
    assert!(!outline.wants_the_ink_of_the_page(flooded, little_more));
    let a_speck = Change {
        taken: 300,
        unseen: 300,
        edges: 40,
        lost: 0,
        gained: 60,
    };
    assert!(!outline.wants_the_ink_of_the_page(flooded, a_speck));
}
