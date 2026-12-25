mod acting;
mod again;
mod areas;
mod body;
mod by_hand;
mod closing;
mod giving;
pub(crate) mod known;
pub(crate) mod leaving;
mod moving;
pub(crate) mod one_line;
pub(crate) mod outside;
pub(crate) mod past;
mod places;
mod shaping;
mod stepping;
pub mod sweeping;
mod twins;
mod watching;

pub use areas::{Areas, Side};
pub use moving::renames;
use sweeping::Swept;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, Context, Entity, FocusHandle, Focusable as _,
    PathPromptOptions, Subscription, Task, TestSupportExt, Window, div,
};

use super::beside::Block;
use super::desk::{Desk, How};
use super::disk::{Disk, Recall};
use super::document::{Document, Happening};
use super::find::Finding;
use super::follow::Following;
use super::hunt::{Hunt, hunt};
use super::reasons::told;
use super::tongue::{Offering, Renaming, Tongues};
use super::trail::Trail;
use super::{KEY_CONTEXT, STANDS_AT_A_PLACE, find, nothing, path, reason};
use crate::closed::Part;
use crate::cockpit::{Cockpit, EditFile, FileMoved, GitView};
use crate::ids;
use crate::tokens::space;

const TRIAL_HOME: &str = "usta-code";

struct Opened {
    document: Entity<Document>,
    _hears: [Subscription; 2],
}

pub struct CodePage {
    pub(super) cockpit: Entity<Cockpit>,
    pub(super) first_tab: usize,
    disk: Arc<Disk>,
    desk: Desk,
    opened: HashMap<PathBuf, Opened>,
    let_go: HashMap<PathBuf, Opened>,
    focus: FocusHandle,
    pub(super) window: AnyWindowHandle,
    wants_the_keyboard: bool,
    recalled: Option<Recall>,
    remembering: Option<Task<()>>,
    pub(super) finding: Option<Finding>,
    pub(super) tongues: Tongues,
    pub(super) offering: Option<Offering>,
    pub(super) asking_for_offers: Option<Task<()>>,
    pub(super) renaming: Option<Renaming>,
    pub(super) hunt: Option<Hunt>,
    pub(super) following: Option<Following>,
    pub(super) trail: Trail,
    areas: Option<Areas>,
    opens_in: Option<String>,
    pub(super) is_hunting: bool,
    pub(super) swept: Option<Swept>,
    pub(super) seen_by_git: Option<Arc<GitView>>,
    _listens: Task<()>,
    _follows: [Subscription; 6],
}

impl CodePage {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let follows = [
            cx.observe_in(&cockpit, window, |page, _, window, cx| {
                page.lends_the_sidebar(cx);
                page.tells_where_agents_work(cx);
                page.tells_what_changed_on_the_disk(cx);
                page.goes_after_the_agent(window, cx);
                cx.notify();
            }),
            cx.subscribe_in(&cockpit, window, |page, _, file: &EditFile, window, cx| {
                let how = match file.is_look {
                    true => How::Preview,
                    false => How::ToStay,
                };
                page.leaves_a_trail(cx);
                page.open(&file.path, how, window, cx);
                if let (Some(spot), Some(front)) = (file.spot.clone(), page.front().cloned()) {
                    front.update(cx, |document, cx| document.goes_to_a_spot(spot, cx));
                }
            }),
            cx.subscribe_in(
                &cockpit,
                window,
                |page, _, moved: &FileMoved, window, cx| {
                    page.follows_a_move(&moved.from, &moved.to, window, cx);
                },
            ),
            cx.observe_keystrokes(Self::hears_a_key),
            watching::looks_on_return(window, cx),
            again::ends_well(cx),
        ];
        leaving::stands(cx);
        if Part::Code.is_open() {
            crate::outside::looks_around(cx);
        }
        let trial = format!("{TRIAL_HOME}-{}", std::process::id());
        let disk = Arc::new(Disk::at(&std::env::temp_dir().join(trial)));
        let listens = watching::listens(&disk, window, cx);
        Self {
            cockpit,
            first_tab: 0,
            disk,
            desk: Desk::default(),
            opened: HashMap::new(),
            let_go: HashMap::new(),
            focus: cx.focus_handle(),
            window: window.window_handle(),
            wants_the_keyboard: false,
            recalled: None,
            remembering: None,
            finding: None,
            tongues: Tongues::default(),
            offering: None,
            asking_for_offers: None,
            renaming: None,
            hunt: None,
            following: None,
            trail: Trail::default(),
            areas: None,
            opens_in: None,
            is_hunting: false,
            swept: None,
            seen_by_git: None,
            _listens: listens,
            _follows: follows,
        }
    }

    pub fn keeps_at(&mut self, home: &Path, window: &Window, cx: &mut Context<Self>) {
        self.disk = Arc::new(Disk::at(home));
        self._listens = watching::listens(&self.disk, window, cx);
        self.recalls_soon(window, cx);
    }

    pub fn desk(&self) -> &Desk {
        &self.desk
    }

    pub fn document(&self, path: &Path) -> Option<&Entity<Document>> {
        Some(&self.opened.get(path)?.document)
    }

    pub fn front(&self) -> Option<&Entity<Document>> {
        self.document(self.path_in_front()?)
    }

    pub fn open(&mut self, path: &Path, how: How, window: &mut Window, cx: &mut Context<Self>) {
        if self.path_in_front() != Some(path) {
            self.leaves_a_trail(cx);
        }
        self.puts_in_front(path, how, window, cx);
        self.cockpit.update(cx, |cockpit, cx| cockpit.show_code(cx));
        self.takes_the_keyboard(window, cx);
        self.remembers_soon(cx);
        cx.notify();
    }

    pub(super) fn puts_in_front(
        &mut self,
        path: &Path,
        how: How,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_hunting = false;
        self.wakes(path, window, cx);
        if let Some(left) = self.desk.open(path, how) {
            self.lets_go(&left, window, cx);
        }
    }

    fn wakes(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if self.opened.contains_key(path) {
            return;
        }
        if let Some(taken_back) = self.let_go.remove(path) {
            self.opened.insert(path.to_owned(), taken_back);
            return;
        }
        super::prepare(cx);
        let disk = Arc::clone(&self.disk);
        let document = cx.new(|cx| Document::open(path, disk, window, cx));
        let hears = [
            cx.observe_in(&document, window, Self::hears),
            cx.subscribe_in(
                &document,
                window,
                |page, document, happening: &Happening, window, cx| {
                    page.tells_the_servers(document, *happening, cx);
                    match happening {
                        Happening::Typed => page.offers_after_typing(document, window, cx),
                        Happening::Saved => by_hand::is_saved(document, cx),
                    }
                },
            ),
        ];
        let opened = Opened {
            document,
            _hears: hears,
        };
        self.opened.insert(path.to_owned(), opened);
        self.after_a_crash(path, cx);
    }

    pub fn takes_the_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.wakes_the_front(window, cx);
        let field = self
            .front()
            .and_then(|front| front.read(cx).field().cloned());
        self.wants_the_keyboard = field.is_none() && !self.is_hunting();
        let field = field.map(|field| field.focus_handle(cx));
        let words = self.hunt.as_ref().filter(|_| self.is_hunting);
        let words = words.map(|hunt| hunt.focus_handle(cx));
        match field.or(words) {
            Some(field) => field.focus(window, cx),
            None => self.focus.focus(window, cx),
        }
    }

    fn hears(&mut self, of: Entity<Document>, window: &mut Window, cx: &mut Context<Self>) {
        if self.gives_way_to_its_twin(&of, window, cx) {
            return;
        }
        let document = of.read(cx);
        if document.is_edited() {
            self.desk.keep(document.path());
        }
        let is_in_front = self.front() == Some(&of);
        self.speaks_of(&of, cx);
        if self.wants_the_keyboard && is_in_front && self.focus.is_focused(window) {
            self.takes_the_keyboard(window, cx);
        }
        cx.notify();
    }

    pub fn save_by_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let front = self.front().map(|front| front.read(cx));
        if !front.is_some_and(Document::is_only_gone) {
            self.save(window, cx);
        }
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.saves_in_form(window, cx) {
            return;
        }
        if let Some(front) = self.front().cloned() {
            front.update(cx, |document, cx| document.save(window, cx));
        }
    }

    pub fn step(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        match self.is_hunting() {
            true => self.is_hunting = false,
            false => self.desk.step(by),
        }
        self.takes_the_keyboard(window, cx);
        self.remembers_soon(cx);
        cx.notify();
    }

    pub fn asks_for_a_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        let (page, handle) = (cx.weak_entity(), window.window_handle());
        cx.spawn(async move |_, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let opens = |window: &mut Window, cx: &mut App| {
                page.update(cx, |page, cx| {
                    for path in &paths {
                        page.open(path, How::ToStay, window, cx);
                    }
                })
                .ok();
            };
            handle.update(cx, |_, window, cx| opens(window, cx)).ok();
        })
        .detach();
    }

    fn who_changed(&self, document: &Entity<Document>, cx: &App) -> Option<String> {
        let read = document.read(cx);
        let at = read.changed_there_at()?;
        self.cockpit.read(cx).hand_in(read.path(), at)
    }

    fn shows(
        &self,
        document: &Entity<Document>,
        blocks: Vec<Block>,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let read = document.read(cx);
        let mut parts = vec![path::path(self, read, cx).into_any_element()];
        let is_front = self.front() == Some(document);
        if let Some(finding) = self.finding.as_ref().filter(|_| is_front) {
            parts.push(find::bar(finding, cx).into_any_element());
        }
        let who = self.who_changed(document, cx);
        let mut reasons = read.reasons();
        reasons.extend(self.reason_of_the_server(read.path(), cx));
        reasons.extend(self.reason_of_the_sweep(read.path()));
        if let Some(told) = told(&reasons, who.as_deref()) {
            parts.push(reason::reason(told, who.as_deref(), cx).into_any_element());
        }
        let body = div()
            .flex_1()
            .min_h_0()
            .pt(space::S1)
            .child(self.body(document, blocks, cx));
        parts.push(body.into_any_element());
        parts
    }
}

impl Render for CodePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let front = self.front().cloned();
        let in_front = self.path_in_front().map(Path::to_owned);
        if self.cockpit.read(cx).file_in_front() != in_front.as_deref() {
            let cockpit = self.cockpit.clone();
            cx.defer(move |cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.has_in_front(in_front.as_deref(), cx);
                });
            });
        }
        if let Some(front) = &front {
            front.update(cx, |document, cx| {
                document.shows_where_it_goes(window, cx);
            });
        }
        self.finds_in_what_is_shown(cx);
        self.looks_at_what_was_lit(cx);
        self.offering_still_stands(cx);
        let blocks = front
            .as_ref()
            .map(|front| self.places_in(front, window, cx));
        let inside = match (&front, blocks) {
            (Some(front), Some(blocks)) => self.shows(front, blocks, cx),
            _ if self.is_hunting() => hunt(self, cx).into_iter().collect(),
            _ => vec![nothing::nothing(self, cx).into_any_element()],
        };
        let inside = self.in_two(inside, window, cx);
        let context = match self.place_at_the_cursor(cx) {
            Some(_) => STANDS_AT_A_PLACE,
            None => KEY_CONTEXT,
        };
        v_flex()
            .id(ids::CODE_PAGE)
            .key_context(context)
            .track_focus(&self.focus)
            .size_full()
            .children(inside)
            .test_support()
    }
}
