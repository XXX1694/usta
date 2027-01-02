mod named;

use std::path::Path;

use self::named::*;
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
const WASHES: [&str; 2] = ["added", "removed"];
const WASHED: [&str; 2] = ["code/rows.rs", "editor/hunt/lines.rs"];
const LIGHTS: [&str; 2] = ["over_shadow", "BoxShadow"];
const FINEST: f32 = 1.5;
const LEAST_LENGTH: f32 = 3.5;
const HASHES: [&str; 2] = ["agent_look.rs", "field/rows.rs"];
const TURNS_COLOURS: [&str; 2] = ["contrast.rs", "terminal/palette.rs"];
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
const CLOCKS: &[&str] = &[
    "carried/aside.rs",
    "carried/mod.rs",
    "carried/picture.rs",
    "carried/seen.rs",
    "cockpit/agent.rs",
    "cockpit/answers.rs",
    "cockpit/arrival.rs",
    "cockpit/collisions/mod.rs",
    "cockpit/devices.rs",
    "cockpit/door.rs",
    "cockpit/ground.rs",
    "cockpit/history.rs",
    "cockpit/keeping.rs",
    "cockpit/lacks.rs",
    "cockpit/link.rs",
    "cockpit/outlived.rs",
    "cockpit/ports.rs",
    "cockpit/questions.rs",
    "cockpit/readiness.rs",
    "cockpit/repair.rs",
    "cockpit/server.rs",
    "cockpit/sharing.rs",
    "cockpit/slots/work.rs",
    "cockpit/start.rs",
    "cockpit/whereabouts.rs",
    "editor/document/contest.rs",
    "editor/document/looking.rs",
    "editor/document/places.rs",
    "editor/document/saving.rs",
    "editor/find/mod.rs",
    "editor/follow.rs",
    "editor/page/again.rs",
    "editor/page/leaving.rs",
    "editor/tongue/form.rs",
    "editor/tongue/offering.rs",
    "editor/tongue/remedies.rs",
    "editor/tongue/ways.rs",
    "fault/errand.rs",
    "files/acts.rs",
    "files/reads.rs",
    "hearing.rs",
    "instance.rs",
    "outside.rs",
    "prefs.rs",
    "projects/moving.rs",
    "quit.rs",
    "quit/apart.rs",
    "quit/system.rs",
    "readiness/patience.rs",
    "readiness/step.rs",
    "release/asks.rs",
    "release/count.rs",
    "release/mod.rs",
    "release/network.rs",
    "release/stays.rs",
    "release/turn.rs",
    "release/update.rs",
    "session/paths.rs",
    "smoke.rs",
    "sounds/mod.rs",
    "stage/phones.rs",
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

#[test]
fn the_wash_of_a_diff_line_is_a_ground_and_never_an_ink() {
    let mut found = Vec::new();
    for (file, tokens) in views() {
        if is_in(&file, &OWNERS) || is_in(&file, &WASHED) {
            continue;
        }
        for at in 1..tokens.len() {
            let rest = &tokens[at..];
            let is_a_wash = WASHES.iter().any(|wash| rest[0].is(wash));
            let is_called = tokens[at - 1].text.ends_with(':') && of_a_fill(&tokens[..at]);
            let is_a_ground = tokens[..at].iter().rev().take(6).any(|it| it.is("bg"));
            if is_a_wash && is_called && !is_a_ground {
                found.push(format!("{file}:{} {}", rest[0].line, rest[0].text));
            }
        }
    }
    assert_none(
        found,
        "a wash is a tenth of a colour and cannot be read: a word takes theme.success or theme.danger",
    );
}

fn of_a_fill(before: &[Token]) -> bool {
    before.iter().rev().take(3).any(|it| it.is("fill"))
}

#[test]
fn every_hint_is_made_where_it_learns_to_wrap() {
    let makes = |tokens: &[Token]| {
        let words: Vec<&str> = tokens.iter().map(|it| it.text.as_str()).collect();
        words == ["Tooltip", ":", ":", "new"] || words[..3] == ["Tooltip", "::", "new"]
    };
    let mut found = Vec::new();
    for (file, tokens) in views() {
        let places = tokens.windows(4).filter(|tokens| makes(tokens));
        found.extend(places.map(|it| format!("{file}:{}", it[0].line)));
    }
    assert_none(found, "a hint is tip::words or tip::shown");
}

#[test]
fn only_what_covers_others_casts_a_shadow() {
    let mut found = Vec::new();
    for (file, tokens) in views() {
        if is_in(&file, &OWNERS) || file == "surface.rs" {
            continue;
        }
        let shadows = tokens
            .iter()
            .filter(|token| LIGHTS.iter().any(|light| token.is(light)));
        found.extend(shadows.map(|token| format!("{file}:{} {}", token.line, token.text)));
    }
    assert_none(
        found,
        "an island is flat: surface::island lays the one shadow, under an overlay",
    );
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
