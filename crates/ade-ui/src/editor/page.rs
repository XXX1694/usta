mod again;
mod closing;
pub(crate) mod known;
pub(crate) mod leaving;
mod moving;
mod places;
mod shaping;
mod watching;

pub use moving::renames;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::Choice;
use ade_words as say;
use gpui_kit::component::input::{Editor, GutterStyle, RopeExt as _};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, PathPromptOptions, Pixels, SharedString,
    Subscription, Task, TestSupportExt, Window, div, relative,
};

use super::beside::{Block, beside};
use super::desk::{Desk, How};
use super::disk::{Disk, Recall, Shut};
use super::document::Document;
use super::find::Finding;
use super::reasons::{Act, told};
use super::settle::Pick;
use super::{KEY_CONTEXT, STANDS_AT_A_PLACE, find, glow, gutter, nothing, path, reason};
use crate::cockpit::{Cockpit, EditFile, FileMoved};
use crate::tokens::{Type, size, space};
use crate::{fill, ids};

const FOUR_DIGITS: usize = 1_000;
const TRIAL_HOME: &str = "usta-code";

struct Opened {
    document: Entity<Document>,
    _hears: Subscription,
}

pub struct CodePage {
    pub(super) cockpit: Entity<Cockpit>,
    pub(super) first_tab: usize,
    disk: Arc<Disk>,
    desk: Desk,
    opened: HashMap<PathBuf, Opened>,
    let_go: HashMap<PathBuf, Opened>,
    focus: FocusHandle,
    wants_the_keyboard: bool,
    recalled: Option<Recall>,
    remembering: Option<Task<()>>,
    pub(super) finding: Option<Finding>,
    _listens: Task<()>,
    _follows: [Subscription; 5],
}

impl CodePage {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let follows = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.subscribe_in(&cockpit, window, |page, _, file: &EditFile, window, cx| {
                let how = match file.is_look {
                    true => How::Preview,
                    false => How::ToStay,
                };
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
            watching::looks_on_return(window, cx),
            again::ends_well(cx),
        ];
        leaving::stands(cx);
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
            wants_the_keyboard: false,
            recalled: None,
            remembering: None,
            finding: None,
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
        self.document(self.desk.front()?)
    }

    pub fn open(&mut self, path: &Path, how: How, window: &mut Window, cx: &mut Context<Self>) {
        self.wakes(path, window, cx);
        if let Some(left) = self.desk.open(path, how) {
            self.lets_go(&left, window, cx);
        }
        self.cockpit.update(cx, |cockpit, cx| cockpit.show_code(cx));
        self.takes_the_keyboard(window, cx);
        self.remembers_soon(cx);
        cx.notify();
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
        let hears = cx.observe_in(&document, window, Self::hears);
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
        self.wants_the_keyboard = field.is_none();
        match field {
            Some(field) => field.update(cx, |field, cx| field.focus(window, cx)),
            None => self.focus.focus(window, cx),
        }
    }

    fn hears(&mut self, of: Entity<Document>, window: &mut Window, cx: &mut Context<Self>) {
        let document = of.read(cx);
        if document.is_edited() {
            self.desk.keep(document.path());
        }
        let is_in_front = self.front() == Some(&of);
        if self.wants_the_keyboard && is_in_front && self.focus.is_focused(window) {
            self.takes_the_keyboard(window, cx);
        }
        cx.notify();
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(front) = self.front().cloned() {
            front.update(cx, |document, cx| document.save(window, cx));
        }
    }

    pub fn step(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.step(by);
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

    pub(super) fn acts(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(front) = self.front().cloned() else {
            return;
        };
        let path = front.read(cx).path().to_owned();
        match act {
            Act::TryAgain | Act::CreateAgain => self.save(window, cx),
            Act::Discard => front.update(cx, |document, cx| document.discard(window, cx)),
            Act::ShowInFinder => cx.reveal_path(&path),
            Act::OpenIn => cx.open_with_system(&path),
            Act::Close => self.close(&path, window, cx),
            Act::ShowJoined => front.update(cx, |document, cx| document.shows_what_was_joined(cx)),
            Act::TakeJoinedBack => front.update(cx, |document, cx| {
                document.takes_back_what_was_joined(window, cx);
            }),
            Act::KeepAllMine | Act::KeepMine => front.update(cx, |document, cx| {
                document.picks(Pick::All(Choice::Ours), window, cx);
            }),
            Act::TakeAllOthers | Act::TakeOther => front.update(cx, |document, cx| {
                document.picks(Pick::All(Choice::Theirs), window, cx);
            }),
            Act::NextPlace => self.goes_to_a_place(1, cx),
            Act::PutEarlierBack => front.update(cx, |document, cx| {
                document.puts_the_earlier_text_back(window, cx);
            }),
            Act::LeaveTorn => front.update(cx, |document, cx| document.leaves_it_as_it_is(cx)),
            Act::PutAllBack => front.update(cx, |document, cx| {
                document.puts_back(None, window, cx);
            }),
            Act::LeaveIt => front.update(cx, |document, cx| document.leaves(None, cx)),
            Act::ShowRewritten => front.update(cx, |document, cx| {
                document.shows_what_was_rewritten(cx);
            }),
        }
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
        let mut parts = vec![path::path(self, read.path(), cx).into_any_element()];
        if let Some(finding) = &self.finding {
            parts.push(find::bar(finding, cx).into_any_element());
        }
        let who = self.who_changed(document, cx);
        if let Some(told) = told(&read.reasons(), who.as_deref()) {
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

    fn body(
        &self,
        document: &Entity<Document>,
        blocks: Vec<Block>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let read = document.read(cx);
        let Some(field) = read.field() else {
            return shut(read, cx).into_any_element();
        };
        let lines = field.read(cx).text().lines_len();
        let room = match lines < FOUR_DIGITS {
            true => size::DIGIT.px(),
            false => Pixels::ZERO,
        };
        let numbers = GutterStyle::default()
            .with_line_number_color(fill::off(cx))
            .with_active_line_number_color(fill::off(cx));
        let name = read.path().file_name().unwrap_or_default();
        let glow = glow::glow(field, read.lit());
        let marks = gutter::gutter(document, field, cx);
        let blocks = beside(field, blocks);
        let field = Editor::new(field)
            .appearance(false)
            .bordered(false)
            .readonly(read.is_only_read())
            .gutter_style(numbers)
            .aria_label(say::code::spoken(name.to_string_lossy()))
            .h(relative(1.));
        div()
            .relative()
            .size_full()
            .pl(room)
            .child(glow)
            .child(field)
            .child(marks)
            .child(blocks)
            .into_any_element()
    }
}

fn shut(document: &Document, cx: &Context<CodePage>) -> impl IntoElement + use<> {
    let name = document.path().file_name().unwrap_or_default();
    let words: SharedString = match document.shut() {
        Some(Shut::NotThere) => say::code::not_there(name.to_string_lossy()).into(),
        Some(Shut::Unreadable) => say::code::not_readable().into(),
        _ => SharedString::default(),
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .type_body()
        .text_color(fill::idle(cx))
        .child(words)
}

impl Render for CodePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let front = self.front().cloned();
        let in_front = self.desk.front().map(Path::to_owned);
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
        let blocks = front
            .as_ref()
            .map(|front| self.places_in(front, window, cx));
        let inside = match (&front, blocks) {
            (Some(front), Some(blocks)) => self.shows(front, blocks, cx),
            _ => vec![nothing::nothing(self, cx).into_any_element()],
        };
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
