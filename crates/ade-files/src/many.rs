use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::kept::Kept;
use crate::open::{Opened, open_after};
use crate::save::{Refused, Save, Saved, save};
use crate::stamp::Stamp;
use crate::taken::Taken;

#[derive(Clone, Debug)]
pub struct Planned {
    pub path: PathBuf,
    pub was: Opened,
    pub text: Arc<str>,
}

#[derive(Debug)]
pub struct Written {
    planned: Planned,
    stamp: Stamp,
    taken: Option<Taken>,
}

#[derive(Debug, Default)]
pub struct Many {
    pub written: Vec<Written>,
    pub left: Vec<PathBuf>,
    pub stopped: Option<Refused>,
}

fn puts(
    path: &Path,
    text: &str,
    was: &Opened,
    over: &Stamp,
    kept: &Kept,
) -> Result<Saved, Refused> {
    let ask = Save {
        path,
        text,
        form: &was.form,
        over,
        in_place: false,
    };
    save(&ask, kept)
}

fn is_as_it_was(planned: &Planned) -> bool {
    matches!(open_after(&planned.path, &planned.was.stamp), Ok(None))
}

pub fn write_all(planned: Vec<Planned>, kept: &Kept) -> Many {
    let (planned, changed): (Vec<_>, Vec<_>) = planned.into_iter().partition(is_as_it_was);
    let mut many = Many {
        left: changed.into_iter().map(|planned| planned.path).collect(),
        ..Many::default()
    };
    for planned in planned {
        let was = &planned.was;
        match puts(&planned.path, &planned.text, was, &was.stamp, kept) {
            Ok(Saved { stamp, taken }) => many.written.push(Written {
                planned,
                stamp,
                taken,
            }),
            Err(refused @ (Refused::NoSpace | Refused::Failed(_))) => {
                let written = std::mem::take(&mut many.written);
                many.left.extend(put_back(written, kept));
                many.stopped = Some(refused);
                break;
            }
            Err(Refused::Changed(_) | Refused::Gone | Refused::OnlyRead(_)) => {
                many.left.push(planned.path);
            }
        }
    }
    many
}

pub fn put_back(written: Vec<Written>, kept: &Kept) -> Vec<PathBuf> {
    let not_put = written.into_iter().rev().filter_map(|written| {
        let Planned { path, was, .. } = written.planned;
        let put = puts(&path, &was.text, &was, &written.stamp, kept);
        put.is_err().then_some(path)
    });
    not_put.collect()
}

impl Written {
    pub fn path(&self) -> &Path {
        &self.planned.path
    }
}

impl Many {
    pub fn gives_way_to_the_late(&mut self, kept: &Kept) -> Vec<PathBuf> {
        let mut given = Vec::new();
        self.written.retain_mut(|written| {
            let late = written.taken.take().and_then(|taken| taken.late().ok()?);
            let Some(late) = late.filter(|late| !late.text.is_empty()) else {
                return true;
            };
            let path = &written.planned.path;
            let is_put = puts(path, &late.text, &late, &written.stamp, kept).is_ok();
            if is_put {
                given.push(path.clone());
            }
            !is_put
        });
        given
    }
}
