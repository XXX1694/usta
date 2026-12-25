use std::collections::HashMap;
use std::fs;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use grep_matcher::{Captures as _, Matcher as _};
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{BinaryDetection, Searcher, SearcherBuilder, Sink, SinkMatch};
use ignore::WalkState;
use ignore::overrides::{Override, OverrideBuilder};

use crate::index::{file_in, walk};
use crate::spans::{Span, Spans};

const MOST_HITS: usize = 10_000;
const LARGEST: u64 = 10 * 1024 * 1024;
const LONGEST_LINE: usize = 400;
const BEFORE_THE_WORD: usize = 80;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    pub words: String,
    pub is_case_kept: bool,
    pub is_whole_word: bool,
    pub is_an_expression: bool,
    pub only_in: Vec<String>,
    pub except: Vec<String>,
    pub with_ignored: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub line: u32,
    pub places: Vec<Range<usize>>,
    pub shown: String,
    pub lit: Vec<Range<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InFile {
    pub path: String,
    pub hits: Vec<Hit>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub files: usize,
    pub hits: usize,
    pub is_cut: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AskError {
    #[error("there is nothing to look for")]
    Nothing,
    #[error("the expression is not finished")]
    Expression,
    #[error("the pattern of the files is not finished")]
    Files,
}

pub type Overlay = HashMap<PathBuf, Arc<str>>;

pub struct Search {
    root: PathBuf,
    ask: Ask,
    matcher: RegexMatcher,
    files: Override,
}

fn window(line: &str, first: usize) -> Range<usize> {
    let mut start = match line.len() > LONGEST_LINE {
        true => first.saturating_sub(BEFORE_THE_WORD),
        false => 0,
    };
    while !line.is_char_boundary(start) {
        start -= 1;
    }
    let end = line.floor_char_boundary(start + LONGEST_LINE);
    start..end.min(line.len())
}

fn hit(line: u32, text: &str, places: Vec<Range<usize>>) -> Option<Hit> {
    let first = places.first()?.start;
    let seen = window(text, first);
    let lead = text[seen.clone()].len() - text[seen.clone()].trim_start().len();
    let from = (seen.start + lead).min(first);
    let shown = text[from..seen.end].trim_end().to_owned();
    let lit = places
        .iter()
        .filter(|place| place.end <= from + shown.len())
        .map(|place| place.start - from..place.end - from);
    Some(Hit {
        line,
        lit: lit.collect(),
        shown,
        places,
    })
}

pub fn hit_at(line: u32, text: &str, place: Range<usize>) -> Option<Hit> {
    text.get(place.clone())?;
    hit(line, text, Vec::from([place]))
}

struct Gathers<'a> {
    matcher: &'a RegexMatcher,
    hits: Vec<Hit>,
    room: usize,
}

impl Sink for Gathers<'_> {
    type Error = io::Error;

    fn matched(&mut self, _: &Searcher, found: &SinkMatch<'_>) -> Result<bool, io::Error> {
        let Ok(text) = str::from_utf8(found.bytes()) else {
            return Ok(true);
        };
        let text = text.trim_end_matches(['\n', '\r']);
        let mut places = Vec::new();
        self.matcher
            .find_iter(text.as_bytes(), |place| {
                if !place.is_empty() {
                    places.push(place.start()..place.end());
                }
                true
            })
            .map_err(io::Error::other)?;
        let line = u32::try_from(found.line_number().unwrap_or(0)).unwrap_or(u32::MAX);
        if let Some(hit) = hit(line, text, places) {
            self.room = self.room.saturating_sub(hit.places.len());
            self.hits.push(hit);
        }
        Ok(self.room > 0)
    }
}

fn overrides(root: &Path, ask: &Ask) -> Result<Override, AskError> {
    let mut files = OverrideBuilder::new(root);
    let except = ask.except.iter().map(|glob| format!("!{glob}"));
    for glob in ask.only_in.iter().cloned().chain(except) {
        files.add(&glob).map_err(|_| AskError::Files)?;
    }
    files.build().map_err(|_| AskError::Files)
}

impl Search {
    pub fn new(root: &Path, ask: &Ask) -> Result<Self, AskError> {
        if ask.words.is_empty() {
            return Err(AskError::Nothing);
        }
        let matcher = RegexMatcherBuilder::new()
            .case_insensitive(!ask.is_case_kept)
            .word(ask.is_whole_word)
            .fixed_strings(!ask.is_an_expression)
            .line_terminator(Some(b'\n'))
            .build(&ask.words)
            .map_err(|_| AskError::Expression)?;
        Ok(Self {
            root: root.to_owned(),
            files: overrides(root, ask)?,
            matcher,
            ask: ask.clone(),
        })
    }

    pub fn places(&self, text: &str) -> Vec<Range<usize>> {
        let mut places = Vec::new();
        let read = self.matcher.find_iter(text.as_bytes(), |place| {
            if !place.is_empty() {
                places.push(place.start()..place.end());
            }
            places.len() < MOST_HITS
        });
        match read {
            Ok(()) => places,
            Err(_) => Vec::new(),
        }
    }

    pub fn instead(&self, text: &str, place: &Range<usize>, with: &str) -> String {
        if !self.ask.is_an_expression {
            return with.to_owned();
        }
        let filled = || {
            let mut groups = self.matcher.new_captures().ok()?;
            let is_met = self
                .matcher
                .captures_at(text.as_bytes(), place.start, &mut groups);
            let mut filled = Vec::new();
            groups.interpolate(
                |name| self.matcher.capture_index(name),
                text.as_bytes(),
                with.as_bytes(),
                &mut filled,
            );
            String::from_utf8(filled)
                .ok()
                .filter(|_| is_met.ok() == Some(true))
        };
        filled().unwrap_or_else(|| with.to_owned())
    }

    pub fn edits(&self, text: &str, chosen: &[Hit], with: &str) -> Option<Spans> {
        let now = self.in_text(text);
        let now: HashMap<u32, &Hit> = now.iter().map(|hit| (hit.line, hit)).collect();
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(at, _)| at + 1));
        let mut spans = Vec::new();
        for hit in chosen {
            if now.get(&hit.line) != Some(&hit) {
                return None;
            }
            let start = *starts.get(usize::try_from(hit.line).ok()?.checked_sub(1)?)?;
            spans.extend(hit.places.iter().map(|place| {
                let old = start + place.start..start + place.end;
                Span {
                    new: self.instead(text, &old, with),
                    old,
                }
            }));
        }
        Spans::new(spans, text).ok()
    }

    pub fn in_text(&self, text: &str) -> Vec<Hit> {
        self.gathered(&mut searcher(), MOST_HITS, |searcher, gathers| {
            searcher.search_slice(&self.matcher, text.as_bytes(), gathers)
        })
    }

    fn gathered(
        &self,
        searcher: &mut Searcher,
        room: usize,
        search: impl FnOnce(&mut Searcher, &mut Gathers<'_>) -> io::Result<()>,
    ) -> Vec<Hit> {
        let mut gathers = Gathers {
            matcher: &self.matcher,
            hits: Vec::new(),
            room,
        };
        match search(searcher, &mut gathers) {
            Ok(()) => gathers.hits,
            Err(_) => Vec::new(),
        }
    }

    pub fn run(
        &self,
        over: &Overlay,
        is_private: fn(&Path) -> bool,
        stop: &AtomicBool,
        on_found: impl Fn(InFile) + Sync,
    ) -> Tally {
        let (files, hits) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let mut walk = walk(&self.root, self.ask.with_ignored);
        walk.overrides(self.files.clone());
        walk.build_parallel().run(|| {
            let mut searcher = searcher();
            let (files, hits, on_found) = (&files, &hits, &on_found);
            Box::new(move |entry| {
                let known = hits.load(Ordering::Relaxed);
                if stop.load(Ordering::Relaxed) || known >= MOST_HITS {
                    return WalkState::Quit;
                }
                let Some(entry) = entry.ok() else {
                    return WalkState::Continue;
                };
                let Some(path) = file_in(&self.root, &entry) else {
                    return WalkState::Continue;
                };
                if is_private(entry.path()) {
                    return WalkState::Continue;
                }
                let room = MOST_HITS - known;
                let found = match over.get(entry.path()) {
                    Some(text) => self.gathered(&mut searcher, room, |searcher, gathers| {
                        searcher.search_slice(&self.matcher, text.as_bytes(), gathers)
                    }),
                    None if is_too_large(entry.path()) => Vec::new(),
                    None => self.gathered(&mut searcher, room, |searcher, gathers| {
                        searcher.search_path(&self.matcher, entry.path(), gathers)
                    }),
                };
                if !found.is_empty() {
                    let count: usize = found.iter().map(|hit| hit.places.len()).sum();
                    files.fetch_add(1, Ordering::Relaxed);
                    hits.fetch_add(count, Ordering::Relaxed);
                    on_found(InFile { path, hits: found });
                }
                WalkState::Continue
            })
        });
        let hits = hits.into_inner();
        Tally {
            files: files.into_inner(),
            hits,
            is_cut: hits >= MOST_HITS,
        }
    }
}

fn searcher() -> Searcher {
    SearcherBuilder::new()
        .line_number(true)
        .binary_detection(BinaryDetection::quit(0))
        .build()
}

fn is_too_large(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|known| known.len() > LARGEST)
}
