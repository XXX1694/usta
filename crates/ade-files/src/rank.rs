use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

use crate::index::Files;
use crate::keys::on_the_other_layout;

const LOOKS_EVERY: usize = 1_024;
const IS_THE_NAME: u32 = 60;
const BEGINS_THE_NAME: u32 = 24;
const WAS_OPEN: u32 = 30;
const WAS_TOUCHED: u32 = 16;
const IS_CHANGED: u32 = 12;

#[derive(Clone, Debug, Default)]
pub struct Warm {
    pub recent: HashMap<String, usize>,
    pub touched: HashSet<String>,
    pub changed: HashSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ranked {
    pub path: String,
    pub score: u32,
    pub letters: Vec<u32>,
}

pub struct Ranker {
    matcher: Matcher,
}

impl Default for Ranker {
    fn default() -> Self {
        Self {
            matcher: Matcher::new(Config::DEFAULT.match_paths()),
        }
    }
}

struct Typed {
    pattern: Pattern,
    plain: String,
    is_as_typed: bool,
}

impl Typed {
    fn of(text: &str, is_as_typed: bool) -> Self {
        let pattern = Pattern::new(
            text,
            CaseMatching::Smart,
            Normalization::Smart,
            AtomKind::Fuzzy,
        );
        Self {
            pattern,
            plain: text.trim().to_lowercase(),
            is_as_typed,
        }
    }
}

fn name_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

impl Warm {
    fn adds(&self, path: &str) -> u32 {
        let recent = self.recent.get(path).map_or(0, |ago| {
            WAS_OPEN.saturating_sub(u32::try_from(*ago).unwrap_or(WAS_OPEN))
        });
        let touched = u32::from(self.touched.contains(path)) * WAS_TOUCHED;
        let changed = u32::from(self.changed.contains(path)) * IS_CHANGED;
        recent + touched + changed
    }
}

impl Ranker {
    fn score(&mut self, typed: &Typed, path: &str, room: &mut Vec<char>) -> Option<u32> {
        let whole = typed
            .pattern
            .score(Utf32Str::new(path, room), &mut self.matcher)?;
        let name = name_of(path);
        let of_the_name = typed
            .pattern
            .score(Utf32Str::new(name, room), &mut self.matcher);
        let low = name.to_lowercase();
        let stem = low.split_once('.').map_or(low.as_str(), |(stem, _)| stem);
        let exact = match &typed.plain {
            plain if *plain == low || *plain == stem => IS_THE_NAME,
            plain if low.starts_with(plain.as_str()) => BEGINS_THE_NAME,
            _ => 0,
        };
        Some(whole + of_the_name.unwrap_or(0) + exact)
    }

    fn letters(&mut self, typed: &Typed, path: &str, letters: &mut Vec<u32>) {
        let (mut room, mut of_the_name) = (Vec::new(), Vec::new());
        let whole = Utf32Str::new(path, &mut room);
        let name = Utf32Str::new(name_of(path), &mut of_the_name);
        let before = u32::try_from(whole.len() - name.len()).unwrap_or(0);
        let pattern = &typed.pattern;
        if pattern.indices(name, &mut self.matcher, letters).is_some() {
            letters.iter_mut().for_each(|letter| *letter += before);
        } else {
            letters.clear();
            pattern.indices(whole, &mut self.matcher, letters);
        }
        letters.sort_unstable();
        letters.dedup();
    }

    pub fn rank(
        &mut self,
        files: &Files,
        typed: &str,
        warm: &Warm,
        most: usize,
        stop: &AtomicBool,
    ) -> Vec<Ranked> {
        let other = on_the_other_layout(typed).map(|other| Typed::of(&other, false));
        let ways: Vec<Typed> = [Some(Typed::of(typed, true)), other]
            .into_iter()
            .flatten()
            .filter(|typed| !typed.plain.is_empty())
            .collect();
        let mut room = Vec::new();
        let mut found: Vec<(Reverse<u32>, usize, &str, bool)> = Vec::new();
        for (at, path) in files.paths.iter().enumerate() {
            if at % LOOKS_EVERY == 0 && stop.load(Ordering::Relaxed) {
                return Vec::new();
            }
            let way = ways
                .iter()
                .find_map(|way| Some((self.score(way, path, &mut room)?, way.is_as_typed)));
            if let Some((score, is_as_typed)) = way {
                let score = score + warm.adds(path);
                found.push((Reverse(score), path.len(), path, is_as_typed));
            }
        }
        if found.len() > most {
            found.select_nth_unstable(most);
            found.truncate(most);
        }
        found.sort_unstable();
        let first = ways.first().filter(|way| way.is_as_typed);
        let told = found
            .into_iter()
            .map(|(Reverse(score), _, path, is_as_typed)| {
                let mut letters = Vec::new();
                if let Some(way) = first.filter(|_| is_as_typed) {
                    self.letters(way, path, &mut letters);
                }
                Ranked {
                    path: path.to_owned(),
                    score,
                    letters,
                }
            });
        told.collect()
    }
}
