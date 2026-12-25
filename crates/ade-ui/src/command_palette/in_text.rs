use std::mem;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use ade_files::search::{Ask, InFile, Overlay, Search};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Task};

use super::Palette;
use super::found::nothing_row;
use super::rows::Row;
use super::stop::Stop;
use crate::editor;
use crate::editor::page::known;
use crate::tokens::motion;

const LEAST_LETTERS: usize = 2;
const MOST_LINES: usize = 200;
const SLOW_AFTER: usize = 4;

#[derive(Default)]
pub(super) struct InText {
    words: String,
    rows: Vec<Rc<Row>>,
    is_old: bool,
    is_asked: bool,
    is_cut: bool,
    looks: usize,
    stop: Stop,
    _asking: Option<Task<()>>,
}

impl InText {
    pub(super) fn is_behind(&self) -> bool {
        self.is_asked && (self.is_old || self.rows.is_empty())
    }

    pub(super) fn rows(&self) -> Vec<Rc<Row>> {
        let is_nothing = !self.words.is_empty() && !self.is_asked && self.rows.is_empty();
        match is_nothing {
            true => vec![Rc::new(nothing_row(&self.words))],
            false => self.rows.clone(),
        }
    }

    pub(super) fn note(&self) -> Option<String> {
        if self.is_asked && self.looks >= SLOW_AFTER {
            return Some(say::commands::searching().to_owned());
        }
        self.is_cut
            .then(|| say::commands::first_are_shown(MOST_LINES))
    }
}

impl Palette {
    pub(super) fn seeks_in_the_text(&mut self, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        let words = finder.asked.words.clone();
        if words == finder.in_text.words {
            return self.seek(cx);
        }
        let before = mem::take(&mut finder.in_text);
        if words.chars().count() < LEAST_LETTERS {
            return self.seek(cx);
        }
        finder.in_text = InText {
            words: words.clone(),
            rows: before.rows,
            is_old: true,
            is_asked: true,
            ..InText::default()
        };
        let stop = finder.in_text.stop.flag();
        let root = finder.look.root.clone();
        let unsaved = known::unsaved_texts(cx);
        finder.in_text._asking = Some(cx.spawn(async move |this, cx| {
            let clock = cx.background_executor().clone();
            clock.timer(motion::FAST).await;
            let heap: Arc<Mutex<Vec<InFile>>> = Arc::default();
            let puts = Arc::clone(&heap);
            let mut search = cx.background_spawn(async move {
                let texts = unsaved.into_iter();
                let over: Overlay = texts
                    .map(|(path, text)| (path, text.to_string().into()))
                    .collect();
                let ask = Ask {
                    words,
                    ..Ask::default()
                };
                if let Ok(search) = Search::new(&root, &ask) {
                    search.run(&over, editor::is_private, &stop, |file| {
                        if let Ok(mut heap) = puts.lock() {
                            heap.push(file);
                        }
                    });
                }
            });
            loop {
                let is_over = tokio::select! {
                    biased;
                    () = &mut search => true,
                    () = clock.timer(motion::STEP) => false,
                };
                let met = heap.lock().map(|mut heap| mem::take(&mut *heap));
                let met = met.unwrap_or_default();
                let is_here = this.update(cx, |this, cx| this.met_in_the_text(met, is_over, cx));
                if is_over || is_here.is_err() {
                    return;
                }
            }
        }));
        self.seek(cx);
    }

    fn met_in_the_text(&mut self, mut met: Vec<InFile>, is_over: bool, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        let (look, found) = (&finder.look, &mut finder.in_text);
        let was_slow = found.note().is_some();
        found.looks += 1;
        found.is_asked = !is_over;
        let is_news = is_over || !met.is_empty();
        if is_news && mem::take(&mut found.is_old) {
            found.rows.clear();
        }
        met.sort_by(|one, other| one.path.cmp(&other.path));
        for file in met {
            for hit in file.hits {
                if found.rows.len() == MOST_LINES {
                    found.is_cut = true;
                    found.stop.now();
                    break;
                }
                found.rows.push(Rc::new(look.line_row(&file.path, hit)));
            }
        }
        if is_news || was_slow != found.note().is_some() {
            self.seek(cx);
        }
        self.goes_if_it_was_told(cx);
    }
}
