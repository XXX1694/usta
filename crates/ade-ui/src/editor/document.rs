mod after_a_crash;
mod bringing;
mod contest;
mod folds;
mod git_marks;
mod going;
mod keeping;
mod looking;
mod merging;
mod mistakes;
mod pair;
mod places;
mod rooms;
mod saving;
mod shaping;
mod stops;

use std::mem;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_files::{Access, Basis, Opened, Spans, real_name};
use gpui_kit::component::input::{EditorState, InputEditsEvent, InputEvent};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Context, Entity, EventEmitter, Subscription,
    WeakEntity, Window,
};

use self::after_a_crash::AfterACrash;
use self::contest::Contest;
pub use self::contest::Kind;
use self::git_marks::GitMarks;
use self::going::Going;
use self::keeping::Keeping;
pub use self::looking::Lit;
use self::looking::{Looking, News};
use self::merging::Merge;
pub use self::merging::Stage;
use self::mistakes::Mistakes;
use self::pair::Pair;
use self::rooms::Rooms;
use self::saving::Saving;
use self::stops::Stops;
use super::disk::{Disk, Read, Sheet, Shut};
use super::reasons::{Reason, Unsaved};
use crate::motion::now;

struct Page {
    field: Entity<EditorState>,
    basis: Basis,
    access: Access,
    trouble: Option<Reason>,
    is_left: bool,
    _hears: [Subscription; 3],
}

enum Body {
    Reading,
    Text(Box<Page>),
    Shut(Shut),
}

impl Body {
    fn field(&self) -> Option<&Entity<EditorState>> {
        match self {
            Body::Text(page) => Some(&page.field),
            _ => None,
        }
    }
}

pub struct Document {
    path: PathBuf,
    real: Option<PathBuf>,
    has_just_arrived: bool,
    disk: Arc<Disk>,
    is_private: bool,
    body: Body,
    is_edited: bool,
    stands: u64,
    saving: Saving,
    keeping: Keeping,
    looking: Looking,
    news: News,
    contest: Contest,
    merge: Option<Merge>,
    rooms: Rc<Rooms>,
    after_a_crash: AfterACrash,
    going: Going,
    git: GitMarks,
    mistakes: Mistakes,
    pair: Pair,
    stops: Stops,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Happening {
    Typed,
    Saved,
}

impl EventEmitter<Happening> for Document {}

impl Document {
    pub fn open(path: &Path, disk: Arc<Disk>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::arrives_soon(path, &disk, window, cx);
        Self {
            path: path.to_owned(),
            real: None,
            has_just_arrived: false,
            disk,
            is_private: super::is_private(path),
            body: Body::Reading,
            is_edited: false,
            stands: 0,
            saving: Saving::default(),
            keeping: Keeping::default(),
            looking: Looking::default(),
            news: News::default(),
            contest: Contest::default(),
            merge: None,
            rooms: Rc::default(),
            after_a_crash: AfterACrash::default(),
            going: Going::default(),
            git: GitMarks::default(),
            mistakes: Mistakes::default(),
            pair: Pair::default(),
            stops: Stops::in_a_window(window.window_handle()),
        }
    }

    fn reads(&self, window: &Window, cx: &mut Context<Self>) {
        Self::arrives_soon(&self.path, &self.disk, window, cx);
    }

    fn arrives_soon(path: &Path, disk: &Arc<Disk>, window: &Window, cx: &mut Context<Self>) {
        let read = cx.background_spawn({
            let (path, disk) = (path.to_owned(), Arc::clone(disk));
            async move { (disk.read(&path), real_name(&path)) }
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let (read, real) = read.await;
            back_in(&this, handle, cx, |this, window, cx| {
                this.real = Some(real);
                this.has_just_arrived = true;
                this.arrives(read, window, cx);
            });
        })
        .detach();
    }

    fn stands_on(&mut self, basis: Basis) {
        if let Body::Text(page) = &mut self.body {
            page.basis = basis;
            self.stands += 1;
            self.keeping.edited();
        }
    }

    pub fn is_now_at(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.disk.leave(&self.path);
        self.forgets(cx);
        self.path = path.to_owned();
        self.real = None;
        self.is_private |= super::is_private(path);
        self.keeping.edited();
        if self.is_edited {
            self.keeps_soon(cx);
        }
        let stamp = self.page().map(|page| page.basis.stamp.clone());
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        cx.background_spawn(async move { disk.follow(&path, stamp.as_ref()) })
            .detach();
        self.looks(window, cx);
        cx.notify();
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn real(&self) -> Option<&Path> {
        self.real.as_deref()
    }

    pub(super) fn has_just_arrived(&mut self) -> bool {
        mem::take(&mut self.has_just_arrived)
    }

    pub fn field(&self) -> Option<&Entity<EditorState>> {
        self.body.field()
    }

    pub fn shut(&self) -> Option<&Shut> {
        match &self.body {
            Body::Shut(shut) => Some(shut),
            _ => None,
        }
    }

    pub fn is_edited(&self) -> bool {
        self.is_edited
    }

    pub fn is_only_read(&self) -> bool {
        self.page().is_some_and(|page| page.access != Access::Free)
    }

    pub fn is_private(&self) -> bool {
        self.is_private
    }

    pub fn would_be_lost(&self) -> bool {
        self.is_edited && (self.is_private || self.keeping.is_failing())
    }

    pub fn reasons(&self) -> Vec<Reason> {
        let page = match &self.body {
            Body::Reading => return Vec::new(),
            Body::Shut(Shut::TooLarge(bytes)) => return vec![Reason::TooLarge(*bytes)],
            Body::Shut(Shut::NotText) => return vec![Reason::NotText],
            Body::Shut(_) => return Vec::new(),
            Body::Text(page) => page,
        };
        let only_read = match page.access {
            Access::OnlyRead(why) => Some(Reason::OnlyRead(why)),
            Access::Free => None,
        };
        let left = page.is_left.then(|| self.after_a_crash.why_it_is_unsaved());
        let private = self.is_private.then_some(Reason::Private);
        let all = [page.trouble, left, only_read, private, self.news.reason()];
        all.into_iter()
            .flatten()
            .chain(self.contest.reasons())
            .chain(self.after_a_crash.reason())
            .collect()
    }

    fn page(&self) -> Option<&Page> {
        match &self.body {
            Body::Text(page) => Some(page),
            _ => None,
        }
    }

    fn arrives(&mut self, read: Read, window: &mut Window, cx: &mut Context<Self>) {
        self.body = match read {
            Read::Shut(shut) => Body::Shut(shut),
            Read::Text(sheet) => Body::Text(Box::new(self.laid_out(*sheet, window, cx))),
        };
        let changed_there = Some(Reason::NotSaved(Unsaved::ChangedThere));
        if let Body::Text(page) = &mut self.body
            && page.trouble == changed_there
        {
            page.trouble = None;
            self.looks(window, cx);
        }
        self.goes_on(cx);
        self.reads_what_is_committed(cx);
        cx.notify();
    }

    fn laid_out(&mut self, sheet: Sheet, window: &mut Window, cx: &mut Context<Self>) -> Page {
        let Sheet {
            text,
            basis,
            access,
            trouble,
            is_left,
            is_private,
            cursor,
        } = sheet;
        self.is_private |= is_private;
        self.is_edited = text != basis.text;
        let name = self.path.to_string_lossy();
        let field = cx.new(|cx| super::field(&name, text.to_string(), window, cx));
        field.update(cx, |field, cx| field.set_selected_range(cursor, cx));
        self.pair = Pair::default();
        let hears = [
            cx.observe(&field, |this, _, cx| this.pairs_up(cx)),
            cx.subscribe(&field, |this, _, event: &InputEditsEvent, cx| {
                this.hears_the_edits(event, cx);
            }),
            cx.subscribe_in(&field, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.contest.typed_at = Some(now(cx));
                    this.meets_again_soon(window, cx);
                    this.changed(cx);
                }
            }),
        ];
        Page {
            field,
            basis,
            access,
            trouble,
            is_left,
            _hears: hears,
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.field() else {
            return;
        };
        let state = field.read(cx);
        let (text, cursor) = (state.text().clone(), state.cursor());
        let cursors = state.selections().len();
        self.stops.learns(&text, cursor, cursors);
        self.steps_back(&text);
        self.marks_follow(cx);
        self.lays_the_mistakes(cx);
        self.pairs_up_again(cx);
        cx.emit(Happening::Typed);
        self.news.follows(&text);
        let Body::Text(page) = &mut self.body else {
            return;
        };
        let is_edited = text != *page.basis.text;
        page.is_left &= is_edited;
        if !is_edited {
            page.trouble = page.trouble.filter(|reason| *reason == Reason::Gone);
        }
        self.keeping.edited();
        let flips = mem::replace(&mut self.is_edited, is_edited) != is_edited;
        if is_edited {
            self.keeps_soon(cx);
        } else if flips {
            self.forgets(cx);
        }
        if flips {
            cx.notify();
        }
    }

    pub fn discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = cx.background_spawn({
            let (path, disk) = (self.path.clone(), Arc::clone(&self.disk));
            async move { disk.read_afresh(&path) }
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let Some(opened) = read.await else {
                return;
            };
            back_in(&this, handle, cx, |this, window, cx| {
                this.begins_anew(&opened, window, cx);
            });
        })
        .detach();
    }

    fn begins_anew(&mut self, opened: &Opened, window: &mut Window, cx: &mut Context<Self>) {
        let Body::Text(page) = &mut self.body else {
            return;
        };
        page.access = opened.access;
        page.trouble = None;
        page.is_left = false;
        let field = page.field.clone();
        self.contest.closes();
        self.stands_on(Basis::found(opened));
        let edits = Spans::between(&field.read(cx).text().to_string(), &opened.text);
        self.brings(&edits, window, cx);
        self.changed(cx);
        cx.notify();
    }
}

fn back_in(
    this: &WeakEntity<Document>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
    act: impl FnOnce(&mut Document, &mut Window, &mut Context<Document>),
) {
    let acts = |window: &mut Window, cx: &mut App| {
        this.update(cx, |this, cx| act(this, window, cx)).ok();
    };
    window.update(cx, |_, window, cx| acts(window, cx)).ok();
}
