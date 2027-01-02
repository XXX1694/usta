mod acts;
mod filter;
mod found;
mod keys;
pub mod marks;
pub(crate) mod menu;
pub mod model;
mod naming;
mod reads;
mod rows;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_files::Watch;
use ade_project::Ground;
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, Role, ScrollStrategy, Subscription, Task,
    TestSupportExt, UniformListScrollHandle, Window, div, uniform_list,
};

use self::acts::Deed;
pub(crate) use self::acts::about;
use self::filter::Filter;
use self::marks::Marks;
use self::model::{Model, Row};
use self::naming::Naming;
pub(crate) use self::rows::{bold, mark_ink};
use crate::cockpit::{Cockpit, GitView, Hand};
use crate::commits::{Chronicle, in_place_of_the_list};
use crate::fault::about_ground;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::now;
use crate::voice::{Page, Spoken as _, Spot};

pub struct Files {
    cockpit: Entity<Cockpit>,
    chronicle: Entity<Chronicle>,
    model: Model,
    rows: Rc<Vec<Row>>,
    kept_open: HashMap<PathBuf, Vec<PathBuf>>,
    is_looked_at: bool,
    has_lost_the_project: bool,
    marks: Rc<Marks>,
    marked: Option<Arc<GitView>>,
    hands: Rc<HashMap<PathBuf, Vec<Hand>>>,
    in_front: Option<PathBuf>,
    unsaved: Vec<PathBuf>,
    focus: FocusHandle,
    at: Option<PathBuf>,
    waits_for_a_place: bool,
    waits_to_be_seen: bool,
    scroll: UniformListScrollHandle,
    filter: Filter,
    naming: Option<Naming>,
    last_deed: Option<Deed>,
    told: Option<(acts::Told, Task<()>)>,
    watch: Option<Arc<Watch>>,
    _listens: Option<Task<()>>,
    _follows: [Subscription; 2],
}

impl Files {
    pub fn new(chronicle: Entity<Chronicle>, cx: &mut Context<Self>) -> Self {
        let cockpit = chronicle.read(cx).cockpit().clone();
        let follows = [
            cx.observe(&cockpit, |files, _, cx| files.follows(cx)),
            cx.observe(&chronicle, |files, _, cx| files.follows(cx)),
        ];
        Self {
            cockpit,
            chronicle,
            model: Model::default(),
            rows: Rc::default(),
            kept_open: HashMap::new(),
            is_looked_at: false,
            has_lost_the_project: false,
            marks: Rc::default(),
            marked: None,
            hands: Rc::default(),
            in_front: None,
            unsaved: Vec::new(),
            focus: cx.focus_handle().tab_stop(true),
            at: None,
            waits_for_a_place: false,
            waits_to_be_seen: false,
            scroll: UniformListScrollHandle::new(),
            filter: Filter::default(),
            naming: None,
            last_deed: None,
            told: None,
            watch: None,
            _listens: None,
            _follows: follows,
        }
    }

    pub fn is_looked_at(&mut self, is_looked_at: bool, cx: &mut Context<Self>) {
        if self.is_looked_at != is_looked_at {
            self.is_looked_at = is_looked_at;
            self.follows(cx);
        }
    }

    pub fn root(&self) -> &Path {
        self.model.root()
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn here(&self) -> Option<&Path> {
        self.at.as_deref()
    }

    pub fn has_a_folder(&self) -> bool {
        !self.model.root().as_os_str().is_empty()
    }

    pub fn is_gone(&self) -> bool {
        self.has_a_folder() && self.model.is_gone()
    }

    fn root_of_the_project(&self, cx: &App) -> Option<PathBuf> {
        let project = self.chronicle.read(cx).project()?;
        let known = self.cockpit.read(cx).state().project(project)?;
        Some(known.root.clone())
    }

    fn what_is_gone(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let is_lost = self.is_gone() && self.has_lost_the_project;
        let project = self.chronicle.read(cx).project().filter(|_| is_lost)?;
        let fault = about_ground(&Ground::Gone, project, &self.root_of_the_project(cx)?);
        let ids = [ids::FILES_GONE, ids::FILES];
        Some(in_place_of_the_list(ids, fault, &self.cockpit))
    }

    fn follows(&mut self, cx: &mut Context<Self>) {
        if !self.is_looked_at {
            return;
        }
        let cockpit = self.cockpit.read(cx);
        let project = self.chronicle.read(cx).project();
        let root = cockpit.root_of_the_files(project).unwrap_or_default();
        let (hands, in_front) = (cockpit.hands_now(now(cx)), cockpit.file_in_front());
        let in_front = in_front.map(Path::to_owned);
        let unsaved = cockpit.unsaved_files().to_vec();
        let view = cockpit.git_at(&root).cloned();
        let is_another =
            |known: &Arc<GitView>| !view.as_ref().is_some_and(|it| Arc::ptr_eq(it, known));
        let has_other_marks = self.marked.as_ref().map_or(view.is_some(), is_another);
        if root != *self.model.root() {
            self.turns_to(&root, cx);
        }
        if has_other_marks {
            let files = view.iter().flat_map(|view| &view.snapshot.files);
            let files: Vec<_> = files.cloned().collect();
            self.marks = Rc::new(Marks::of(&files));
            self.marked = view;
            self.reads_again(cx);
            cx.notify();
        }
        if *self.hands != hands {
            self.hands = Rc::new(hands);
            self.looks_when_a_sign_goes(cx);
            cx.notify();
        }
        if self.unsaved != unsaved {
            self.unsaved = unsaved;
            cx.notify();
        }
        if self.in_front != in_front {
            if let Some(path) = &in_front {
                self.model.shows(path);
                self.at = Some(path.clone());
                self.reads_what_is_wanted(cx);
            }
            self.in_front = in_front;
            self.lays(cx);
            self.brings_into_view();
        }
    }

    fn turns_to(&mut self, root: &Path, cx: &mut Context<Self>) {
        let before = self.model.root().to_owned();
        self.kept_open.insert(before, self.model.open_folders());
        let open = self.kept_open.get(root).cloned().unwrap_or_default();
        self.model = Model::new(root, open);
        self.at = None;
        self.waits_for_a_place = true;
        self.waits_to_be_seen = false;
        self.naming = None;
        self.last_deed = None;
        self.told = None;
        self.filter = Filter::default();
        self.begins_to_watch(cx);
        self.reads_what_is_wanted(cx);
        self.lays(cx);
    }

    fn lays(&mut self, cx: &mut Context<Self>) {
        if self.naming.as_ref().is_some_and(|it| self.has_lost(it)) {
            self.naming = None;
        }
        let naming = self.naming.as_ref().map(Naming::place);
        self.rows = match self.filter.rows() {
            Some(rows) => Rc::clone(rows),
            None if self.has_a_folder() => Rc::new(self.model.rows(naming.as_ref())),
            None => Rc::default(),
        };
        if self.waits_for_a_place {
            self.stands_somewhere();
        }
        cx.notify();
    }

    fn stands_somewhere(&mut self) {
        if self.at.is_none() {
            let first = self.rows.iter().find(|row| row.is_a_place());
            self.at = first.map(|row| row.path.to_path_buf());
        }
        self.waits_for_a_place = self.at.is_none();
    }

    fn place_of(&self, path: &Path) -> Option<usize> {
        let places = self.rows.iter();
        places
            .enumerate()
            .find(|(_, row)| row.is_a_place() && *row.path == *path)
            .map(|(at, _)| at)
    }

    fn brings_into_view(&mut self) {
        let place = self.at.as_deref().and_then(|at| self.place_of(at));
        self.waits_to_be_seen = self.at.is_some() && place.is_none();
        if let Some(at) = place {
            self.scroll.scroll_to_item(at, ScrollStrategy::Nearest);
        }
    }

    pub fn take_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stands_somewhere();
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub fn toggles(&mut self, folder: &Path, cx: &mut Context<Self>) {
        let is_open = self.model.is_open(folder);
        self.model.opens(folder, !is_open);
        self.reads_what_is_wanted(cx);
        self.lays(cx);
    }

    pub fn opens(&mut self, path: &Path, is_look: bool, cx: &mut Context<Self>) {
        self.at = Some(path.to_owned());
        let path = path.to_owned();
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_in_code(path, is_look, cx));
        cx.notify();
    }

    fn relative(&self, path: &Path) -> Option<String> {
        let inside = path.strip_prefix(self.model.root()).ok()?;
        inside.to_str().map(str::to_owned)
    }

    pub fn whole(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let count = self.rows.len();
        let build = cx.processor(
            |files: &mut Self, seen: std::ops::Range<usize>, window, cx| {
                let rows = Rc::clone(&files.rows);
                seen.filter_map(|at| Some(files.row(at, rows.get(at)?, window, cx)))
                    .collect::<Vec<AnyElement>>()
            },
        );
        let list = uniform_list(ids::FILES_LIST, count, build)
            .track_scroll(&self.scroll)
            .size_full();
        let (reads, swaps, root) = (cx.weak_entity(), cx.weak_entity(), self.root().to_owned());
        let page = Page::new(
            move |cx| {
                let typed = reads.read_with(cx, |files, _| {
                    (files.root() == root).then(|| files.typed().to_owned())
                });
                typed.ok().flatten()
            },
            move |range, words, _, cx| {
                swaps
                    .update(cx, |files, cx| files.swaps(range, words, cx))
                    .ok();
            },
        );
        let spot = Spot::of(ids::FILES, page).sought();
        div()
            .id(ids::FILES)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .role(Role::Tree)
            .aria_label(say::code::files())
            .on_key_down(cx.listener(|files, event, window, cx| {
                if files.key(event, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .kept_by_keyboard()
            .track_focus(&self.focus)
            .children(self.filter_line(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(match (self.what_is_gone(cx), count) {
                        (Some(gone), _) => gone,
                        (None, 0) => self.nothing(window, cx),
                        (None, _) => list.into_any_element(),
                    }),
            )
            .children(self.told_line(cx))
            .spoken(spot, cx)
            .test_support()
            .into_any_element()
    }
}
