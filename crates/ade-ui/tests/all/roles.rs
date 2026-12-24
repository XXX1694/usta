use std::path::Path;

use crate::source::{self, Kind, Token, told};

const OWNERS: [&str; 5] = ["look/", "tokens/", "tokens.rs", "theme.rs", "gallery/"];
const PAINTERS: [&str; 7] = [
    "commits/paint.rs",
    "drawing/",
    "figures.rs",
    "glass/",
    "session/beside.rs",
    "session/cards/body.rs",
    "team/",
];
const FINEST: f32 = 1.5;
const CLOCKS: [&str; 34] = [
    "about/",
    "app.rs",
    "bridge.rs",
    "carried/",
    "cockpit/",
    "demo.rs",
    "fault/",
    "hearing.rs",
    "history.rs",
    "instance.rs",
    "kept.rs",
    "launch.rs",
    "layout_memory.rs",
    "notify.rs",
    "offscreen/",
    "outbox.rs",
    "prefs.rs",
    "project/",
    "projects",
    "publish.rs",
    "quit.rs",
    "readiness/",
    "release/",
    "sight.rs",
    "smoke.rs",
    "stage/",
    "storage.rs",
    "terminal/",
    "terminals/",
    "tools.rs",
    "trouble/",
    "ages.rs",
    "pulse.rs",
    "motion",
];
const KIT_STEPS: [&str; 14] = [
    "xs", "sm", "md", "lg", "xl", "base", "2xl", "3xl", "none", "small", "medium", "large", "half",
    "px",
];
const KIT_SIDES: [&str; 40] = [
    "p",
    "px",
    "py",
    "pt",
    "pb",
    "pl",
    "pr",
    "m",
    "mx",
    "my",
    "mt",
    "mb",
    "ml",
    "mr",
    "gap",
    "gap_x",
    "gap_y",
    "w",
    "h",
    "size",
    "min_w",
    "min_h",
    "max_w",
    "max_h",
    "top",
    "left",
    "right",
    "bottom",
    "inset",
    "rounded",
    "border",
    "border_t",
    "border_b",
    "border_l",
    "border_r",
    "text",
    "shadow",
    "line_height",
    "basis",
    "space",
];

fn views() -> Vec<(String, Vec<Token>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = source::files(&root);
    assert!(files.len() > 300, "{} files were read", files.len());
    let named = files.iter().map(|file| {
        let name = file.strip_prefix(&root).unwrap().display().to_string();
        (name, source::read(file))
    });
    named.collect()
}

fn is_in(file: &str, places: &[&str]) -> bool {
    places.iter().any(|place| file.starts_with(place))
}

fn assert_none(found: Vec<String>, what: &str) {
    assert!(found.is_empty(), "{what}:\n{}", found.join("\n"));
}

fn number(token: &Token) -> Option<f32> {
    let bare = token.text.replace('_', "");
    let bare = bare.trim_end_matches("f32").trim_end_matches('.');
    (token.kind == Kind::Number).then(|| bare.parse().unwrap_or(f32::NAN))
}

fn names_a_colour(rest: &[Token]) -> bool {
    let Token { kind, text, .. } = &rest[0];
    let hex = |digits: &str| digits.chars().all(|digit| digit.is_ascii_hexdigit());
    match kind {
        Kind::Number => {
            let digits = text
                .strip_prefix("0x")
                .map(|digits| digits.replace('_', ""));
            digits.is_some_and(|digits| digits.len() == 6 && hex(&digits))
        }
        Kind::Text => {
            let digits = text.strip_prefix('#');
            digits.is_some_and(|digits| matches!(digits.len(), 3 | 6 | 8) && hex(digits))
        }
        Kind::Name => {
            let is_made = matches!(text.as_str(), "rgb" | "rgba" | "hsla")
                && rest.get(1).is_some_and(|next| next.is("("))
                && rest.get(2).is_some_and(|next| next.kind == Kind::Number);
            let is_named = matches!(text.as_str(), "white" | "black" | "red" | "green" | "blue")
                && told(&rest[1..], &["(", ")"]);
            let is_built =
                told(rest, &["Hsla", "{"]) && rest.get(3).is_some_and(|next| next.is(":"));
            is_made || is_named || is_built
        }
        Kind::Sign => false,
    }
}

#[test]
fn no_view_names_a_colour() {
    let mut found = Vec::new();
    for (file, tokens) in views() {
        if is_in(&file, &OWNERS) {
            continue;
        }
        for at in 0..tokens.len() {
            if names_a_colour(&tokens[at..]) {
                found.push(format!("{file}:{} {}", tokens[at].line, tokens[at].text));
            }
        }
    }
    assert_none(
        found,
        "a colour is a role in look/, a view asks cx.look() or fill::",
    );
}

fn is_a_step_of_the_kit(name: &str) -> bool {
    let named = KIT_SIDES
        .iter()
        .filter_map(|side| name.strip_prefix(side)?.strip_prefix('_'));
    named.into_iter().any(|step| {
        let is_number = step.starts_with(|first: char| first.is_ascii_digit());
        let is_line = name.starts_with("border") && matches!(step, "1" | "2");
        let is_free = step == "0" || is_line;
        (is_number && !is_free) || KIT_STEPS.contains(&step)
    })
}

#[test]
fn no_view_names_a_size() {
    let mut found = Vec::new();
    for (file, tokens) in views() {
        if is_in(&file, &OWNERS) || is_in(&file, &["berkut/", "offscreen/"]) {
            continue;
        }
        let paints = is_in(&file, &PAINTERS);
        let hidden: Vec<&str> = tokens
            .windows(4)
            .filter(|next| told(&next[..1], &["const"]) && told(&next[2..], &[":", "f32"]))
            .map(|next| next[1].text.as_str())
            .collect();
        for at in 0..tokens.len() {
            let rest = &tokens[at..];
            let given = rest.get(2).filter(|_| {
                told(rest, &["px", "("])
                    || told(rest, &["rems", "("])
                    || told(rest, &["relative", "("])
            });
            let is_direct = given.and_then(number).is_some_and(|size| {
                let is_share = rest[0].is("relative");
                let is_fine = paints && size <= FINEST;
                size != 0.0 && !is_fine && !(is_share && matches!(size, 0.5 | 1.0))
            });
            let is_hidden = given.is_some_and(|name| hidden.contains(&name.text.as_str()));
            let is_step = rest.len() > 2
                && rest[0].is(".")
                && rest[2].is("(")
                && is_a_step_of_the_kit(&rest[1].text);
            let is_font = told(rest, &["font_family", "("]) && rest[2].kind == Kind::Text;
            if is_direct || is_hidden || is_step || is_font {
                let shown: String = rest.iter().take(4).map(|it| it.text.as_str()).collect();
                found.push(format!("{file}:{} {shown}", rest[0].line));
            }
        }
    }
    assert_none(found, "a size is a token in tokens/");
}

#[test]
fn no_view_names_a_curve() {
    let mut found = Vec::new();
    for (file, tokens) in views() {
        if is_in(&file, &OWNERS) || is_in(&file, &["motion"]) {
            continue;
        }
        let waits = is_in(&file, &CLOCKS);
        for at in 0..tokens.len() {
            let rest = &tokens[at..];
            let is_curve = [
                "Easing",
                "cubic_bezier",
                "with_easing",
                "ease_in_out",
                "Spring",
            ]
            .iter()
            .any(|name| rest[0].is(name));
            let is_time = !waits
                && told(rest, &["Duration", ":", ":"])
                && rest
                    .get(3)
                    .is_some_and(|name| name.text.starts_with("from_"))
                && rest.get(5).is_some_and(|given| given.kind == Kind::Number);
            if is_curve || is_time {
                let shown: String = rest.iter().take(6).map(|it| it.text.as_str()).collect();
                found.push(format!("{file}:{} {shown}", rest[0].line));
            }
        }
    }
    assert_none(
        found,
        "a curve and a length of motion are tokens in tokens/motion.rs",
    );
}

#[test]
fn the_guards_see_what_they_look_for() {
    let read = |text: &str| source::without_tests(source::tokens(text));
    let sees = |text: &str| names_a_colour(&read(text));
    assert!(sees("0x2ddcc8") && sees("\"#2ddcc8\"") && sees("rgb(1)") && sees("white()"));
    assert!(!sees("0x811c_9dc5_u32") && !sees("rgb(look.text)") && !sees("\"#1 of 3\""));
    assert!(is_a_step_of_the_kit("gap_2") && is_a_step_of_the_kit("text_sm"));
    assert!(!is_a_step_of_the_kit("p_0") && !is_a_step_of_the_kit("border_t_1"));
    assert!(!is_a_step_of_the_kit("text_right") && !is_a_step_of_the_kit("w_full"));
    let tested = "fn a() {} #[cfg(test)] mod tests { fn b() { rgb(1) } } fn c() {}";
    let left: String = read(tested).iter().map(|it| it.text.as_str()).collect();
    assert_eq!(left, "fna(){}fnc(){}");
    let odd = "let a = 'x'; let b: &'a str = r#\"0x111111 \"quoted\"\"#; 0..3; 1.5.max(2.)";
    let texts: Vec<Token> = read(odd)
        .into_iter()
        .filter(|it| it.kind == Kind::Text)
        .collect();
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].text, "0x111111 \"quoted\"");
}
