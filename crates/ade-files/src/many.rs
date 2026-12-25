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
    pub not_back: Vec<PathBuf>,
    pub stopped: Option<Refused>,
}

#[derive(Debug, Default)]
pub struct Back {
    pub left: Vec<PathBuf>,
    pub stuck: Vec<Written>,
}

type Put<'a> = &'a dyn Fn(&Path, &str, &Opened, &Stamp) -> Result<Saved, Refused>;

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
    written_by(planned, &|path, text, was, over| {
        puts(path, text, was, over, kept)
    })
}

fn written_by(planned: Vec<Planned>, put: Put<'_>) -> Many {
    let (planned, changed): (Vec<_>, Vec<_>) = planned.into_iter().partition(is_as_it_was);
    let mut many = Many {
        left: changed.into_iter().map(|planned| planned.path).collect(),
        ..Many::default()
    };
    for planned in planned {
        let was = &planned.was;
        match put(&planned.path, &planned.text, was, &was.stamp) {
            Ok(Saved { stamp, taken }) => many.written.push(Written {
                planned,
                stamp,
                taken,
            }),
            Err(refused @ (Refused::NoSpace | Refused::Failed(_))) => {
                let back = back_by(std::mem::take(&mut many.written), put);
                let stuck = back.stuck.iter().map(|written| written.path().to_owned());
                many.not_back = stuck.chain(back.left).collect();
                many.written = back.stuck;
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

pub fn put_back(written: Vec<Written>, kept: &Kept) -> Back {
    back_by(written, &|path, text, was, over| {
        puts(path, text, was, over, kept)
    })
}

fn back_by(written: Vec<Written>, put: Put<'_>) -> Back {
    let mut back = Back::default();
    for written in written.into_iter().rev() {
        let Planned { path, was, .. } = &written.planned;
        match put(path, &was.text, was, &written.stamp) {
            Ok(_) => {}
            Err(Refused::NoSpace | Refused::Failed(_)) => back.stuck.push(written),
            Err(Refused::Changed(_) | Refused::Gone | Refused::OnlyRead(_)) => {
                back.left.push(path.clone());
            }
        }
    }
    back.stuck.reverse();
    back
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs;

    use super::*;
    use crate::open::{Found, open};

    fn planned(path: &Path) -> Planned {
        let Ok(Found::Text(was)) = open(path) else {
            panic!("it is a text");
        };
        Planned {
            path: path.to_owned(),
            text: was.text.replace("old", "new").into(),
            was,
        }
    }

    #[test]
    fn a_full_disk_stops_everything_and_nothing_false_is_told() {
        let room = tempfile::tempdir().unwrap();
        let kept = Kept::new(room.path().join("kept"), |_| false);
        let files = ["one", "two", "three"].map(|name| {
            let path = room.path().join(name);
            fs::write(&path, format!("{name} old\n")).unwrap();
            path
        });
        let text = |at: usize| fs::read_to_string(&files[at]).unwrap();
        let (puts_left, is_full) = (Cell::new(2_usize), Cell::new(true));
        let put = |path: &Path, text: &str, was: &Opened, over: &Stamp| {
            let is_out_of_room = puts_left.get() == 0 && is_full.get();
            puts_left.set(puts_left.get().saturating_sub(1));
            match is_out_of_room {
                true => Err(Refused::NoSpace),
                false => puts(path, text, was, over, &kept),
            }
        };
        let all = files.iter().map(|path| planned(path));
        let mut many = written_by(all.collect(), &put);
        assert!(matches!(many.stopped, Some(Refused::NoSpace)));
        assert!(many.left.is_empty(), "the third was never touched");
        assert_eq!(many.not_back, files[..2], "they hold the new text");
        assert_eq!((text(0), text(1)), ("one new\n".into(), "two new\n".into()));

        let still = back_by(std::mem::take(&mut many.written), &put);
        assert_eq!(still.stuck.len(), 2, "it can be asked again");
        is_full.set(false);
        let back = back_by(still.stuck, &put);
        assert!(back.stuck.is_empty() && back.left.is_empty());
        assert_eq!((text(0), text(1)), ("one old\n".into(), "two old\n".into()));
    }
}
