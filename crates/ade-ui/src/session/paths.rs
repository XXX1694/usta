use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ade_core::EventId;
use ade_files::link::{Place, places};
use gpui_kit::base::text::Link;
use gpui_kit::{App, AppContext as _, Global, WeakEntity};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::closed::Part;
use crate::cockpit::{Cockpit, is_a_file_near};
use crate::code::Lead;
use crate::format::is_web_address;
use crate::ids;

const SCHEME: &str = "usta-file:";
const FENCES: [&str; 2] = ["```", "~~~"];
const DRAWN: [&str; 2] = ["mermaid", "svg"];
const LOOKS_AGAIN: Duration = Duration::from_secs(10);
const MOST_KNOWN: usize = 5_000;

type Asked = (PathBuf, String);

struct Seen {
    is_there: bool,
    at: Instant,
}

struct Paths {
    cockpit: WeakEntity<Cockpit>,
    seen: Arc<Mutex<HashMap<Asked, Option<Seen>>>>,
    asks: UnboundedSender<Asked>,
}

impl Global for Paths {}

fn encoded(place: &str) -> String {
    let mut address = String::from(SCHEME);
    for byte in place.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'.' | b'-' | b'_' | b'~' | b':' => {
                address.push(char::from(byte));
            }
            byte => address.push_str(&format!("%{byte:02X}")),
        }
    }
    address
}

fn decoded(address: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(address.len());
    let mut rest = address.bytes();
    while let Some(byte) = rest.next() {
        if byte != b'%' {
            bytes.push(byte);
            continue;
        }
        let digits = [rest.next()?, rest.next()?];
        let digits = str::from_utf8(&digits).ok()?;
        bytes.push(u8::from_str_radix(digits, 16).ok()?);
    }
    String::from_utf8(bytes).ok()
}

fn whole_place(told: &str) -> Option<Place> {
    let mut found = places(told).into_iter();
    let place = found.next()?;
    let is_whole = place.text == (0..told.len()) && found.next().is_none();
    is_whole.then_some(place)
}

fn place_of(address: &str) -> Option<Place> {
    if is_web_address(address) || address.starts_with('#') {
        return None;
    }
    let told = address.strip_prefix(SCHEME).unwrap_or(address);
    whole_place(&decoded(told)?)
}

fn in_a_line(line: &str, linked: &mut String) -> bool {
    let (mut rest, mut has_links) = (line, false);
    while let Some(start) = rest.find('`') {
        let marks = rest[start..].len() - rest[start..].trim_start_matches('`').len();
        let inside = start + marks;
        let mark = &rest[start..inside];
        let end = rest[inside..]
            .match_indices(mark)
            .map(|(at, _)| inside + at)
            .find(|at| !rest[at + marks..].starts_with('`') && !rest[..*at].ends_with('`'));
        let Some(end) = end else {
            break;
        };
        let (told, after) = (&rest[inside..end], end + marks);
        let is_a_link = rest[..start].ends_with('[') && rest[after..].starts_with("](");
        let is_a_place = marks == 1 && !is_a_link && whole_place(told).is_some();
        linked.push_str(&rest[..start]);
        if is_a_place {
            linked.push_str(&format!("[`{told}`]({})", encoded(told)));
            has_links = true;
        } else {
            linked.push_str(&rest[start..after]);
        }
        rest = &rest[after..];
    }
    linked.push_str(rest);
    has_links
}

pub(super) fn linked(text: &str) -> Cow<'_, str> {
    if !text.contains('`') {
        return text.into();
    }
    let (mut linked, mut has_links) = (String::with_capacity(text.len()), false);
    let mut fence: Option<&str> = None;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_start();
        let mark = FENCES.into_iter().find(|mark| bare.starts_with(mark));
        match (mark, fence) {
            (Some(mark), None) => {
                let lang = bare[mark.len()..].trim().to_ascii_lowercase();
                if DRAWN.contains(&lang.as_str()) {
                    return text.into();
                }
                fence = Some(mark);
            }
            (Some(mark), Some(open)) if mark == open => fence = None,
            (None, None) => {
                has_links |= in_a_line(line, &mut linked);
                continue;
            }
            _ => {}
        }
        linked.push_str(line);
    }
    match has_links {
        true => linked.into(),
        false => text.into(),
    }
}

pub(super) fn stands(cockpit: WeakEntity<Cockpit>, cx: &mut App) {
    if !Part::Code.is_open() {
        return;
    }
    let (asks, mut asked) = unbounded_channel::<Asked>();
    let seen: Arc<Mutex<HashMap<Asked, Option<Seen>>>> = Arc::default();
    let known = Arc::clone(&seen);
    cx.set_global(Paths {
        cockpit,
        seen,
        asks,
    });
    cx.spawn(async move |cx| {
        while let Some(first) = asked.recv().await {
            let mut all = vec![first];
            while let Ok(next) = asked.try_recv() {
                all.push(next);
            }
            let known = Arc::clone(&known);
            let is_news = cx.background_spawn(async move {
                let looked = all.into_iter().map(|asked| {
                    let is_there = is_a_file_near(&asked.0, &asked.1);
                    (asked, is_there)
                });
                let looked: Vec<(Asked, bool)> = looked.collect();
                let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
                let is_news = looked.iter().any(|(_, is_there)| *is_there);
                let at = Instant::now();
                for (asked, is_there) in looked {
                    known.insert(asked, Some(Seen { is_there, at }));
                }
                is_news
            });
            if is_news.await {
                cx.update(|cx| cx.refresh_windows());
            }
        }
    })
    .detach();
}

fn root_of(paths: &Paths, cx: &App) -> Option<PathBuf> {
    let cockpit = paths.cockpit.upgrade()?;
    let session = cockpit.read(cx).selected_session()?;
    Some(session.project_root.clone())
}

fn is_there(place: Place, cx: &App) -> bool {
    let Some(paths) = cx.try_global::<Paths>() else {
        return false;
    };
    let Some(root) = root_of(paths, cx) else {
        return false;
    };
    let asked = (root, place.path);
    let mut seen = paths.seen.lock().unwrap_or_else(PoisonError::into_inner);
    let known = seen.get(&asked);
    let is_fresh = known.is_some_and(|known| {
        let known = known.as_ref();
        known.is_none_or(|known| known.is_there || known.at.elapsed() < LOOKS_AGAIN)
    });
    let is_there = known.is_some_and(|known| known.as_ref().is_some_and(|known| known.is_there));
    if !is_fresh {
        if seen.len() >= MOST_KNOWN {
            seen.clear();
        }
        seen.insert(asked.clone(), None);
        paths.asks.send(asked).ok();
    }
    is_there
}

pub(super) fn drawn_link(link: &Link, cx: &App) -> Option<Link> {
    let is_a_file = || place_of(&link.url).is_some_and(|place| is_there(place, cx));
    (is_web_address(&link.url) || is_a_file()).then(|| link.clone())
}

pub(super) fn told(address: &str) -> String {
    let told = address.strip_prefix(SCHEME).and_then(decoded);
    told.unwrap_or_else(|| address.to_owned())
}

pub(super) fn opens(address: &str, cx: &mut App) {
    if is_web_address(address) {
        return cx.open_url(address);
    }
    if let Some(place) = place_of(address) {
        opens_a_place(&place, cx);
    }
}

fn opens_a_place(place: &Place, cx: &mut App) {
    let cockpit = cx.try_global::<Paths>().map(|paths| paths.cockpit.clone());
    if let Some(cockpit) = cockpit.and_then(|cockpit| cockpit.upgrade()) {
        cockpit.update(cx, |cockpit, cx| {
            if let Some(session) = cockpit.selected_session().map(|it| it.id) {
                cockpit.open_told_place(session, place, cx);
            }
        });
    }
}

pub(super) fn lead(event: EventId, at: usize, line: &str, cx: &App) -> Option<Lead> {
    cx.try_global::<Paths>()?;
    let mut told = places(line).into_iter();
    let place = told.find(|place| is_there(place.clone(), cx))?;
    Some(Lead {
        id: ids::told_place(event, at),
        text: place.text.clone(),
        opens: Box::new(move |cx| opens_a_place(&place, cx)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_in_the_words_becomes_a_link_and_nothing_else_does() {
        for (text, wanted) in [
            (
                "See `lib/total.dart:12` and `basket`.",
                "See [`lib/total.dart:12`](usta-file:lib/total.dart:12) and `basket`.",
            ),
            (
                "- `src/a.rs`, `src/b.rs`\n",
                "- [`src/a.rs`](usta-file:src/a.rs), [`src/b.rs`](usta-file:src/b.rs)\n",
            ),
            (
                "[`src/a.rs`](https://example.com)",
                "[`src/a.rs`](https://example.com)",
            ),
            ("```\n`src/a.rs`\n```", "```\n`src/a.rs`\n```"),
            ("``a `src/a.rs` b``", "``a `src/a.rs` b``"),
            ("`cargo test src/a.rs`", "`cargo test src/a.rs`"),
            ("an open ` mark src/a.rs", "an open ` mark src/a.rs"),
            ("", ""),
        ] {
            assert_eq!(linked(text), wanted);
        }
        let drawn = "`src/a.rs`\n```mermaid\na --> b\n```\n";
        assert_eq!(linked(drawn), drawn, "a drawing keeps its place");
    }

    #[test]
    fn an_address_leads_to_a_place() {
        let place = |address: &str| {
            let place = place_of(address)?;
            Some((place.path, place.line))
        };
        let total = Some(("lib/total.dart".to_owned(), Some(12)));
        assert_eq!(place("usta-file:lib/total.dart:12"), total);
        assert_eq!(place("lib/total.dart#L12"), total);
        for no in ["https://example.com/a.rs", "#heading", "mailto:a@b.example"] {
            assert_eq!(place(no), None, "{no}");
        }
        let far = "\u{43c}\u{43e}\u{439}/a.rs:3";
        assert_eq!(told(&encoded(far)), far);
        assert_eq!(told("https://example.com"), "https://example.com");
        for broken in ["usta-file:a%2", "usta-file:a%zz.rs", "usta-file:%ff.rs"] {
            assert_eq!(place(broken), None, "{broken}");
        }
    }
}
