use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_words as say;
use gpui_kit::component::input::{Editor, GutterStyle, RopeExt as _};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, PathPromptOptions, Pixels, SharedString,
    Subscription, TestSupportExt, Window, div, relative,
};

use super::desk::{Desk, How};
use super::disk::{Disk, Shut};
use super::document::Document;
use super::reasons::{Act, told};
use super::{KEY_CONTEXT, nothing, path, reason};
use crate::cockpit::{Cockpit, EditFile};
use crate::dialogs::{self, Question, Weight};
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
    focus: FocusHandle,
    wants_the_keyboard: bool,
    _follows: [Subscription; 2],
}

impl CodePage {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let follows = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.subscribe_in(&cockpit, window, |page, _, file: &EditFile, window, cx| {
                page.open(&file.path, How::ToStay, window, cx);
            }),
        ];
        let trial = format!("{TRIAL_HOME}-{}", std::process::id());
        Self {
            cockpit,
            first_tab: 0,
            disk: Arc::new(Disk::at(&std::env::temp_dir().join(trial))),
            desk: Desk::default(),
            opened: HashMap::new(),
            focus: cx.focus_handle(),
            wants_the_keyboard: false,
            _follows: follows,
        }
    }

    pub fn keeps_at(&mut self, home: &Path, cx: &mut Context<Self>) {
        self.disk = Arc::new(Disk::at(home));
        let disk = Arc::clone(&self.disk);
        cx.background_spawn(async move { disk.begin() }).detach();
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
        if self.opened.is_empty() {
            super::prepare(cx);
        }
        if !self.opened.contains_key(path) {
            let disk = Arc::clone(&self.disk);
            let document = cx.new(|cx| Document::open(path, disk, window, cx));
            let hears = cx.observe_in(&document, window, Self::hears);
            let opened = Opened {
                document,
                _hears: hears,
            };
            self.opened.insert(path.to_owned(), opened);
        }
        if let Some(left) = self.desk.open(path, how) {
            self.lets_go(&left, cx);
        }
        self.cockpit.update(cx, |cockpit, cx| cockpit.show_code(cx));
        self.takes_the_keyboard(window, cx);
        cx.notify();
    }

    pub fn takes_the_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        cx.notify();
    }

    pub fn close_the_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.desk.front().map(Path::to_owned) {
            Some(front) => self.close(&front, window, cx),
            None => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.leave_code(cx)),
        }
    }

    pub fn close(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let asks = self
            .document(path)
            .is_some_and(|document| document.read(cx).asks_before_it_closes());
        if asks {
            self.asks_to_close(path, window, cx);
        } else {
            self.closes(path, window, cx);
        }
    }

    fn asks_to_close(&self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let question = Question {
            title: say::code::save_question(name).into(),
            note: say::code::private_file().into(),
            answer: say::code::save(),
            weight: Weight::Usual,
        };
        let (saves, throws) = (cx.weak_entity(), cx.weak_entity());
        let (saved, thrown) = (path.to_owned(), path.to_owned());
        dialogs::ask_with_another_way(
            question,
            say::code::do_not_save(),
            window,
            cx,
            move |window, cx| {
                saves
                    .update(cx, |page, cx| page.saves_and_closes(&saved, window, cx))
                    .ok();
            },
            move |window, cx| {
                throws
                    .update(cx, |page, cx| page.closes(&thrown, window, cx))
                    .ok();
            },
        );
    }

    fn saves_and_closes(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.document(path).cloned() else {
            return;
        };
        document.update(cx, |document, cx| document.save(window, cx));
        let closing = path.to_owned();
        let closes = cx.observe_in(&document, window, move |page, document, window, cx| {
            if !document.read(cx).is_edited() {
                page.closes(&closing, window, cx);
            }
        });
        if let Some(opened) = self.opened.get_mut(path) {
            opened._hears = closes;
        }
    }

    fn closes(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.close(path);
        self.lets_go(path, cx);
        if self.desk.front().is_some() {
            self.takes_the_keyboard(window, cx);
        } else {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.leave_code(cx));
        }
        cx.notify();
    }

    fn lets_go(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Some(opened) = self.opened.remove(path) {
            opened
                .document
                .update(cx, |document, cx| document.keeps(cx));
        }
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
        }
    }

    fn shows(&self, document: &Entity<Document>, cx: &Context<Self>) -> Vec<AnyElement> {
        let read = document.read(cx);
        let mut parts = vec![path::path(self, read.path(), cx).into_any_element()];
        if let Some(told) = told(&read.reasons()) {
            parts.push(reason::reason(told, cx).into_any_element());
        }
        let body = div()
            .flex_1()
            .min_h_0()
            .pt(space::S1)
            .child(self.body(document, cx));
        parts.push(body.into_any_element());
        parts
    }

    fn body(&self, document: &Entity<Document>, cx: &Context<Self>) -> AnyElement {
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
        let field = Editor::new(field)
            .appearance(false)
            .bordered(false)
            .readonly(read.is_only_read())
            .gutter_style(numbers)
            .aria_label(say::code::spoken(name.to_string_lossy()))
            .h(relative(1.));
        div().size_full().pl(room).child(field).into_any_element()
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inside = match self.front() {
            Some(front) => self.shows(front, cx),
            None => vec![nothing::nothing(self, cx).into_any_element()],
        };
        v_flex()
            .id(ids::CODE_PAGE)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .children(inside)
            .test_support()
    }
}
