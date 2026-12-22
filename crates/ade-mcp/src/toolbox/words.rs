use ade_devices::{Key, Node};

const MOST_WORDS: usize = 5;
const MOST_LETTERS: usize = 32;
const HIDDEN: &str = "password ••••";
const UNSAID: &str = "text";
const SECRETS: [&str; 12] = [
    "password",
    "passcode",
    "passwort",
    "contraseña",
    "mot de passe",
    "пароль",
    "құпия",
    "пин-код",
    "secret",
    "cvv",
    "cvc",
    "one-time",
];
const PIN: &str = "pin";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Field {
    Open,
    Secret,
    Unknown,
}

pub(super) fn field(node: Option<&Node>, leaves_it: bool) -> Field {
    let Some(node) = node else {
        return Field::Unknown;
    };
    let name = node.name.to_lowercase();
    let is_pin = name
        .split(|letter: char| !letter.is_alphanumeric())
        .any(|word| word == PIN);
    if node.secret || is_pin || SECRETS.iter().any(|secret| name.contains(secret)) {
        Field::Secret
    } else if name.is_empty() || leaves_it || !node.is_field() {
        Field::Unknown
    } else {
        Field::Open
    }
}

pub(super) fn typed(text: &str, field: &Field) -> String {
    match field {
        Field::Open => short("Type", text),
        Field::Secret => format!("Type {HIDDEN}"),
        Field::Unknown => format!("Type {UNSAID}"),
    }
}

pub(super) fn told_of_typing(text: String, field: &Field) -> String {
    match field {
        Field::Open => text,
        Field::Secret => HIDDEN.to_owned(),
        Field::Unknown => UNSAID.to_owned(),
    }
}

pub(super) fn tap(node: Option<&Node>) -> String {
    let named = node.map(|node| [&node.name, &node.value, &node.role]);
    let what = named
        .into_iter()
        .flatten()
        .find(|text| !text.trim().is_empty());
    match (what, node) {
        (Some(_), Some(node)) if node.secret && node.name.is_empty() => "Tap password".to_owned(),
        (Some(what), _) => short("Tap", what),
        (None, _) => "Tap".to_owned(),
    }
}

pub(super) fn press(key: Key) -> String {
    let mut letters = key.name().chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first
        .into_iter()
        .fold("Press ".to_owned(), |mut said, first| {
            said.push(first);
            said + letters.as_str()
        })
}

pub(super) fn open(target: &str) -> String {
    let bare = target
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/');
    short("Open", bare)
}

pub(super) fn swipe(from: (i32, i32), to: (i32, i32)) -> &'static str {
    let (across, down) = (to.0 - from.0, to.1 - from.1);
    match (across.abs() > down.abs(), across > 0, down > 0) {
        (true, true, _) => "Swipe right",
        (true, false, _) => "Swipe left",
        (false, _, true) => "Swipe down",
        (false, _, false) => "Swipe up",
    }
}

pub(super) fn done(words: &str) -> String {
    let (verb, rest) = words.split_at(words.find(' ').unwrap_or(words.len()));
    let done = match verb {
        "Tap" => "Tapped",
        "Type" => "Typed",
        "Press" => "Pressed",
        "Open" => "Opened",
        "Swipe" => "Swiped",
        "Take" => "Took",
        other => other,
    };
    format!("{done}{rest}")
}

pub(super) fn check(name: &str) -> String {
    short("", name)
}

pub(super) fn short(verb: &str, text: &str) -> String {
    let words: Vec<&str> = verb
        .split_whitespace()
        .chain(text.split_whitespace())
        .collect();
    let kept = words[..words.len().min(MOST_WORDS)].join(" ");
    let mut said: String = kept.chars().take(MOST_LETTERS).collect();
    if words.len() > MOST_WORDS || kept.chars().count() > MOST_LETTERS {
        said.truncate(said.trim_end().len());
        said.push('…');
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(role: &str, name: &str) -> Node {
        Node {
            name: name.to_owned(),
            ..Node::new(role)
        }
    }

    #[test]
    fn a_password_is_never_said() {
        let marked = Node {
            secret: true,
            ..named("textbox", "Email")
        };
        let secrets = [
            "Password",
            "Введите пароль",
            "PIN",
            "Card CVV",
            "New passcode",
        ];
        let fields = secrets
            .map(|name| named("textbox", name))
            .into_iter()
            .chain([marked]);
        for node in fields {
            let kind = field(Some(&node), false);
            assert_eq!(typed("hunter2", &kind), "Type password ••••", "{node:?}");
            assert_eq!(told_of_typing("hunter2".to_owned(), &kind), HIDDEN);
        }
        for unsure in [
            None,
            Some(named("textbox", "")),
            Some(named("button", "Continue")),
        ] {
            assert_eq!(
                typed("hunter2", &field(unsure.as_ref(), false)),
                "Type text"
            );
        }
        let shipping = named("textbox", "Shipping address");
        assert_eq!(
            typed("Abai 10", &field(Some(&shipping), false)),
            "Type Abai 10"
        );
        assert_eq!(field(Some(&shipping), true), Field::Unknown);
    }

    #[test]
    fn at_most_five_words_say_it() {
        assert_eq!(tap(Some(&named("button", "Sign in"))), "Tap Sign in");
        assert_eq!(tap(Some(&named("button", ""))), "Tap button");
        assert_eq!(tap(None), "Tap");
        assert_eq!(
            tap(Some(&named("cell", "Lisbon in October with everybody"))),
            "Tap Lisbon in October with…"
        );
        assert_eq!(press(Key::Enter), "Press Enter");
        assert_eq!(open("https://usta.dev/"), "Open usta.dev");
        assert_eq!(swipe((10, 500), (12, 100)), "Swipe up");
        assert_eq!(swipe((10, 500), (300, 480)), "Swipe right");
        assert_eq!(done("Tap Use Face ID"), "Tapped Use Face ID");
        assert_eq!(done("Type password ••••"), "Typed password ••••");
        assert_eq!(done("Tap"), "Tapped");
        assert_eq!(done("Read the screen"), "Read the screen");
        let long = short("Open", "a.very.long.bundle.identifier.of.an.app");
        assert_eq!(long.chars().count(), MOST_LETTERS + 1);
    }
}
