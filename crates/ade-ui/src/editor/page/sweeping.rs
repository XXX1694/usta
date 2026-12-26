use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use ade_files::{Many, Opened, Planned, Refused, Spans, Taken};
use ade_words as say;
use gpui_kit::component::input::Rope;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Task, Window};

use super::{CodePage, by_hand};
use crate::editor::reasons::{Reason, Unsaved};
use crate::toasts::{self, Toast};

#[derive(Clone, Debug)]
pub enum Stood {
    Open(Rope),
    Closed(Box<Opened>),
}

#[derive(Clone, Debug)]
pub struct Sweep {
    pub path: PathBuf,
    pub places: usize,
    pub edits: Spans,
    pub stood: Stood,
}

#[derive(Debug)]
struct Turned {
    path: PathBuf,
    after: Rope,
    back: Spans,
    is_saved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::editor) enum Origin {
    Page(PathBuf),
    Hunt,
    Elsewhere,
}

#[derive(Debug)]
pub struct Swept {
    from: Origin,
    places: usize,
    files: usize,
    counts: Vec<(PathBuf, usize)>,
    turned: Vec<Turned>,
    written: Arc<Mutex<Many>>,
}

fn names(left: &[PathBuf]) -> String {
    let names = left.iter().map(|path| {
        let name = path.file_name().unwrap_or(path.as_os_str());
        name.to_string_lossy().into_owned()
    });
    names.collect::<Vec<_>>().join(", ")
}

pub(in crate::editor) fn says_what_was_left(left: &[PathBuf], window: &mut Window, cx: &mut App) {
    if !left.is_empty() {
        let words = say::code::left_as_it_is(left.len(), names(left));
        toasts::push(Toast::warning(words), window, cx);
    }
}

pub(in crate::editor) fn says_what_is_not_back(
    changed: &[PathBuf],
    window: &mut Window,
    cx: &mut App,
) {
    if !changed.is_empty() {
        let words = say::code::not_put_back(changed.len(), names(changed));
        toasts::push(Toast::error(words), window, cx);
    }
}

fn paths_of(many: &Many) -> Vec<PathBuf> {
    let written = many.written.iter();
    written.map(|written| written.path().to_owned()).collect()
}

fn planned(sweep: Sweep, was: Opened) -> Option<Planned> {
    let text = sweep.edits.apply(&was.text)?;
    Some(Planned {
        path: sweep.path,
        text: text.into(),
        was,
    })
}

impl Swept {
    pub(in crate::editor) fn is_of_the_hunt(&self) -> bool {
        self.from == Origin::Hunt
    }

    fn reason(&self) -> Reason {
        Reason::Swept {
            places: self.places,
            files: self.files,
        }
    }
}

impl CodePage {
    pub fn sweeps(
        &mut self,
        all: Vec<Sweep>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        let from = match self.path_in_front() {
            Some(path) => Origin::Page(path.to_owned()),
            None => Origin::Hunt,
        };
        self.sweeps_from(from, all, window, cx)
    }

    pub(in crate::editor) fn sweeps_from(
        &mut self,
        from: Origin,
        all: Vec<Sweep>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        let counts: Vec<(PathBuf, usize)> = all
            .iter()
            .map(|sweep| (sweep.path.clone(), sweep.places))
            .collect();
        let (mut turned, mut left, mut closed) = (Vec::new(), Vec::new(), Vec::new());
        for sweep in all {
            match &sweep.stood {
                Stood::Open(was) => {
                    let document = self.document(&sweep.path);
                    let is_saved = document.is_some_and(|it| !it.read(cx).is_edited());
                    let done = self.turns(&sweep.path, was, &sweep.edits, is_saved, window, cx);
                    match done {
                        Some(done) => turned.push(done),
                        None => left.push(sweep.path),
                    }
                }
                Stood::Closed(was) => {
                    let (was, path) = (Opened::clone(was), sweep.path.clone());
                    match planned(sweep, was) {
                        Some(planned) => closed.push(planned),
                        None => left.push(path),
                    }
                }
            }
        }
        let disk = Arc::clone(&self.disk);
        let written = cx.background_spawn(async move { disk.writes_many(closed) });
        cx.spawn_in(window, async move |page, cx| {
            let mut many = written.await;
            let (stopped, not_back) = (many.stopped.take(), many.not_back.clone());
            left.extend(many.left.iter().cloned());
            let is_whole = stopped.is_none() && left.is_empty();
            let told = cx.update(|window, cx| {
                page.update(cx, |page, cx| {
                    by_hand::are_saved(paths_of(&many), cx);
                    let is_left = |path: &PathBuf| left.contains(path);
                    let done = counts.iter().filter(|(path, _)| !is_left(path));
                    let swept = Swept {
                        from,
                        places: done.clone().map(|(_, places)| places).sum(),
                        files: done.count(),
                        counts,
                        turned,
                        written: Arc::new(Mutex::new(many)),
                    };
                    says_what_was_left(&left, window, cx);
                    match stopped {
                        Some(stopped) => {
                            page.has_stopped(&stopped, (swept, &not_back), window, cx);
                        }
                        None => page.has_swept(swept, window, cx),
                    }
                })
                .is_ok()
            });
            is_whole && told.unwrap_or(false)
        })
    }

    fn turns(
        &mut self,
        path: &Path,
        was: &Rope,
        edits: &Spans,
        is_saved: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Turned> {
        let document = self.document(path)?.clone();
        let read = document.read(cx);
        if read.field()?.read(cx).text() != was || read.is_only_read() {
            return None;
        }
        document.update(cx, |document, cx| {
            document.replaces(edits, window, cx);
            if is_saved {
                document.save(window, cx);
            }
        });
        Some(Turned {
            path: path.to_owned(),
            after: document.read(cx).field()?.read(cx).text().clone(),
            back: edits.back(|place| was.slice(place).to_string()),
            is_saved,
        })
    }

    fn has_stopped(
        &mut self,
        stopped: &Refused,
        (mut swept, not_back): (Swept, &[PathBuf]),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let error = stopped;
        tracing::warn!(%error, "a change of many files stopped");
        self.turns_back(std::mem::take(&mut swept.turned), window, cx);
        let why = match stopped {
            Refused::NoSpace => Unsaved::DiskFull,
            _ => Unsaved::WriteFailed,
        };
        toasts::push(Toast::error(why.words()), window, cx);
        says_what_is_not_back(not_back, window, cx);
        self.can_still_be_undone(swept);
        cx.notify();
    }

    fn can_still_be_undone(&mut self, mut swept: Swept) {
        let many = swept.written.lock().unwrap_or_else(PoisonError::into_inner);
        let still = |path: &PathBuf| many.written.iter().any(|it| it.path() == path);
        let places = swept.counts.iter().filter(|(path, _)| still(path));
        let (files, places) = (many.written.len(), places.map(|(_, places)| places).sum());
        drop(many);
        (swept.files, swept.places) = (files, places);
        self.swept = (files > 0).then_some(swept);
    }

    fn has_swept(&mut self, swept: Swept, window: &mut Window, cx: &mut Context<Self>) {
        let (disk, written) = (Arc::clone(&self.disk), Arc::clone(&swept.written));
        if swept.from == Origin::Elsewhere && swept.files > 0 {
            let page = cx.weak_entity();
            let told = Toast::info(say::code::a_line_is_changed()).on_click(move |window, cx| {
                page.update(cx, |page, cx| page.sweeps_back(window, cx))
                    .ok();
            });
            toasts::push(told, window, cx);
        }
        self.swept = (swept.files > 0).then_some(swept);
        self.hunts_again(cx);
        cx.notify();
        cx.spawn_in(window, async move |page, cx| {
            cx.background_executor()
                .timer(Taken::LOOK_AGAIN_AFTER)
                .await;
            let looked = Arc::clone(&written);
            let given = cx.background_spawn(async move { disk.gives_way(&looked) });
            let given = given.await;
            cx.update(|window, cx| {
                says_what_was_left(&given, window, cx);
                page.update(cx, |page, cx| {
                    let swept = page.swept.as_mut();
                    if let Some(swept) = swept.filter(|it| Arc::ptr_eq(&it.written, &written)) {
                        swept.files = swept.files.saturating_sub(given.len());
                    }
                    cx.notify();
                })
                .ok();
            })
            .ok();
        })
        .detach();
    }

    fn turns_back(
        &mut self,
        turned: Vec<Turned>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Turned> {
        let mut not_open = Vec::new();
        for turned in turned.into_iter().rev() {
            let (path, after) = (&turned.path, &turned.after);
            let back = self.turns(path, after, &turned.back, turned.is_saved, window, cx);
            if back.is_none() {
                not_open.push(turned);
            }
        }
        not_open
    }

    pub(in crate::editor) fn reminds_of_the_swap(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let of_the_hunt = self.swept.as_ref().filter(|swept| swept.is_of_the_hunt());
        let Some(files) = of_the_hunt.map(|swept| swept.files) else {
            return;
        };
        let page = cx.weak_entity();
        let told = Toast::info(say::code::changed_in_files(files)).on_click(move |window, cx| {
            page.update(cx, |page, cx| page.sweeps_back(window, cx))
                .ok();
        });
        toasts::push(told, window, cx);
    }

    pub fn sweeps_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut swept) = self.swept.take() else {
            return;
        };
        cx.notify();
        let not_open = self.turns_back(std::mem::take(&mut swept.turned), window, cx);
        let (is_open, shut): (Vec<_>, Vec<_>) = not_open
            .into_iter()
            .partition(|turned| self.document(&turned.path).is_some());
        let mut left: Vec<PathBuf> = is_open.into_iter().map(|turned| turned.path).collect();
        let (disk, written) = (Arc::clone(&self.disk), Arc::clone(&swept.written));
        let put = cx.background_spawn(async move {
            let (mut left, mut stuck) = disk.puts_many_back(&written);
            let shut = shut.into_iter().filter_map(|turned| {
                let was = disk.read_afresh(&turned.path);
                let was = was.filter(|was| turned.after == *was.text);
                let before = was.as_ref().and_then(|was| turned.back.apply(&was.text));
                let (Some(was), Some(before)) = (was, before) else {
                    left.push(turned.path);
                    return None;
                };
                Some(Planned {
                    text: before.into(),
                    path: turned.path,
                    was,
                })
            });
            let shut: Vec<Planned> = shut.collect();
            let names: Vec<PathBuf> = shut.iter().map(|it| it.path.clone()).collect();
            let put = disk.writes_many(shut);
            match put.stopped {
                Some(_) => stuck.extend(names),
                None => left.extend(put.left),
            }
            (left, stuck)
        });
        cx.spawn_in(window, async move |page, cx| {
            let (others, stuck) = put.await;
            left.extend(others);
            cx.update(|window, cx| {
                says_what_was_left(&left, window, cx);
                says_what_is_not_back(&stuck, window, cx);
                page.update(cx, |page, cx| {
                    if !stuck.is_empty() {
                        page.can_still_be_undone(swept);
                    }
                    page.hunts_again(cx);
                })
                .ok();
            })
            .ok();
        })
        .detach();
    }

    pub fn forgets_the_sweep(&mut self, cx: &mut Context<Self>) {
        self.swept = None;
        cx.notify();
    }

    pub fn reason_of_the_sweep(&self, path: &Path) -> Option<Reason> {
        let swept = self.swept.as_ref()?;
        let is_here = matches!(&swept.from, Origin::Page(from) if from == path);
        is_here.then(|| swept.reason())
    }

    pub fn reason_of_the_swap(&self) -> Option<Reason> {
        let swept = self.swept.as_ref()?;
        swept.is_of_the_hunt().then(|| swept.reason())
    }
}
