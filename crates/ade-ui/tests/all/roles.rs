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
const LEAST_LENGTH: f32 = 3.5;
const HASHES: [&str; 2] = ["agent_look.rs", "field/rows.rs"];
const TURNS_COLOURS: [&str; 2] = ["contrast.rs", "terminal/palette.rs"];
const NAMED_COLOURS: [&str; 6] = ["white", "black", "red", "green", "blue", "yellow"];
const KIT_OWN: [&str; 13] = [
    "chart_1",
    "chart_2",
    "chart_3",
    "chart_4",
    "chart_5",
    "list_highlight_foreground",
    "red",
    "green",
    "blue",
    "yellow",
    "magenta",
    "cyan",
    "description_list_label",
];
const CURVES: [&str; 11] = [
    "powi",
    "powf",
    "Easing",
    "cubic_bezier",
    "with_easing",
    "Spring",
    "ease_in_out",
    "ease_out_quint",
    "quadratic",
    "bounce",
    "pulsating_between",
];
const BEGINNINGS: [&str; 5] = ["const", "static", "let", "fn", "{"];
const CLOCKS: [&str; 32] = [
    "carried/aside.rs",
    "carried/mod.rs",
    "carried/picture.rs",
    "carried/seen.rs",
    "cockpit/agent.rs",
    "cockpit/answers.rs",
    "cockpit/arrival.rs",
    "cockpit/devices.rs",
    "cockpit/ground.rs",
    "cockpit/history.rs",
    "cockpit/keeping.rs",
    "cockpit/lacks.rs",
    "cockpit/link.rs",
    "cockpit/outlived.rs",
    "cockpit/questions.rs",
    "cockpit/readiness.rs",
    "cockpit/repair.rs",
    "cockpit/server.rs",
    "cockpit/slots/work.rs",
    "cockpit/start.rs",
    "cockpit/whereabouts.rs",
    "fault/errand.rs",
    "hearing.rs",
    "prefs.rs",
    "projects/moving.rs",
    "quit.rs",
    "quit/system.rs",
    "readiness/step.rs",
    "release/mod.rs",
    "smoke.rs",
    "stage/phones.rs",
    "storage/tidy.rs",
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

fn inside(tokens: &[Token]) -> &[Token] {
    let mut deep = 0;
    for (at, token) in tokens.iter().enumerate() {
        match token.text.as_str() {
            _ if token.kind != Kind::Sign => {}
            "(" | "[" | "{" => deep += 1,
            ")" | "]" | "}" => {
                deep -= 1;
                if deep == 0 {
                    return &tokens[1..at];
                }
            }
            _ => {}
        }
    }
    &[]
}

fn own_numbers(tokens: &[Token], least: f32) -> Vec<&str> {
    let consts = tokens.windows(6).filter(|next| {
        let is_number = told(&next[..1], &["const"]) && told(&next[2..], &[":", "f32", "="]);
        is_number && number(&next[5]).is_some_and(|value| value >= least)
    });
    let lets = tokens.windows(5).filter(|next| {
        told(next, &["let"])
            && next[2].is("=")
            && next[4].is(";")
            && number(&next[3]).is_some_and(|value| value >= least)
    });
    let known = consts.map(|next| next[1].text.as_str());
    known
        .chain(lets.map(|next| next[1].text.as_str()))
        .collect()
}

fn hex_digits(text: &str) -> usize {
    text.chars().take_while(char::is_ascii_hexdigit).count()
}

fn has_a_hex_colour(text: &str) -> bool {
    let whole = text.strip_prefix('#');
    let is_short = whole.is_some_and(|rest| rest.len() == 3 && hex_digits(rest) == 3);
    let mut marks = text.match_indices('#');
    is_short || marks.any(|(at, _)| matches!(hex_digits(&text[at + 1..]), 6 | 8))
}

fn names_a_colour(rest: &[Token]) -> bool {
    let Token { kind, text, .. } = &rest[0];
    let is_built = |name: &str| {
        told(rest, &[name, "{"])
            && rest.get(3).is_some_and(|next| next.is(":"))
            && !rest.get(4).is_some_and(|next| next.is(":"))
    };
    match kind {
        Kind::Number => {
            let digits = text
                .strip_prefix("0x")
                .map(|digits| digits.replace('_', ""));
            digits.is_some_and(|digits| {
                let bare = digits.split(['u', 'i']).next().unwrap_or_default();
                matches!(bare.len(), 6 | 8) && hex_digits(bare) == bare.len()
            })
        }
        Kind::Text => has_a_hex_colour(text),
        Kind::Name => {
            let is_made = matches!(text.as_str(), "rgb" | "rgba" | "hsla")
                && rest.get(1).is_some_and(|next| next.is("("))
                && inside(&rest[1..])
                    .iter()
                    .any(|given| given.kind == Kind::Number);
            let is_grey = text == "opaque_grey" && rest.get(1).is_some_and(|next| next.is("("));
            let is_named =
                is_grey || NAMED_COLOURS.contains(&text.as_str()) && told(&rest[1..], &["(", ")"]);
            is_made || is_named || is_built("Hsla") || is_built("Rgba")
        }
        Kind::Sign => false,
    }
}

fn of_the_kit(rest: &[Token]) -> bool {
    let asked = told(rest, &["theme", "."]) || told(rest, &["theme", "(", ")", "."]);
    let name = rest.iter().skip_while(|token| !token.is(".")).nth(1);
    asked && name.is_some_and(|name| KIT_OWN.contains(&name.text.as_str()))
}

fn names_a_share(rest: &[Token], own: &[&str]) -> bool {
    let is_asked = ["opacity", "alpha", "mix"]
        .iter()
        .any(|call| told(rest, &[call, "("]));
    let is_defined = rest[0].is("mix") && rest.len() > 2 && rest[2].is("from");
    if !is_asked || is_defined {
        return false;
    }
    let given = inside(&rest[1..]);
    let given = match given {
        [all @ .., comma] if comma.is(",") => all,
        _ => given,
    };
    let last = match rest[0].is("mix") {
        true => {
            let comma = given.iter().rposition(|token| token.is(","));
            &given[comma.map_or(0, |at| at + 1)..]
        }
        false => given,
    };
    match last {
        [only] => {
            number(only).is_some_and(|share| share != 0.0 && share != 1.0)
                || own.contains(&only.text.as_str())
        }
        _ => last.iter().any(|token| {
            let is_a_factor = number(token).is_none_or(|it| matches!(it, 0.0 | 0.5 | 1.0 | 2.0));
            !is_a_factor || own.contains(&token.text.as_str())
        }),
    }
}

#[test]
fn no_view_names_a_colour() {
    let mut found = Vec::new();
    for (file, tokens) in views() {
        if is_in(&file, &OWNERS) {
            continue;
        }
        let own = own_numbers(&tokens, 0.0);
        for at in 0..tokens.len() {
            let rest = &tokens[at..];
            let is_a_hash = HASHES.contains(&file.as_str()) && rest[0].kind == Kind::Number;
            let is_turned = TURNS_COLOURS.contains(&file.as_str()) && rest[0].is("Rgba");
            let is_wrong = (names_a_colour(rest) && !is_a_hash && !is_turned)
                || of_the_kit(rest)
                || (names_a_share(rest, &own) && !is_in(&file, &["berkut/"]));
            if is_wrong {
                let shown: String = rest.iter().take(4).map(|it| it.text.as_str()).collect();
                found.push(format!("{file}:{} {shown}", rest[0].line));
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
        let own = own_numbers(&tokens, LEAST_LENGTH);
        for at in 0..tokens.len() {
            let rest = &tokens[at..];
            let is_length = told(rest, &["px", "("]) || told(rest, &["rems", "("]);
            let is_share = told(rest, &["relative", "("]);
            let given = match is_length || is_share {
                true => inside(&rest[1..]),
                false if told(rest, &["Pixels", ":", ":", "from", "("]) => inside(&rest[4..]),
                false => &[],
            };
            let alone = given.len() <= 2;
            let is_direct = given.iter().any(|token| {
                number(token).is_some_and(|size| {
                    let is_a_factor = !alone && matches!(size, 0.5 | 1.0 | 2.0);
                    let is_whole = is_share && matches!(size, 0.5 | 1.0);
                    let is_fine = paints && size <= FINEST;
                    size != 0.0 && !is_a_factor && !is_whole && !is_fine
                })
            });
            let is_hidden = given.iter().any(|name| own.contains(&name.text.as_str()));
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
        if is_in(&file, &OWNERS)
            || is_in(&file, &["motion", "offscreen/", "berkut/", "contrast.rs"])
        {
            continue;
        }
        let waits = CLOCKS.contains(&file.as_str());
        let times: Vec<&str> = tokens
            .windows(4)
            .filter(|next| told(&next[..1], &["const"]) && told(&next[2..], &[":", "u64"]))
            .map(|next| next[1].text.as_str())
            .collect();
        for at in 0..tokens.len() {
            let rest = &tokens[at..];
            let is_curve = CURVES.iter().any(|name| rest[0].is(name));
            let mut before = tokens[..at].iter().rev();
            let begins = before.find(|token| BEGINNINGS.iter().any(|it| token.is(it)));
            let is_named = begins.is_some_and(|token| token.is("const"));
            let is_time = !(waits && is_named)
                && told(rest, &["Duration", ":", ":"])
                && rest
                    .get(3)
                    .is_some_and(|name| name.text.starts_with("from_"))
                && inside(&rest[4..]).iter().any(|given| {
                    given.kind == Kind::Number || times.contains(&given.text.as_str())
                });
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
    let sees = |text: &str| {
        let tokens = read(text);
        let own = own_numbers(&tokens, 0.0);
        let mut starts = 0..tokens.len();
        starts.any(|at| {
            let rest = &tokens[at..];
            names_a_colour(rest) || of_the_kit(rest) || names_a_share(rest, &own)
        })
    };
    for wrong in [
        "0x2ddcc8",
        "0x2ddcc8ff",
        "0x2ddcc8_u32",
        "\"#2ddcc8\"",
        "\"<path fill='#2ddcc8'/>\"",
        "rgb(1)",
        "hsla(h, 0.5, l, 1.)",
        "Rgba { r: 0.1, g }",
        "yellow()",
        "cx.theme().blue",
        "ink.opacity(0.37)",
        "ink.alpha(0.2)",
        "mix(a, b, 0.4)",
        "mix(a, b, 0.4,)",
        "ink.opacity(0.37,)",
        "ink.opacity(s * 0.37)",
        "opaque_grey(0.3, 1.)",
        "let faint = 0.4; ink.opacity(faint)",
        "const FAINT: f32 = 0.4; mix(a, b, FAINT)",
    ] {
        assert!(sees(wrong), "{wrong}");
    }
    for right in [
        "rgb(look.text)",
        "\"#1 of 3\"",
        "fn a(cx: &App) -> Hsla { fill::card(cx) }",
        "ink.opacity(1.0 - share)",
        "ink.opacity(0.)",
        "mix(a, b, share::SPARK)",
        "theme.border",
    ] {
        assert!(!sees(right), "{right}");
    }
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
