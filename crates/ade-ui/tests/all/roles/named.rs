use crate::source::{Kind, Token, told};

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

pub fn number(token: &Token) -> Option<f32> {
    let bare = token.text.replace('_', "");
    let bare = bare.trim_end_matches("f32").trim_end_matches('.');
    (token.kind == Kind::Number).then(|| bare.parse().unwrap_or(f32::NAN))
}

pub fn inside(tokens: &[Token]) -> &[Token] {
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

pub fn own_numbers(tokens: &[Token], least: f32) -> Vec<&str> {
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

pub fn hex_digits(text: &str) -> usize {
    text.chars().take_while(char::is_ascii_hexdigit).count()
}

pub fn has_a_hex_colour(text: &str) -> bool {
    let whole = text.strip_prefix('#');
    let is_short = whole.is_some_and(|rest| rest.len() == 3 && hex_digits(rest) == 3);
    let mut marks = text.match_indices('#');
    is_short || marks.any(|(at, _)| matches!(hex_digits(&text[at + 1..]), 6 | 8))
}

pub fn names_a_colour(rest: &[Token]) -> bool {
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

pub fn of_the_kit(rest: &[Token]) -> bool {
    let asked = told(rest, &["theme", "."]) || told(rest, &["theme", "(", ")", "."]);
    let name = rest.iter().skip_while(|token| !token.is(".")).nth(1);
    asked && name.is_some_and(|name| KIT_OWN.contains(&name.text.as_str()))
}

pub fn names_a_share(rest: &[Token], own: &[&str]) -> bool {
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

pub fn is_a_step_of_the_kit(name: &str) -> bool {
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
