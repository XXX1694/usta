use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_files::tree::{Binned, NotMade, count_files, into_the_bin, out_of_the_bin, rename};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, AppContext as _, Context, SharedString, TestSupportExt, Window, div};

use super::Files;
use super::naming::about_a_name;
use crate::cockpit::{Does, FileMoved};
use crate::dialogs::{Question, Weight, ask};
use crate::editor::page::leaving;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;
use crate::{fill, ids};

const TOLD_STANDS: Duration = Duration::from_secs(10);
const MANY_FILES: usize = 20;

#[derive(Clone, Debug)]
pub(super) enum Deed {
    Created(PathBuf),
    Renamed { from: PathBuf, to: PathBuf },
    Binned(Binned),
}

pub(super) struct Told {
    words: SharedString,
    can_be_undone: bool,
}

pub(super) fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

pub(super) fn about(error: &NotMade) -> SharedString {
    match error {
        NotMade::Taken => say::code::one_is_here_already().into(),
        NotMade::BadName(why) => about_a_name(*why).unwrap_or_default().into(),
        NotMade::NoAccess => say::code::no_access_to_the_folder().into(),
        NotMade::Gone => say::code::it_is_not_there().into(),
        NotMade::Failed(error) => {
            tracing::warn!(%error, "a file of the tree was not changed");
            say::code::it_did_not_work().into()
        }
    }
}

impl Files {
    pub(super) fn is_named(&mut self, deed: Deed, window: &mut Window, cx: &mut Context<Self>) {
        self.naming = None;
        let (path, is_new_file) = match &deed {
            Deed::Created(path) => (path.clone(), path.is_file()),
            Deed::Renamed { from, to } => {
                self.tells_of_a_move(from, to, cx);
                (to.clone(), false)
            }
            Deed::Binned(_) => return,
        };
        self.model.shows(&path);
        self.last_deed = Some(deed);
        self.at = Some(path.clone());
        self.reads_again(cx);
        self.lays(cx);
        match is_new_file {
            true => self.opens(&path, false, cx),
            false => self.take_keyboard(window, cx),
        }
    }

    fn tells_of_a_move(&self, from: &Path, to: &Path, cx: &mut Context<Self>) {
        let moved = FileMoved {
            from: from.to_owned(),
            to: to.to_owned(),
        };
        self.cockpit.update(cx, |_, cx| cx.emit(moved));
    }

    pub fn moves_into(&mut self, path: &Path, folder: &Path, cx: &mut Context<Self>) {
        let to = folder.join(name_of(path));
        if to == path || folder.starts_with(path) {
            return;
        }
        let from = path.to_owned();
        let moved =
            cx.background_spawn(
                async move { rename(&from, &to).map(|()| Deed::Renamed { from, to }) },
            );
        self.does(moved, cx);
    }

    pub fn bins(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let hands = self.hands.get(path).into_iter().flatten();
        let editor = hands
            .filter(|hand| hand.does == Does::Edits)
            .map(|hand| hand.name.clone());
        let (editor, name) = (editor.last(), name_of(path));
        let is_unsaved = leaving::has_unsaved_under(path, cx);
        let path = path.to_owned();
        let counted = path.clone();
        let count = cx.background_spawn(async move {
            match counted.is_dir() {
                true => count_files(&counted, 1_000),
                false => 0,
            }
        });
        cx.spawn_in(window, async move |this, cx| {
            let count = count.await;
            let (title, note) = match (editor, is_unsaved, count) {
                (Some(who), ..) => (
                    say::code::bin_question(&name),
                    say::code::is_edited_right_now(who),
                ),
                (None, true, _) => (
                    say::code::bin_question(&name),
                    say::code::lost_unless_saved().to_owned(),
                ),
                (None, false, many) if many > MANY_FILES => (
                    say::code::bin_question_with_files(many, &name),
                    String::new(),
                ),
                _ => {
                    this.update(cx, |files, cx| files.bins_now(path, cx)).ok();
                    return;
                }
            };
            cx.update(|window, cx| {
                let question = Question {
                    title: title.into(),
                    note: note.into(),
                    answer: say::code::into_the_bin(),
                    weight: Weight::Usual,
                };
                ask(question, window, cx, move |_, cx| {
                    this.update(cx, |files, cx| files.bins_now(path.clone(), cx))
                        .ok();
                });
            })
            .ok();
        })
        .detach();
    }

    fn bins_now(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let binned = cx.background_spawn(async move { into_the_bin(&path).map(Deed::Binned) });
        self.does(binned, cx);
    }

    fn does(&mut self, deed: gpui_kit::Task<Result<Deed, NotMade>>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let deed = deed.await;
            this.update(cx, |files, cx| files.has_done(deed, cx)).ok();
        })
        .detach();
    }

    fn has_done(&mut self, deed: Result<Deed, NotMade>, cx: &mut Context<Self>) {
        match deed {
            Ok(deed) => {
                match &deed {
                    Deed::Binned(binned) => {
                        let words = say::code::in_the_bin(name_of(&binned.was));
                        self.tells(words, true, cx);
                    }
                    Deed::Renamed { from, to } => self.tells_of_a_move(from, to, cx),
                    Deed::Created(_) => {}
                }
                self.last_deed = Some(deed);
            }
            Err(error) => self.tells(about(&error), false, cx),
        }
        self.reads_again(cx);
    }

    fn tells(
        &mut self,
        words: impl Into<SharedString>,
        can_be_undone: bool,
        cx: &mut Context<Self>,
    ) {
        let goes = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TOLD_STANDS).await;
            this.update(cx, |files, cx| {
                files.told = None;
                cx.notify();
            })
            .ok();
        });
        let told = Told {
            words: words.into(),
            can_be_undone,
        };
        self.told = Some((told, goes));
        cx.notify();
    }

    pub fn undoes(&mut self, cx: &mut Context<Self>) {
        let Some(deed) = self.last_deed.take() else {
            return;
        };
        self.told = None;
        let undone = cx.background_spawn(async move {
            match &deed {
                Deed::Created(path) => into_the_bin(path).map(|_| deed.clone()),
                Deed::Renamed { from, to } => rename(to, from).map(|()| deed.clone()),
                Deed::Binned(binned) => out_of_the_bin(binned).map(|()| deed.clone()),
            }
        });
        cx.spawn(async move |this, cx| {
            let undone = undone.await;
            this.update(cx, |files, cx| files.has_undone(undone, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn has_undone(&mut self, undone: Result<Deed, NotMade>, cx: &mut Context<Self>) {
        match undone {
            Ok(Deed::Renamed { from, to }) => {
                self.tells_of_a_move(&to, &from, cx);
                self.at = Some(from);
            }
            Ok(Deed::Binned(binned)) => self.at = Some(binned.was),
            Ok(Deed::Created(_)) => {}
            Err(NotMade::Gone) => self.tells(say::code::not_in_the_bin(), false, cx),
            Err(error) => self.tells(about(&error), false, cx),
        }
        self.reads_again(cx);
    }

    pub(super) fn told_line(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let (told, _) = self.told.as_ref()?;
        let undo = told.can_be_undone.then(|| {
            Button::new(ids::FILES_UNDO)
                .label(say::code::take_back())
                .word(cx.theme().foreground, cx)
                .on_click(cx.listener(|files, _, _, cx| files.undoes(cx)))
        });
        let line = h_flex()
            .id(ids::FILES_TOLD)
            .flex_none()
            .h(size::ROW)
            .px(space::S5)
            .gap(space::S2)
            .type_note()
            .text_color(fill::idle(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(told.words.clone()),
            )
            .children(undo)
            .test_support();
        Some(line.into_any_element())
    }

    pub fn told(&self) -> Option<&SharedString> {
        self.told.as_ref().map(|(told, _)| &told.words)
    }
}
