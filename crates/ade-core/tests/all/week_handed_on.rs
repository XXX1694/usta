use crate::source::{self, Kind, Token};
use crate::week_readers::{every_file, holds_a_week_in_the_window, written};

const PLAIN: [&str; 17] = [
    "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16",
    "u32", "u64", "u128", "usize",
];
const TOLD_BY_TWO: [&str; 5] = ["crate", "super", "std", "core", "tokio"];
const WAYS_OUT: [&str; 26] = [
    "open_url",
    "write_to_clipboard",
    "write_to_primary",
    "write_to_find_pasteboard",
    "write_credentials",
    "open_with_system",
    "reveal_path",
    "prompt_for_paths",
    "prompt_for_new_path",
    "http_client",
    "Command",
    "Program",
    "process",
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "UnixStream",
    "UnixListener",
    "net",
    "File",
    "OpenOptions",
    "fs",
    "curl",
    "reqwest",
    "ureq",
    "hyper",
];

const THE_PEN: &str = "ade-ui/src/pen.rs";
const NAMES_OF_THE_REST: [(&str, &[&str]); 7] = [
    (
        THE_PEN,
        &[
            "ade_core",
            "ade_git",
            "ade_host",
            "std::sync",
            "tokio::sync",
        ],
    ),
    (
        "ade-ui/src/settings/here.rs",
        &[
            "ade_core",
            "ade_words",
            "chrono",
            "crate::cockpit",
            "crate::dialogs",
            "crate::ids",
            "crate::page",
            "crate::toasts",
            "crate::tokens",
            "crate::week",
            "crate::words",
            "gpui_kit",
            "std::mem",
            "super::chapters",
            "super::isle",
            "super::line",
            "super::switch",
            "table",
            "tracing",
        ],
    ),
    (
        "ade-ui/src/settings/here/table.rs",
        &[
            "ade_words",
            "crate::fill",
            "crate::ids",
            "crate::tokens",
            "crate::week",
            "gpui_kit",
        ],
    ),
    (
        "ade-ui/src/stage/memory.rs",
        &[
            "ade_core",
            "anyhow",
            "chrono",
            "crate::cockpit",
            "gpui_kit",
            "std::env",
            "std::sync",
            "tracing",
        ],
    ),
    (
        "ade-ui/src/week/card.rs",
        &[
            "ade_core",
            "ade_words",
            "chrono",
            "crate::cockpit",
            "crate::folio",
            "crate::ids",
            "crate::look",
            "crate::prefs",
            "crate::surface",
            "crate::tokens",
            "crate::words",
            "gpui_kit",
            "std::mem",
            "std::sync",
            "super::kept",
            "tracing",
        ],
    ),
    (
        "ade-ui/src/week/mod.rs",
        &[
            "ade_core",
            "card",
            "chrono",
            "crate::pen",
            "crate::prefs",
            "gpui_kit",
            "told",
            "tracing",
        ],
    ),
    (
        "ade-ui/src/week/told.rs",
        &["ade_core", "ade_words", "chrono", "gpui_kit", "std::cmp"],
    ),
];
const LEAVES_BY: [(&str, &[&str]); 7] = [
    (THE_PEN, &[]),
    ("ade-ui/src/settings/here.rs", &["write_to_clipboard"]),
    ("ade-ui/src/settings/here/table.rs", &[]),
    ("ade-ui/src/stage/memory.rs", &[]),
    ("ade-ui/src/week/card.rs", &[]),
    ("ade-ui/src/week/mod.rs", &[]),
    ("ade-ui/src/week/told.rs", &[]),
];

fn is_a_head(tokens: &[Token], at: usize) -> bool {
    let token = &tokens[at];
    let sign = |at: Option<usize>| at.and_then(|at| tokens.get(at));
    let is_colon = |at: Option<usize>| sign(at).is_some_and(|it| it.is(":"));
    let goes_on = is_colon(Some(at + 1)) && is_colon(Some(at + 2));
    let names_next = sign(Some(at + 3)).is_some_and(|it| it.kind == Kind::Name || it.is("{"));
    let is_inside = is_colon(at.checked_sub(1)) && is_colon(at.checked_sub(2));
    let first = token.text.chars().next();
    let begins_small = first.is_some_and(|first| first.is_lowercase() || first == '_');
    let is_a_module = begins_small && !PLAIN.contains(&token.text.as_str());
    token.kind == Kind::Name && is_a_module && goes_on && names_next && !is_inside
}

fn seconds(tokens: &[Token], at: usize) -> Vec<&str> {
    let after = &tokens[(at + 3).min(tokens.len())..];
    let Some(first) = after.first() else {
        return Vec::new();
    };
    if !first.is("{") {
        return vec![first.text.as_str()];
    }
    let (mut deep, mut leads, mut names) = (0_i32, false, Vec::new());
    for token in after {
        if token.is("{") {
            deep += 1;
            leads = deep == 1;
        } else if token.is("}") {
            deep -= 1;
            if deep == 0 {
                break;
            }
        } else if token.is(",") {
            leads = deep == 1;
        } else if token.kind == Kind::Name && leads {
            names.push(token.text.as_str());
            leads = false;
        }
    }
    names
}

fn brings_in(tokens: &[Token], at: usize) -> bool {
    let next = tokens.get(at + 1);
    tokens[at].is("use") && next.is_some_and(|next| next.kind == Kind::Name || next.is("{"))
}

fn brought_in(tokens: &[Token]) -> Vec<(usize, usize)> {
    let begins = (0..tokens.len()).filter(|at| brings_in(tokens, *at));
    let whole = begins.map(|at| {
        let rest = tokens[at..].iter();
        let long = rest.take_while(|token| !token.is(";")).count();
        (at + 1, at + long)
    });
    whole.collect()
}

fn names_of_the_rest(tokens: &[Token]) -> Vec<String> {
    let uses = brought_in(tokens);
    let is_brought = |at: usize| uses.iter().any(|(from, to)| (*from..*to).contains(&at));
    let known: Vec<&str> = (0..tokens.len())
        .filter(|at| is_brought(*at) && tokens[*at].kind == Kind::Name)
        .map(|at| tokens[at].text.as_str())
        .collect();
    let leads = |at: usize| uses.iter().any(|(from, _)| *from == at);
    let mut all = Vec::new();
    for at in 0..tokens.len() {
        let head = tokens[at].text.as_str();
        let is_new = !is_brought(at) && is_a_head(tokens, at) && !known.contains(&head);
        let by_two = TOLD_BY_TWO.contains(&head) && (leads(at) || is_a_head(tokens, at));
        if by_two {
            let seconds = seconds(tokens, at).into_iter();
            all.extend(seconds.map(|second| format!("{head}::{second}")));
        } else if leads(at) || is_new {
            all.push(head.to_owned());
        }
    }
    all.sort_unstable();
    all.dedup();
    all
}

fn leaves_by(tokens: &[Token]) -> Vec<&str> {
    let names = tokens.iter().filter(|token| token.kind == Kind::Name);
    let out = names.filter(|token| WAYS_OUT.contains(&token.text.as_str()));
    out.map(|token| token.text.as_str()).collect()
}

#[test]
fn what_holds_a_week_in_the_window_names_no_more_of_the_rest_than_is_written_here() {
    let files = every_file();
    let pinned: Vec<&str> = NAMES_OF_THE_REST.iter().map(|(file, _)| *file).collect();
    let mut carry = vec![THE_PEN];
    carry.extend(holds_a_week_in_the_window());
    assert_eq!(pinned, carry, "the pen every ask goes through and the six");
    for (file, rest) in NAMES_OF_THE_REST {
        let tokens = files.iter().find(|(name, _)| name == file);
        let (_, tokens) = tokens.unwrap_or_else(|| panic!("{file} is gone"));
        assert_eq!(
            names_of_the_rest(tokens),
            rest,
            "{file} holds what stays on this Mac and names something new. Whatever it names \
             can be handed the numbers and the answers: write the name here only if it sends \
             nothing on, keeps nothing in a file and shows nothing outside this window"
        );
        let out = written(&LEAVES_BY, file).unwrap_or_default();
        assert_eq!(
            leaves_by(tokens),
            out,
            "{file} holds what stays on this Mac and got a way out of the window"
        );
    }
}

#[test]
fn the_guard_of_the_week_sees_a_hand_over_and_a_way_out() {
    let rest = |text: &str| names_of_the_rest(&source::tokens(text));
    assert_eq!(
        rest("crate::release::count::hears(told.opened.clone(), told.answered.clone());"),
        ["crate::release"]
    );
    assert_eq!(
        rest("crate::release::count::hears(serde_json::to_string(&ask).unwrap_or_default());"),
        ["crate::release", "serde_json"]
    );
    assert_eq!(
        rest("use crate::{ids, about::report::{self, Report}};\nuse super::{line::Line, switch};"),
        ["crate::about", "crate::ids", "super::line", "super::switch"]
    );
    assert_eq!(
        rest("ade_mcp::tell(&text); std::fs::write(path, text)?; chrono::Local::now();"),
        ["ade_mcp", "chrono", "std::fs"]
    );
    assert_eq!(
        rest(
            "use ade_words as say;\nuse crate::tokens::{Type, space};\nsay::week::here(); space::S4"
        ),
        ["ade_words", "crate::tokens"]
    );
    assert_eq!(rest("fn drawn() -> impl IntoElement + use<> {}"), [""; 0]);
    assert!(
        rest("WeekAsk::ForgetOpened; u64::from(n); it.collect::<Vec<_>>(); a.b(c: d)").is_empty()
    );
    let out = |text: &str| leaves_by(&source::tokens(text)).join(" ");
    assert_eq!(
        out("cx.open_url(&format!(\"https://example.com/?{text}\"));"),
        "open_url"
    );
    assert_eq!(
        out("cx.write_to_clipboard(one); cx.write_to_clipboard(other);"),
        "write_to_clipboard write_to_clipboard"
    );
    assert_eq!(out("Command::new(\"curl\").arg(text).spawn()"), "Command");
    assert!(out("let opened = told.opened.clone();").is_empty());
}
