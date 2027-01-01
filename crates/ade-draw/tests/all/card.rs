use ade_draw::card::{Card, Count, Dress, HIGH, WIDE, runs, svg};

const DRESS: Dress<'static> = Dress {
    ground: "#050505",
    text: "#ededed",
    quiet: "#9b9b9b",
    accent: "#2ddcc8",
    hairline: "#242424",
    font: "'Some Face', sans-serif",
    mark: "M0 0L10 0L10 10Z",
    mark_field: [0.0, 0.0, 10.0, 10.0],
};

fn count(figure: &str, says: &str) -> Count {
    Count {
        figure: figure.to_owned(),
        says: says.to_owned(),
    }
}

fn a_night() -> Card {
    Card {
        name: "Usta".to_owned(),
        title: "Night queue".to_owned(),
        counts: vec![
            count("3 / 8", "tasks done"),
            count("2", "passed their checks"),
            count("5 h 12 min", "of agent work"),
        ],
        link: "example.com/usta".to_owned(),
    }
}

fn texts(drawn: &str) -> Vec<String> {
    let read = roxmltree::Document::parse(drawn).unwrap();
    let texts = read.descendants().filter(|node| node.has_tag_name("text"));
    let whole = |node: roxmltree::Node<'_, '_>| {
        let parts = node.descendants().filter(|part| part.is_text());
        parts.filter_map(|part| part.text()).collect::<String>()
    };
    texts.map(whole).collect()
}

#[test]
fn the_card_draws_its_words_and_nothing_else() {
    let card = a_night();
    let drawn = svg(&card, &DRESS);
    assert_eq!(texts(&drawn), card.words());
    assert_eq!(
        card.words(),
        [
            "Usta",
            "Night queue",
            "3 / 8",
            "tasks done",
            "2",
            "passed their checks",
            "5 h 12 min",
            "of agent work",
            "example.com/usta",
        ]
    );
}

#[test]
fn a_number_is_large_and_what_stands_beside_it_is_small() {
    assert_eq!(
        runs("5 h 12 min"),
        [(true, "5"), (false, " h "), (true, "12"), (false, " min")]
    );
    assert_eq!(runs("3 / 8"), [(true, "3"), (false, " / 8")]);
    assert_eq!(runs("12 / 140"), [(true, "12"), (false, " / 140")]);
    assert_eq!(runs("5\u{a0}ч"), [(true, "5"), (false, "\u{a0}ч")]);
    assert_eq!(runs(""), []);
    let drawn = svg(&a_night(), &DRESS);
    let read = roxmltree::Document::parse(&drawn).unwrap();
    let spans = read.descendants().filter(|node| node.has_tag_name("tspan"));
    let drawn: Vec<(&str, &str, &str)> = spans
        .map(|span| {
            let of = |name| span.attribute(name).unwrap();
            (span.text().unwrap(), of("font-size"), of("fill"))
        })
        .collect();
    let large = |text| (text, "60", DRESS.text);
    let small = |text| (text, "22", DRESS.quiet);
    assert_eq!(
        drawn,
        [
            large("3"),
            small(" / 8"),
            large("2"),
            large("5"),
            small(" h "),
            large("12"),
            small(" min"),
        ]
    );
}

fn columns(drawn: &str) -> Vec<(f32, f32, usize)> {
    let read = roxmltree::Document::parse(drawn).unwrap();
    let figures = read
        .descendants()
        .filter(|node| node.has_tag_name("text") && node.children().any(|it| it.is_element()));
    let of = |figure: roxmltree::Node<'_, '_>| {
        let number = |name, of: roxmltree::Node<'_, '_>| -> f32 {
            of.attribute(name).unwrap().parse().unwrap()
        };
        let spans = || figure.children().filter(|it| it.is_element());
        let large = spans().map(|span| number("font-size", span));
        let large = large.fold(0.0, f32::max);
        let digits = spans().filter(|span| number("font-size", *span) == large);
        let digits = digits.map(|span| span.text().unwrap().len()).sum();
        (number("x", figure), large, digits)
    };
    figures.map(of).collect()
}

#[test]
fn the_columns_keep_apart_and_a_long_night_is_drawn_smaller() {
    let usual = columns(&svg(&a_night(), &DRESS));
    assert_eq!(usual.len(), 3);
    assert!(
        usual.iter().all(|(_, large, _)| *large == 60.0),
        "{usual:?}"
    );
    let longest = Card {
        counts: vec![
            count("128 / 130", "тапсырма дайын"),
            count("128", "тексеруден өтті"),
            count("23\u{a0}сағ 59\u{a0}мин", "агенттер жұмысы"),
        ],
        ..a_night()
    };
    let long = columns(&svg(&longest, &DRESS));
    let size = long[0].1;
    assert!((36.0..60.0).contains(&size), "{long:?}");
    assert!(long.iter().all(|(_, large, _)| *large == size), "{long:?}");
    for laid in [usual, long] {
        assert_eq!(laid[0].0, 48.0, "the first stands at the edge");
        for pair in laid.windows(2) {
            let (at, large, digits) = pair[0];
            let least = digits as f32 * large / 2.0;
            assert!(pair[1].0 >= at + least + 24.0, "{laid:?}");
        }
        let (at, large, digits) = laid[2];
        assert!(at + digits as f32 * large / 2.0 <= WIDE - 48.0, "{laid:?}");
    }
}

#[test]
fn the_card_has_one_size_and_stands_on_whole_dots_at_twice_its_size() {
    let drawn = svg(&a_night(), &DRESS);
    let read = roxmltree::Document::parse(&drawn).unwrap();
    let root = read.root_element();
    assert_eq!(root.attribute("width"), Some("640"));
    assert_eq!(root.attribute("height"), Some("360"));
    assert_eq!((WIDE, HIGH), (640.0, 360.0));
    let placed = read.descendants().flat_map(|node| {
        let places = ["x", "y", "width", "height"].into_iter();
        places.filter_map(move |name| node.attribute(name))
    });
    for place in placed {
        let twice = place.parse::<f32>().unwrap() * 2.0;
        assert!((twice - twice.round()).abs() < f32::EPSILON, "{place}");
    }
    let ground = root.first_element_child().unwrap();
    assert_eq!(ground.attribute("fill"), Some(DRESS.ground));
    assert_eq!(ground.attribute("width"), Some("640"));
}

#[test]
fn what_is_written_on_the_card_cannot_break_out_of_it() {
    let mut card = a_night();
    card.title = "<script>&\"</script>".to_owned();
    card.counts.push(count("9", "one too many"));
    let drawn = svg(&card, &DRESS);
    let words = texts(&drawn);
    assert!(
        words.contains(&"<script>&\"</script>".to_owned()),
        "{words:?}"
    );
    assert!(!drawn.contains("<script>"), "{drawn}");
    assert!(
        !drawn.contains("one too many"),
        "a fourth count is not drawn"
    );
}
