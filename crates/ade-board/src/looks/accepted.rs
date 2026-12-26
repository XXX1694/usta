use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use image::RgbImage;
use serde::{Deserialize, Serialize};

use super::{Look, Rect, changed};
use crate::shelf::file_name;
use crate::state::{LaneState, RunState};

const DATA: &str = "looks.json";
const MOST_BRANCHES: usize = 8;
const LARGEST: u64 = 64 * 1024 * 1024;
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    step: String,
    nth: usize,
    run: String,
    by: String,
    look: Look,
}

impl Kept {
    fn is_of(&self, step: &str, nth: usize) -> bool {
        self.step == step && self.nth == nth
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stands {
    First,
    NotAlike,
    Same,
    Changed(Vec<Rect>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    pub lane: usize,
    pub step: usize,
    pub before: Option<Look>,
    pub after: Look,
    pub stands: Stands,
}

struct Shelf {
    folder: PathBuf,
}

fn nth(run: &RunState, step: usize) -> usize {
    let words = run.steps.get(step);
    let earlier = run.steps.iter().take(step);
    earlier.filter(|known| Some(*known) == words).count()
}

impl Shelf {
    fn of(accepted: &Path, run: &RunState, lane: &LaneState) -> Self {
        let device = file_name(&format!("{} {}", lane.platform, lane.name));
        Self {
            folder: accepted.join(file_name(&run.scenario)).join(device),
        }
    }

    fn all(&self) -> Vec<Kept> {
        let text = fs::read_to_string(self.folder.join(DATA)).unwrap_or_default();
        let mut kept: Vec<Kept> = serde_json::from_str(&text).unwrap_or_default();
        for known in &mut kept {
            let name = known.look.file.file_name().unwrap_or_default();
            known.look.file = self.folder.join(name);
        }
        kept
    }

    fn put(&self, run: &RunState, step: usize, look: &Look, by: &str) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let (words, nth) = (run.steps[step].clone(), nth(run, step));
        let file = format!("{}-{nth}-{}.png", file_name(&words), file_name(&run.id));
        fs::copy(&look.file, self.folder.join(&file))?;
        let mut kept = self.all();
        let is_mine = |it: &mut Kept| it.is_of(&words, nth) && it.by == by;
        let mut gone: Vec<Kept> = kept.extract_if(.., is_mine).collect();
        let others = kept.iter().filter(|it| it.is_of(&words, nth)).count();
        let mut too_many = (others + 1).saturating_sub(MOST_BRANCHES);
        gone.extend(kept.extract_if(.., |it| {
            let goes = too_many > 0 && it.is_of(&words, nth);
            too_many -= usize::from(goes);
            goes
        }));
        kept.push(Kept {
            step: words,
            nth,
            run: run.id.clone(),
            by: by.to_owned(),
            look: Look {
                file: PathBuf::from(&file),
                ..look.clone()
            },
        });
        let mut fresh = tempfile::NamedTempFile::new_in(&self.folder)?;
        fresh.write_all(&serde_json::to_vec_pretty(&kept)?)?;
        fresh.persist(self.folder.join(DATA))?;
        let is_shown_still = |old: &Kept| {
            let mut names = kept.iter().map(|it| it.look.file.file_name());
            names.any(|name| name == old.look.file.file_name())
        };
        for old in gone.into_iter().filter(|old| !is_shown_still(old)) {
            let _ = fs::remove_file(old.look.file);
        }
        Ok(())
    }
}

fn accepted_on<'a>(kept: &'a [Kept], step: &str, nth: usize, by: &str) -> Option<&'a Kept> {
    let mut newest = kept.iter().rev().filter(|it| it.is_of(step, nth));
    let first = newest.next()?;
    let mine = std::iter::once(first).chain(newest).find(|it| it.by == by);
    mine.or(Some(first))
}

fn read(file: &Path) -> Option<RgbImage> {
    let size = fs::metadata(file).ok()?.len();
    let picture = (size <= LARGEST).then(|| image::open(file));
    Some(picture?.ok()?.into_rgb8())
}

fn compared(before: Option<&Look>, after: &Look) -> Stands {
    let Some(before) = before else {
        return Stands::First;
    };
    if before.size != after.size || before.mood != after.mood {
        return Stands::NotAlike;
    }
    let Some((one, other)) = read(&before.file).zip(read(&after.file)) else {
        return Stands::First;
    };
    let apart: Vec<Rect> = before.moves.iter().chain(&after.moves).copied().collect();
    match changed(&one, &other, &apart) {
        places if places.is_empty() => Stands::Same,
        places => Stands::Changed(places),
    }
}

pub fn pairs(run: &RunState, accepted: &Path, by: &str) -> Vec<Pair> {
    let mut pairs = Vec::new();
    for (at, lane) in run.lanes.iter().enumerate() {
        let kept = Shelf::of(accepted, run, lane).all();
        for (step, state) in lane.steps.iter().enumerate() {
            let Some(after) = state.look.clone().filter(|look| look.file.is_file()) else {
                continue;
            };
            let words = run.steps.get(step);
            let known = words
                .and_then(|words| accepted_on(&kept, words, nth(run, step), by))
                .map(|known| known.look.clone());
            let stands = compared(known.as_ref(), &after);
            pairs.push(Pair {
                lane: at,
                step,
                before: known.filter(|_| stands != Stands::First),
                after,
                stands,
            });
        }
    }
    pairs
}

pub fn accept(run: &RunState, pair: &Pair, accepted: &Path, by: &str) -> io::Result<()> {
    let lane = run
        .lanes
        .get(pair.lane)
        .filter(|_| pair.step < run.steps.len());
    let lane = lane.ok_or_else(|| io::Error::other("the run has no such lane"))?;
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    Shelf::of(accepted, run, lane).put(run, pair.step, &pair.after, by)
}
