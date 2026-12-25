use std::ops::RangeInclusive;
use std::sync::Arc;

use ade_services::{Line, Log, Page, Part};
use gpui_kit::prelude::*;
use gpui_kit::{Context, FollowMode, ListAlignment, ListState, Task};
use tokio::sync::mpsc::unbounded_channel;

use super::errors::Errors;
use super::{Key, ServicesView};
use crate::text_size;
use crate::theme::layout;
use crate::tokens::services;

pub(super) struct OpenLog {
    pub(super) key: Key,
    pub(super) name: String,
    pub(super) project: String,
    pub(super) page: Arc<Page>,
    pub(super) lines: Vec<Line>,
    pub(super) rows: ListState,
    pub(super) only_faults: bool,
    pub(super) errors: Option<Errors>,
    pub(super) is_silent: bool,
    pub(super) unseen: usize,
    was_up: bool,
    chosen: Option<(u64, u64)>,
    is_choosing: bool,
    reads: Option<Task<()>>,
}

fn is_shown(line: &Line, only_faults: bool) -> bool {
    !only_faults || line.part != Part::Plain
}

impl OpenLog {
    pub(super) fn new(key: Key, name: &str, project: &str, rows: ListState) -> Self {
        rows.set_follow_mode(FollowMode::Tail);
        Self {
            key,
            name: name.to_owned(),
            project: project.to_owned(),
            page: Arc::default(),
            lines: Vec::new(),
            rows,
            only_faults: false,
            errors: None,
            is_silent: false,
            unseen: 0,
            was_up: false,
            chosen: None,
            is_choosing: false,
            reads: None,
        }
    }

    pub(super) fn begins_anew(&mut self) {
        self.page = Arc::default();
        self.lines.clear();
        self.rows.reset(0);
        self.is_silent = false;
        self.chosen = None;
        self.follows_its_end();
    }

    pub(super) fn takes(&mut self, page: Arc<Page>) {
        let shown = page.lines.iter();
        let fresh: Vec<Line> = shown
            .filter(|line| is_shown(line, self.only_faults))
            .cloned()
            .collect();
        let first = fresh.first().map_or(u64::MAX, |line| line.number);
        let last = self.lines.last().map(|line| line.number);
        let gone = self.lines.iter().take_while(|line| line.number < first);
        let gone = gone.count();
        let is_new = |line: &&Line| last.is_none_or(|last| line.number > last);
        let added = fresh.iter().rev().take_while(is_new).count();
        self.rows.splice(0..gone, 0);
        let kept = self.rows.item_count();
        self.rows.splice(kept..kept, added);
        if self.rows.item_count() != fresh.len() {
            self.rows.reset(fresh.len());
        }
        self.unseen = match self.rows.is_following_tail() {
            true => 0,
            false => self.unseen + added,
        };
        self.lines = fresh;
        self.page = page;
    }

    pub(super) fn follows_its_end(&mut self) {
        self.unseen = 0;
        self.rows.set_follow_mode(FollowMode::Tail);
        self.rows.scroll_to_end();
    }

    pub(super) fn shows_only_faults(&mut self, only_faults: bool) {
        self.only_faults = only_faults;
        self.chosen = None;
        self.lines.clear();
        self.rows.reset(0);
        self.takes(Arc::clone(&self.page));
        self.follows_its_end();
    }

    pub(super) fn is_chosen(&self, number: u64) -> bool {
        self.chosen().is_some_and(|chosen| chosen.contains(&number))
    }

    fn chosen(&self) -> Option<RangeInclusive<u64>> {
        let (from, to) = self.chosen?;
        Some(from.min(to)..=from.max(to))
    }

    pub(super) fn choose_from(&mut self, number: u64, goes_on: bool) {
        self.is_choosing = true;
        self.chosen = match self.chosen {
            Some((from, _)) if goes_on => Some((from, number)),
            Some((from, to)) if from == to && from == number => None,
            _ => Some((number, number)),
        };
    }

    pub(super) fn choose_to(&mut self, number: u64) -> bool {
        match self.chosen {
            Some((from, to)) if self.is_choosing && to != number => {
                self.chosen = Some((from, number));
                true
            }
            _ => false,
        }
    }

    pub(super) fn ends_choosing(&mut self) {
        self.is_choosing = false;
    }

    pub(super) fn has_a_choice(&self) -> bool {
        self.chosen.is_some()
    }

    pub(super) fn given(&self) -> &[Line] {
        let (from, to) = match self.chosen() {
            Some(chosen) => {
                let before = |line: &Line| line.number < *chosen.start();
                let within = |line: &Line| line.number <= *chosen.end();
                (
                    self.lines.partition_point(before),
                    self.lines.partition_point(within),
                )
            }
            None => (0, self.lines.len()),
        };
        &self.lines[from.max(to.saturating_sub(services::MOST_GIVEN))..to]
    }
}

impl ServicesView {
    pub fn page(&self) -> Option<Arc<Page>> {
        self.log.as_ref().map(|log| Arc::clone(&log.page))
    }

    pub(super) fn turn_the_log(&mut self, key: Key, cx: &mut Context<Self>) {
        self.walk.stand(key);
        if self.log.as_ref().is_some_and(|log| log.key == key) {
            self.log = None;
        } else {
            self.open_the_log(key, cx);
        }
        cx.notify();
    }

    pub fn open_the_log_of(&mut self, name: &str, cx: &mut Context<Self>) {
        let services = self.services();
        let service = services.iter().find(|service| service.name == name);
        let key = service.map_or_else(|| Key::of_a_source(name), Key::of);
        if self.service(key).is_some() || self.is_far(key, cx) {
            self.open_the_log(key, cx);
            cx.notify();
        }
    }

    pub(super) fn close_the_log(&mut self, cx: &mut Context<Self>) -> bool {
        let was_open = self.log.take().is_some();
        if was_open {
            cx.notify();
        }
        was_open
    }

    fn open_the_log(&mut self, key: Key, cx: &mut Context<Self>) {
        if self.is_far(key, cx) {
            return self.open_a_far_log(key, cx);
        }
        let service = self.service(key).filter(|service| service.is_made);
        let Some(service) = service.cloned() else {
            self.log = None;
            return;
        };
        let project = service.project.unwrap_or_default();
        let mut log = OpenLog::new(key, &service.name, &project, self.rows.clone());
        log.was_up = service.condition.is_up();
        self.log = Some(log);
        self.read_the_log(cx);
    }

    pub(super) fn rows_of_a_log(cx: &mut Context<Self>) -> ListState {
        let rows = ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW);
        text_size::keeps_its_rows_whole(&rows, cx);
        let view = cx.weak_entity();
        rows.set_scroll_handler(move |event, _, cx| {
            let is_at_the_end = event.is_following_tail;
            let _ = view.update(cx, |view, cx| view.scrolled(is_at_the_end, cx));
        });
        rows
    }

    fn scrolled(&mut self, is_at_the_end: bool, cx: &mut Context<Self>) {
        let log = self.log.as_mut().filter(|log| log.unseen > 0);
        if let Some(log) = log.filter(|_| is_at_the_end) {
            log.unseen = 0;
            cx.notify();
        }
    }

    fn read_the_log(&mut self, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let (Some(log), Some(of)) = (self.log.as_mut(), self.of) else {
            return;
        };
        log.begins_anew();
        if let Some(page) = cockpit.pretended_log(of, &log.name) {
            log.takes(page);
            return;
        }
        let Some(finds) = cockpit.docker(cx) else {
            return;
        };
        let (project, name) = (log.project.clone(), log.name.clone());
        let (pokes, mut poked) = unbounded_channel();
        let starting = cx.background_spawn(async move {
            let tells = move || {
                let _ = pokes.send(());
            };
            let docker = finds()?;
            Log::of_a_service(&docker, &project, &name, services::LOG_BEAT, tells)
                .map_err(|_| tracing::warn!("a log could not be read"))
                .ok()
        });
        log.reads = Some(cx.spawn(async move |this, cx| {
            let Some(log) = starting.await.map(Arc::new) else {
                let _ = this.update(cx, |this, cx| this.the_log_is_silent(cx));
                return;
            };
            while poked.recv().await.is_some() {
                while poked.try_recv().is_ok() {}
                let read = Arc::clone(&log);
                let page = cx.background_spawn(async move { Arc::new(read.page()) });
                let page = page.await;
                if this
                    .update(cx, |this, cx| this.turn_a_page(page, cx))
                    .is_err()
                {
                    return;
                }
            }
        }));
    }

    fn the_log_is_silent(&mut self, cx: &mut Context<Self>) {
        if let Some(log) = self.log.as_mut() {
            log.is_silent = true;
            cx.notify();
        }
    }

    fn turn_a_page(&mut self, page: Arc<Page>, cx: &mut Context<Self>) {
        if let Some(log) = self.log.as_mut() {
            log.takes(page);
            cx.notify();
        }
    }

    pub(super) fn follow_the_log(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.reopens.take() {
            return self.open_the_log(key, cx);
        }
        let Some(log) = self.log.as_ref().filter(|log| log.errors.is_none()) else {
            return;
        };
        let service = self.service(log.key).filter(|service| service.is_made);
        let Some(is_up) = service.map(|service| service.condition.is_up()) else {
            self.log = None;
            return;
        };
        let begins_again = is_up && (log.page.is_over || !log.was_up);
        if let Some(log) = self.log.as_mut() {
            log.was_up = is_up;
        }
        if begins_again {
            self.read_the_log(cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    fn line(number: u64) -> Line {
        Line {
            number,
            text: format!("line {number}").into(),
            part: match number % 10 {
                3 => Part::Fault,
                4 => Part::Trace,
                _ => Part::Plain,
            },
        }
    }

    fn page(from: u64, to: u64) -> Arc<Page> {
        Arc::new(Page {
            lines: (from..to).map(line).collect(),
            ..Page::default()
        })
    }

    fn log() -> OpenLog {
        let rows = ListState::new(0, ListAlignment::Top, px(10.));
        OpenLog::new(Key(1), "api", "harbor", rows)
    }

    fn numbers(lines: &[Line]) -> Vec<u64> {
        lines.iter().map(|line| line.number).collect()
    }

    #[test]
    fn a_page_moves_only_what_came_and_what_went() {
        let mut log = log();
        for (from, to) in [(0, 5), (0, 9), (4, 14), (40, 45), (0, 3)] {
            log.takes(page(from, to));
            assert_eq!(numbers(&log.lines), (from..to).collect::<Vec<_>>());
            assert_eq!(log.rows.item_count(), log.lines.len());
        }
    }

    #[test]
    fn errors_alone_keep_their_traces() {
        let mut log = log();
        log.takes(page(0, 20));
        log.shows_only_faults(true);
        assert_eq!(numbers(&log.lines), [3, 4, 13, 14]);
        log.takes(page(4, 24));
        assert_eq!(numbers(&log.lines), [4, 13, 14, 23]);
        assert_eq!(log.rows.item_count(), 4);
        log.shows_only_faults(false);
        assert_eq!(log.rows.item_count(), 20);
    }

    #[test]
    fn a_press_a_drag_and_shift_choose_lines() {
        let mut log = log();
        log.takes(page(0, 100));
        let chosen = |log: &OpenLog| {
            let lines = log.lines.iter().map(|line| line.number);
            lines
                .filter(|line| log.is_chosen(*line))
                .collect::<Vec<_>>()
        };
        log.choose_from(20, false);
        assert!(log.choose_to(17));
        log.ends_choosing();
        assert!(!log.choose_to(90), "the button is up");
        assert_eq!(chosen(&log), [17, 18, 19, 20]);
        log.choose_from(22, true);
        assert_eq!(chosen(&log), [20, 21, 22]);
        log.choose_from(5, false);
        assert_eq!(chosen(&log), [5]);
        log.choose_from(5, false);
        assert!(chosen(&log).is_empty());
    }

    #[test]
    fn what_is_chosen_is_given_and_else_the_last_lines() {
        let mut log = log();
        log.takes(page(0, 1_000));
        assert_eq!(log.given().len(), services::MOST_GIVEN);
        assert_eq!(log.given().last().map(|line| line.number), Some(999));
        log.choose_from(12, false);
        log.choose_from(20, true);
        assert_eq!(numbers(log.given()), (12..=20).collect::<Vec<_>>());
    }
}
