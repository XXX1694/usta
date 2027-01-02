use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_files::index::Files;
use ade_files::rank::{Ranked, Ranker, Warm};
use ade_words as say;
use gpui_kit::base::IndexPath;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Global, Task};

use super::arranged::{Sources, arranged, only_commands, resting, section};
use super::asked::{Asked, Sign};
use super::found::{Look, in_text_row, new_file_row, nothing_row, nowhere_row, spot_row};
use super::given::Given;
use super::here::decided;
use super::in_text::InText;
use super::named::Named;
use super::rows::{Kind, Row, Section, Target};
use super::{Palette, chosen};
use crate::closed::Part;
use crate::cockpit::{CenterView, Cockpit};
use crate::editor::hunt::Stop;
use crate::editor::page::known;
use crate::files::marks::Marks;
use crate::motion::now;

const MOST_FILES: usize = 100;

struct LastIndex(Arc<Files>);

impl Global for LastIndex {}

pub(super) struct Finder {
    pub(super) look: Look,
    pub(super) asked: Asked,
    pub(super) in_text: InText,
    pub(super) named: Named,
    pub(super) given: Given,
    pub(super) open: HashSet<Kind>,
    pub(super) goes_when_told: bool,
    pub(super) is_out_of_names: bool,
    in_front: Option<PathBuf>,
    index: Option<Arc<Files>>,
    warm: Arc<Warm>,
    recent: Vec<Rc<Row>>,
    found: Vec<Rc<Row>>,
    best: Option<(Asked, Rc<Row>)>,
    is_ranking: bool,
    stop: Stop,
    _reading: Option<Task<()>>,
    _ranking: Option<Task<()>>,
}

fn inside(root: &Path, paths: impl IntoIterator<Item = PathBuf>) -> Vec<String> {
    let inside = paths.into_iter().filter_map(|path| {
        let path = path.strip_prefix(root).ok()?.to_str()?;
        Some(path.to_owned())
    });
    inside.collect()
}

fn may_be_a_name(words: &str) -> bool {
    words.trim_end_matches('.').contains(['.', '/'])
}

impl Finder {
    pub(super) fn at_hand(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Self> {
        if !Part::Code.is_open() {
            return None;
        }
        let cockpit = cockpit.read(cx);
        let root = cockpit.root_at_hand()?;
        let view = cockpit
            .selected_session()
            .filter(|session| session.project_root == root)
            .and_then(|session| cockpit.git_of(session));
        let changed = view.map_or(&[][..], |view| view.snapshot.files.as_slice());
        let hands = cockpit.hands_now(now(cx));
        let in_front = cockpit.file_in_front().map(Path::to_owned);
        let recent = known::recent_files(cx).into_iter();
        let is_seen =
            |path: &PathBuf| cockpit.view() == CenterView::Code && in_front.as_ref() == Some(path);
        let recent = recent.filter(|path| !is_seen(path));
        let recent = inside(&root, recent);
        let warm = Warm {
            recent: recent.iter().cloned().zip(0..).collect(),
            touched: inside(&root, hands.keys().cloned()).into_iter().collect(),
            changed: changed.iter().map(|file| file.path.clone()).collect(),
        };
        let look = Look {
            marks: Marks::of(changed),
            hands,
            root,
        };
        let known = cx.try_global::<LastIndex>().map(|last| Arc::clone(&last.0));
        let recent = recent
            .iter()
            .map(|path| Rc::new(look.file_row(path, &[], None)));
        Some(Self {
            index: known.filter(|index| index.root == look.root),
            recent: recent.collect(),
            warm: Arc::new(warm),
            look,
            in_front,
            asked: Asked::default(),
            in_text: InText::default(),
            named: Named::default(),
            given: Given::default(),
            open: HashSet::new(),
            goes_when_told: false,
            is_out_of_names: false,
            found: Vec::new(),
            best: None,
            is_ranking: false,
            stop: Stop::default(),
            _reading: None,
            _ranking: None,
        })
    }

    pub(super) fn is_behind(&self) -> bool {
        self.is_ranking || self.in_text.is_behind() || self.named.is_behind()
    }

    pub(super) fn has_a_file(&self) -> bool {
        self.in_front.is_some()
    }

    pub(super) fn is_at_rest(&self) -> bool {
        self.asked == Asked::default() && !self.given.is_there()
    }

    pub(super) fn is_about_symbols(&self) -> bool {
        matches!(self.asked.sign, Sign::Here | Sign::Symbols)
    }

    fn sources<'a>(&'a self, of: &'a Palette) -> Sources<'a> {
        let is_for_a_file = self.asked.spot.is_some();
        Sources {
            sections: if is_for_a_file { &[] } else { &of.sections },
            earlier: if is_for_a_file { &[] } else { &of.earlier },
            files: &self.found,
            recent: &self.recent,
        }
    }

    fn at_a_line(&self, cx: &App) -> Row {
        match (&self.in_front, known::lines_in_front(cx)) {
            (Some(path), Some(lines)) => match &self.asked.spot {
                Some(spot) => spot_row(path, spot, lines),
                None => nowhere_row(say::commands::which_line(lines)),
            },
            _ => nowhere_row(say::commands::open_a_file_first().to_owned()),
        }
    }

    fn further(&self, is_told: bool, has_found: bool) -> Section {
        let words = self.asked.words.trim();
        let rows = match (has_found, self.asked.spot.is_some()) {
            _ if words.is_empty() => Vec::new(),
            (true, true) => Vec::new(),
            (true, false) => vec![in_text_row(words)],
            (false, true) if is_told => vec![nothing_row(words)],
            (false, true) => Vec::new(),
            (false, false) => return self.in_the_text(is_told, words),
        };
        section(Kind::Further, rows.into_iter().map(Rc::new).collect())
    }

    fn in_the_text(&self, is_told: bool, words: &str) -> Section {
        let mut rows = self.in_text.lines().to_vec();
        let title = match rows.is_empty() {
            true => "",
            false => say::commands::in_the_text(),
        };
        if rows.is_empty() && is_told && self.in_text.is_done_with(words) {
            let new = || new_file_row(&self.look.root, self.in_front.as_deref(), words);
            let new = may_be_a_name(words).then(new);
            rows.extend([nothing_row(words)].into_iter().chain(new).map(Rc::new));
        }
        Section {
            title,
            ..section(Kind::Further, rows)
        }
    }
}

impl Palette {
    pub(super) fn heeds_the_enter(&mut self) {
        let has_nothing = self.first_place().is_none();
        let is_behind = |finder: &&mut Finder| has_nothing && finder.is_behind();
        if let Some(finder) = self.finder.as_mut().filter(is_behind) {
            finder.goes_when_told = true;
        }
    }

    pub(super) fn goes_if_it_was_told(&mut self, cx: &mut Context<Self>) {
        let is_told = |finder: &&mut Finder| finder.goes_when_told && !finder.is_behind();
        let Some(finder) = self.finder.as_mut().filter(is_told) else {
            return;
        };
        finder.goes_when_told = false;
        let is_there = |at: &IndexPath| {
            let row = self.row_at(*at);
            row.is_some_and(|row| !matches!(row.target, Target::NewFile { .. }))
        };
        if let Some(at) = self.first_place().filter(is_there) {
            let (palette, window) = (cx.entity(), self.window);
            cx.defer(move |cx| {
                window
                    .update(cx, |_, window, cx| chosen(&palette, at, window, cx))
                    .ok();
            });
        }
    }

    pub(super) fn reads_the_files(&mut self, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        let root = finder.look.root.clone();
        let recent: Vec<Rc<Row>> = Vec::clone(&finder.recent);
        let paths = recent
            .iter()
            .filter_map(|row| row.path().map(Path::to_owned));
        let paths: Vec<PathBuf> = paths.collect();
        let read = cx.background_spawn(async move {
            let is_there: Vec<bool> = paths.iter().map(|path| path.is_file()).collect();
            (Files::under(&root), is_there)
        });
        finder._reading = Some(cx.spawn(async move |this, cx| {
            let (files, is_there) = read.await;
            this.update(cx, |this, cx| {
                let recent = recent.into_iter().zip(is_there);
                let recent = recent.filter(|(_, is_there)| *is_there);
                let recent = recent.map(|(row, _)| row).collect();
                this.has_read_the_files(files, recent, cx);
            })
            .ok();
        }));
    }

    fn has_read_the_files(&mut self, files: Files, recent: Vec<Rc<Row>>, cx: &mut Context<Self>) {
        let files = Arc::new(files);
        cx.set_global(LastIndex(Arc::clone(&files)));
        if let Some(finder) = &mut self.finder {
            finder.index = Some(files);
            finder.recent = recent;
            match finder.asked.sign == Sign::Everything && !finder.asked.is_nothing() {
                true => self.ranks(cx),
                false => self.seek(cx),
            }
        }
    }

    pub(super) fn finds(&mut self, asked: Asked, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        finder.open.clear();
        finder.goes_when_told = false;
        finder.asked = asked;
        finder.stop.now();
        finder.is_ranking = false;
        finder._ranking = None;
        match finder.asked.sign {
            Sign::Text => self.seeks_in_the_text(cx),
            Sign::Here | Sign::Symbols => {
                finder.in_text = InText::default();
                self.names(cx);
            }
            Sign::Everything if finder.given.is_there() => self.seek(cx),
            Sign::Everything if !finder.asked.is_nothing() && finder.index.is_some() => {
                finder.in_text.waits_for_other_words();
                self.ranks(cx);
            }
            _ => {
                finder.in_text = InText::default();
                finder.found.clear();
                self.seek(cx);
            }
        }
    }

    fn ranks(&mut self, cx: &mut Context<Self>) {
        let Some(finder) = &mut self.finder else {
            return;
        };
        let Some(index) = finder.index.clone() else {
            return;
        };
        finder.stop = Stop::default();
        finder.is_ranking = true;
        let (stop, warm) = (finder.stop.flag(), Arc::clone(&finder.warm));
        let words = finder.asked.words.clone();
        let ranked = cx.background_spawn(async move {
            Ranker::default().rank(&index, &words, &warm, MOST_FILES, &stop)
        });
        finder._ranking = Some(cx.spawn(async move |this, cx| {
            let ranked = ranked.await;
            this.update(cx, |this, cx| this.has_ranked(&ranked, cx))
                .ok();
        }));
    }

    fn has_ranked(&mut self, ranked: &[Ranked], cx: &mut Context<Self>) {
        if let Some(finder) = &mut self.finder {
            let (look, spot) = (&finder.look, &finder.asked.spot);
            let rows = ranked
                .iter()
                .map(|file| look.file_row(&file.path, &file.letters, spot.clone()));
            finder.found = rows.map(Rc::new).collect();
            finder.is_ranking = false;
        }
        self.seek(cx);
        self.goes_if_it_was_told(cx);
    }

    pub(super) fn arranges(&mut self, cx: &App) {
        let Some(finder) = &self.finder else {
            return;
        };
        let from = finder.sources(self);
        let (mut best, mut meant) = (None, self.sought.clone());
        let mut is_out_of_names = false;
        let mut shown: Vec<Section> = match finder.asked.sign {
            Sign::Text => vec![section(Kind::Best, finder.in_text.rows())],
            Sign::Here | Sign::Symbols => {
                let rows = finder.named.rows(finder.asked.sign, &self.sought, cx);
                vec![section(Kind::Best, rows)]
            }
            Sign::Everything if finder.given.is_there() => {
                vec![finder.given.section(&self.sought, &finder.asked.words)]
            }
            Sign::Line => vec![section(Kind::Best, vec![Rc::new(finder.at_a_line(cx))])],
            Sign::Commands => {
                let mut found = only_commands(&from, &self.sought);
                if found.is_empty() {
                    let nothing = Rc::new(nothing_row(&finder.asked.words));
                    found.push(section(Kind::Commands, vec![nothing]));
                }
                found
            }
            Sign::Everything if finder.asked.is_nothing() => resting(&from),
            Sign::Everything => {
                let stood = finder.best.as_ref();
                let stood = stood.filter(|(asked, _)| *asked == finder.asked);
                let stood = stood.map(|(_, row)| row);
                let arranged = arranged(&from, &self.sought, stood, &finder.open);
                best = arranged.best.map(|row| (finder.asked.clone(), row));
                meant = arranged.sought;
                let talks = self.talks.section();
                let decided = decided(self.cockpit.read(cx), &self.words);
                let is_read = finder.index.is_some() && !finder.is_ranking;
                let is_told = is_read && !self.talks.is_asked();
                let has_found = best.is_some() || talks.is_some() || decided.is_some();
                is_out_of_names = is_told && !has_found && finder.asked.spot.is_none();
                let further = finder.further(is_told, has_found);
                let talks = talks.unwrap_or_else(|| section(Kind::Talks, Vec::new()));
                let last = [talks, further];
                let sections = arranged.sections.into_iter();
                sections.chain(decided).chain(last).collect()
            }
        };
        let is_empty = |section: &Section| section.rows.is_empty();
        let ahead = shown.iter().take_while(|section| is_empty(section)).count();
        shown.drain(..ahead);
        (self.shown, self.meant) = (shown, meant);
        if let Some(finder) = &mut self.finder {
            finder.best = best;
            finder.is_out_of_names = is_out_of_names;
        }
    }
}
