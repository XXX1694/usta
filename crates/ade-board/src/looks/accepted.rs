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
const LARGEST: u64 = 64 * 1024 * 1024;
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    step: String,
    nth: usize,
    run: String,
    look: Look,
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

    fn put(&self, run: &RunState, step: usize, look: &Look) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let (words, nth) = (run.steps[step].clone(), nth(run, step));
        let file = format!("{}-{nth}-{}.png", file_name(&words), file_name(&run.id));
        fs::copy(&look.file, self.folder.join(&file))?;
        let mut kept = self.all();
        let old = kept.iter().position(|it| it.step == words && it.nth == nth);
        let old = old.map(|at| kept.remove(at));
        kept.push(Kept {
            step: words,
            nth,
            run: run.id.clone(),
            look: Look {
                file: PathBuf::from(&file),
                ..look.clone()
            },
        });
        let mut fresh = tempfile::NamedTempFile::new_in(&self.folder)?;
        fresh.write_all(&serde_json::to_vec_pretty(&kept)?)?;
        fresh.persist(self.folder.join(DATA))?;
        if let Some(old) = old.filter(|old| old.look.file.file_name() != Some(file.as_ref())) {
            let _ = fs::remove_file(old.look.file);
        }
        Ok(())
    }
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

pub fn pairs(run: &RunState, accepted: &Path) -> Vec<Pair> {
    let mut pairs = Vec::new();
    for (at, lane) in run.lanes.iter().enumerate() {
        let kept = Shelf::of(accepted, run, lane).all();
        for (step, state) in lane.steps.iter().enumerate() {
            let Some(after) = state.look.clone().filter(|look| look.file.is_file()) else {
                continue;
            };
            let words = run.steps.get(step);
            let known = kept
                .iter()
                .find(|it| Some(&it.step) == words && it.nth == nth(run, step))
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

pub fn accept(run: &RunState, pair: &Pair, accepted: &Path) -> io::Result<()> {
    let lane = run
        .lanes
        .get(pair.lane)
        .filter(|_| pair.step < run.steps.len());
    let lane = lane.ok_or_else(|| io::Error::other("the run has no such lane"))?;
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    Shelf::of(accepted, run, lane).put(run, pair.step, &pair.after)
}
