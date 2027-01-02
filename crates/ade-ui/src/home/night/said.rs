use ade_core::{Outcome, QueueReason, QueuedTask};
use ade_words as say;
use gpui_kit::{App, Pixels, Window};

use super::super::leaf::{Columns, Leaf};
use super::super::queue::Over;
use super::name_wide;
use crate::names::{CUT, Script};
use crate::tokens::{face, home, night, space};

const TAIL: &str = ": ";
const LEAST_OF_A_FILE: usize = 8;

fn grave() -> Script {
    Script::name(face::META.px())
}

fn with_its_ends(file: &str, kept: usize) -> String {
    let letters: Vec<char> = file.chars().collect();
    let (head, tail) = (kept.div_ceil(2), kept / 2);
    let head: String = letters[..head].iter().collect();
    let tail: String = letters[letters.len() - tail..].iter().collect();
    format!("{head}{CUT}{tail}")
}

fn holds_in(file: &str, fits: impl Fn(&str) -> bool) -> String {
    let whole = say::night::holds(file);
    if fits(&whole) {
        return whole;
    }
    let shorter = (LEAST_OF_A_FILE..file.chars().count()).rev();
    let mut shorter = shorter.map(|kept| say::night::holds(with_its_ends(file, kept)));
    let mut least = whole;
    shorter
        .find(|told| {
            least.clone_from(told);
            fits(told)
        })
        .unwrap_or(least)
}

pub(in crate::home) fn holds(file: &str, room: Pixels, window: &Window, cx: &App) -> String {
    holds_in(file, |told| grave().reaches(told, window, cx) <= room)
}

pub(super) fn wide<'a>(
    files: impl Iterator<Item = &'a str>,
    columns: Columns,
    window: &Window,
    cx: &App,
) -> Pixels {
    let (usual, name) = match columns.leaf {
        Leaf::Annotated => (night::SAID.px(), name_wide(columns.text)),
        Leaf::Plain => (night::SAID_SHORTLY.px(), columns.text * night::NAME_LEAST),
    };
    let most = columns.text - name - night::SCALE_NARROW.px() - space::S4 * 2.;
    let needs = files.map(|file| grave().reaches(&say::night::holds(file), window, cx));
    let needs = needs.fold(Pixels::ZERO, |most, needs| most.max(needs.ceil()));
    usual.max(needs.min(most))
}

fn first_words(said: &str) -> &str {
    let first = said.split_once(". ").map_or(said, |(first, _)| first);
    first.trim_end_matches('.')
}

fn without_its_tail(said: &str) -> &str {
    said.split_once(TAIL).map_or(said, |(said, _)| said)
}

fn shortly(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Proven => say::night::proven(),
        Outcome::NotProven => say::night::not_proven(),
        Outcome::Failed => say::night::failed(),
        Outcome::Stopped => say::night::stopped(),
        Outcome::Skipped => say::night::skipped(),
        Outcome::WaitsForYou => say::night::waits(),
    }
}

fn whole_or_shorter(outcome: Outcome, result: &str, fits: impl Fn(&str) -> bool) -> String {
    let whole = first_words(result);
    let short = without_its_tail(whole);
    let ways = match outcome {
        Outcome::Stopped => [short, short],
        _ => [whole, short],
    };
    let told = ways.into_iter().find(|told| fits(told));
    told.unwrap_or_else(|| shortly(outcome)).to_owned()
}

pub(super) fn told(
    over: &Over,
    task: &QueuedTask,
    (leaf, room): (Leaf, Pixels),
    window: &Window,
    cx: &App,
) -> String {
    let is_a_check = matches!(task.reason, Some(QueueReason::Checks(_)));
    if let Some(file) = &over.secret {
        return holds(file, room, window, cx);
    }
    let words = Script::words(face::META.px());
    match over.outcome {
        outcome if !leaf.annotated() => shortly(outcome).to_owned(),
        Outcome::Skipped => say::night::skipped().to_owned(),
        Outcome::Failed if is_a_check => say::signal::tests_failed().to_owned(),
        outcome => whole_or_shorter(outcome, &over.result, |told| {
            words.reaches(told, window, cx) <= room
        }),
    }
}

pub(in crate::home) fn beside_a_button(lane: Pixels) -> Pixels {
    lane - home::SIGNS.px() - home::WAY.px() - space::S4
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    #[test]
    fn a_file_in_a_commit_is_cut_in_its_middle_and_never_what_is_said_of_it() {
        let told = |file: &str, room: usize| {
            said_in(Tongue::Russian, || {
                holds_in(file, |told| told.chars().count() <= room)
            })
        };
        assert_eq!(told(".env", 15), ".env в коммите");
        let long = "service-account-of-the-shop.json";
        assert_eq!(told(long, 60), format!("{long} в коммите"));
        assert_eq!(told(long, 24), "service…p.json в коммите");
        assert_eq!(told(long, 3), "serv…json в коммите", "the warning stays");
    }

    #[test]
    fn what_stopped_a_task_is_said_without_its_tail_and_never_as_a_stump() {
        let fits = |room: usize| move |told: &str| told.chars().count() <= room;
        let circles = said_in(Tongue::Russian, || say::queue::circles("cargo test --all"));
        let told = |outcome, result: &str, room| {
            said_in(Tongue::Russian, || {
                whole_or_shorter(outcome, result, fits(room))
            })
        };
        let stopped = Outcome::Stopped;
        assert_eq!(told(stopped, &circles, 99), "Остановлена, ходила по кругу");
        assert_eq!(told(stopped, &circles, 12), "Остановлена");
        let passed = said_in(Tongue::Russian, || say::home::check_passed("lint"));
        assert_eq!(told(Outcome::Proven, &passed, 20), "Прошло: lint");
    }
}
