use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::{Access, Create, Form, Found, Kept, Opened, Refused, Save, create, open, save};
use ade_project::knowledge::Owner;
use ade_words as say;
use ade_words::figures::grouped;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, SharedString, TestSupportExt, Window, div};

use super::{Opens, ProjectView};
use crate::fill;
use crate::format::home_path;
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, press, radius, space};
use crate::words::Words as _;

const KEPT: &str = "versions";
const JSON: &str = "json";

#[derive(Clone, Debug, PartialEq, Eq)]
enum Said {
    Saved,
    ChangedOutside,
    Failed(String),
}

pub(super) struct FilePage {
    opens: Opens,
    text: Entity<TextareaState>,
    opened: Option<Opened>,
    only_read: Option<String>,
    said: Option<Said>,
    has_moved: bool,
    is_saving: bool,
    is_new: bool,
}

impl FilePage {
    pub(super) fn can_be_written(&self) -> bool {
        self.only_read.is_none() && (self.opened.is_some() || self.is_new)
    }
}

fn why_only_read(owner: &Owner) -> Option<String> {
    match owner {
        Owner::Plugin(name) => Some(say::knowledge::from_the_plugin(name)),
        Owner::Organization => Some(say::knowledge::set_by_your_organization().to_owned()),
        Owner::Usta => Some(say::knowledge::usta_adds_this().to_owned()),
        Owner::Mine | Owner::Project | Owner::MineHere => None,
    }
}

fn with_a_line(mut text: String, line: Option<String>) -> String {
    let Some(line) = line else {
        return text;
    };
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&line);
    text.push('\n');
    text
}

fn is_private(file: &Path) -> bool {
    ade_git::is_private(&file.to_string_lossy())
}

fn bad_line(file: &Path, text: &str) -> Option<usize> {
    let is_json = file.extension().is_some_and(|kind| kind == JSON);
    let read = is_json.then(|| serde_json::from_str::<serde_json::Value>(text));
    read?.err().map(|error| error.line())
}

impl ProjectView {
    pub(super) fn open_knowledge(
        &mut self,
        opens: Opens,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = cx.new(|cx| TextareaState::new(window, cx).auto_grow(12, 200));
        cx.subscribe(&text, |this, _, event: &InputEvent, cx| {
            if let (InputEvent::Change, Some(page)) = (event, &mut this.forms.knowledge.file) {
                page.has_moved = true;
                page.said = page
                    .said
                    .take()
                    .filter(|said| *said == Said::ChangedOutside);
                cx.notify();
            }
        })
        .detach();
        let known = opens.text.clone();
        let file = opens.file.clone();
        self.forms.knowledge.file = Some(FilePage {
            only_read: why_only_read(&opens.owner),
            opens,
            text,
            opened: None,
            said: None,
            has_moved: false,
            is_saving: false,
            is_new: false,
        });
        match (known, file) {
            (Some(known), _) => self.show_text(known, window, cx),
            (None, Some(file)) => self.read_knowledge(file, window, cx),
            (None, None) => {}
        }
        cx.notify();
    }

    fn show_text(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(page) = &mut self.forms.knowledge.file else {
            return;
        };
        page.text
            .update(cx, |state, cx| state.set_value(text, window, cx));
        page.has_moved = false;
        cx.notify();
    }

    fn read_knowledge(&mut self, file: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let read = {
            let file = file.clone();
            cx.background_spawn(async move { open(&file) })
        };
        cx.spawn_in(window, async move |this, cx| {
            let read = read.await;
            this.update_in(cx, |this, window, cx| {
                let is_shown = |page: &&mut FilePage| page.opens.file.as_ref() == Some(&file);
                let Some(page) = this.forms.knowledge.file.as_mut().filter(is_shown) else {
                    return;
                };
                let text = match read {
                    Ok(Found::Text(opened)) => {
                        if opened.access != Access::Free && page.only_read.is_none() {
                            page.only_read = Some(say::knowledge::only_to_be_read().to_owned());
                        }
                        let text = opened.text.to_string();
                        page.opened = Some(opened);
                        page.said = None;
                        text
                    }
                    Ok(Found::Missing) if page.opens.adds.is_some() => {
                        page.is_new = true;
                        String::new()
                    }
                    Ok(_) => {
                        page.only_read = Some(say::knowledge::unreadable().to_owned());
                        String::new()
                    }
                    Err(error) => {
                        page.said = Some(Said::Failed(error.to_string()));
                        String::new()
                    }
                };
                let added = page.opens.adds.take();
                let has_added = added.is_some();
                this.show_text(with_a_line(text, added), window, cx);
                if let (Some(page), true) = (&mut this.forms.knowledge.file, has_added) {
                    page.has_moved = true;
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn save_knowledge(&mut self, cx: &mut Context<Self>) {
        let home = self.cockpit.read(cx).data_home();
        let Some(page) = &mut self.forms.knowledge.file else {
            return;
        };
        let (Some(file), opened) = (page.opens.file.clone(), page.opened.clone()) else {
            return;
        };
        if !page.can_be_written() || page.is_saving {
            return;
        }
        let text = page.text.read(cx).value().to_string();
        if let Some(line) = bad_line(&file, &text) {
            page.said = Some(Said::Failed(say::knowledge::not_valid_json(grouped(line))));
            cx.notify();
            return;
        }
        page.is_saving = true;
        let versions = home.unwrap_or_else(std::env::temp_dir).join(KEPT);
        let written: Arc<str> = text.into();
        let saving = {
            let (file, text) = (file.clone(), Arc::clone(&written));
            cx.background_spawn(async move {
                let kept = Kept::new(versions, is_private);
                let Some(opened) = opened else {
                    let ask = Create {
                        path: &file,
                        text: &text,
                        form: &Form::default(),
                        like: None,
                    };
                    return create(&ask, &kept);
                };
                let ask = Save {
                    path: &file,
                    text: &text,
                    form: &opened.form,
                    over: &opened.stamp,
                    in_place: false,
                };
                save(&ask, &kept).map(|saved| saved.stamp)
            })
        };
        cx.spawn(async move |this, cx| {
            let saved = saving.await;
            this.update(cx, |this, cx| {
                let is_shown = |page: &&mut FilePage| page.opens.file.as_ref() == Some(&file);
                if let Some(page) = this.forms.knowledge.file.as_mut().filter(is_shown) {
                    page.is_saving = false;
                    page.said = Some(match saved {
                        Ok(stamp) => {
                            page.is_new = false;
                            page.opened = Some(match page.opened.take() {
                                Some(opened) => Opened {
                                    stamp,
                                    text: Arc::clone(&written),
                                    ..opened
                                },
                                None => Opened {
                                    stamp,
                                    text: Arc::clone(&written),
                                    form: Form::default(),
                                    access: Access::Free,
                                    leads_to: None,
                                },
                            });
                            page.has_moved = *page.text.read(cx).value() != *written;
                            Said::Saved
                        }
                        Err(Refused::Changed(_) | Refused::Gone) => Said::ChangedOutside,
                        Err(refused) => Said::Failed(refused.to_string()),
                    });
                }
                this.look_at_knowledge(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn take_theirs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.forms.knowledge.file.as_ref();
        if let Some(file) = page.and_then(|page| page.opens.file.clone()) {
            self.read_knowledge(file, window, cx);
        }
    }

    fn keep_mine(&mut self, cx: &mut Context<Self>) {
        let page = self.forms.knowledge.file.as_ref();
        let Some(file) = page.and_then(|page| page.opens.file.clone()) else {
            return;
        };
        let read = cx.background_spawn(async move { open(&file) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                if let (Ok(Found::Text(now)), Some(page)) = (read, &mut this.forms.knowledge.file) {
                    page.opened = Some(now);
                    this.save_knowledge(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn close_knowledge(&mut self, cx: &mut Context<Self>) {
        self.forms.knowledge.file = None;
        self.look_at_knowledge(cx);
        cx.notify();
    }
}

pub(super) fn page_of(page: &FilePage, leaf: Leaf, cx: &Context<ProjectView>) -> AnyElement {
    let theme = cx.theme();
    let is_kept = !page.can_be_written();
    let is_raced = page.said == Some(Said::ChangedOutside);
    let back = Button::new(ids::KNOWLEDGE_BACK)
        .icon(IconName::ArrowLeft)
        .label(say::knowledge::back())
        .word(theme.muted_foreground, cx)
        .on_click(cx.listener(|this, _, _, cx| this.close_knowledge(cx)));
    let place = page.opens.file.as_deref().map(home_path);
    let goes_to = page
        .opened
        .as_ref()
        .and_then(|opened| opened.leads_to.as_deref());
    let goes_to = goes_to.map(|file| say::knowledge::leads_to(home_path(file)));
    let told = [page.only_read.clone(), goes_to].into_iter().flatten();
    let head = v_flex()
        .w_full()
        .child(h_flex().ml(-press::PAD).child(back))
        .child(
            div()
                .type_title()
                .truncate()
                .child(SharedString::from(page.opens.name.clone())),
        )
        .children(place.map(|place| page::hint(place, cx).truncate()))
        .children(told.map(|said| page::hint(said, cx)));
    let text = div()
        .id(ids::KNOWLEDGE_TEXT)
        .w_full()
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .p(space::S3)
        .child(
            Textarea::new(&page.text)
                .aria_label(page.opens.name.clone())
                .appearance(false)
                .readonly(is_kept)
                .type_code(),
        )
        .test_support();
    let said = page.said.as_ref().map(|said| {
        let (said, ink) = match said {
            Said::Saved => (
                say::knowledge::new_sessions_see_it().to_owned(),
                theme.muted_foreground,
            ),
            Said::ChangedOutside => (say::knowledge::changed_outside().to_owned(), theme.danger),
            Said::Failed(why) => (why.clone(), theme.danger),
        };
        page::remark(leaf, ids::KNOWLEDGE_NOTE, said, ink)
    });
    let actions = h_flex()
        .gap(space::S2)
        .when(is_raced, |row| {
            row.child(
                Button::new(ids::KNOWLEDGE_THEIRS)
                    .label(say::knowledge::take_theirs())
                    .word(theme.foreground, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.take_theirs(window, cx))),
            )
            .child(
                Button::new(ids::KNOWLEDGE_MINE)
                    .label(say::knowledge::keep_mine())
                    .word(theme.foreground, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.keep_mine(cx))),
            )
        })
        .when(!is_raced, |row| {
            let is_idle = !page.has_moved || page.is_saving;
            row.child(
                Button::new(ids::KNOWLEDGE_SAVE)
                    .label(say::common::save())
                    .commit(is_idle, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.save_knowledge(cx))),
            )
        });
    v_flex()
        .w_full()
        .child(leaf.row(None, head).pt(space::S6))
        .child(leaf.row(None, text).pt(space::S4))
        .children(said)
        .when(!is_kept, |body| {
            body.child(leaf.row(None, actions).pt(space::S4))
        })
        .into_any_element()
}
