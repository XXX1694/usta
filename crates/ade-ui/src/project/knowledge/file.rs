use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::{
    Access, Create, Form, Found, Kept, Opened, Refused, Save, Stamp, create, open, save,
};
use ade_project::knowledge::Owner;
use ade_words as say;
use ade_words::figures::grouped;
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Window};

use super::{Fields, Opens, ProjectView};
use crate::tokens::leaf;

const KEPT: &str = "versions";
const JSON: &str = "json";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Said {
    Saved,
    ChangedOutside,
    DraftIsBack,
    Failed(String),
}

pub(super) struct Draft {
    text: String,
    opened: Option<Opened>,
}

pub(super) struct FilePage {
    pub(super) opens: Opens,
    pub(super) text: Entity<TextareaState>,
    pub(super) rows: Option<usize>,
    pub(super) opened: Option<Opened>,
    pub(super) only_read: Option<String>,
    pub(super) said: Option<Said>,
    pub(super) has_moved: bool,
    pub(super) is_saving: bool,
    pub(super) is_new: bool,
}

impl FilePage {
    pub(super) fn can_be_written(&self) -> bool {
        self.only_read.is_none() && (self.opened.is_some() || self.is_new)
    }

    pub(super) fn fits(&mut self, window: &Window, cx: &mut App) {
        let free = window.viewport_size().height - leaf::AROUND_A_FIELD;
        let rows = (free / leaf::FIELD_LINE).max(0.) as usize;
        let rows = rows.max(leaf::FIELD_LEAST);
        if self.rows.replace(rows) == Some(rows) {
            return;
        }
        let least = rows.min(leaf::FIELD_TALL);
        let text = self.text.clone();
        text.update(cx, |text, cx| text.set_auto_grow(least, rows, cx));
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
    if text.lines().any(|known| known == line) {
        return text;
    }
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

fn as_written(before: Option<Opened>, stamp: Stamp, written: &Arc<str>) -> Opened {
    let text = Arc::clone(written);
    match before {
        Some(opened) => Opened {
            stamp,
            text,
            ..opened
        },
        None => Opened {
            stamp,
            text,
            form: Form::default(),
            access: Access::Free,
            leads_to: None,
        },
    }
}

impl Fields {
    fn settle_the_draft(&mut self, file: &Path, stamp: &Stamp, written: &Arc<str>) {
        let Some(draft) = self.drafts.remove(file) else {
            return;
        };
        if draft.text == **written {
            return;
        }
        let opened = Some(as_written(draft.opened, stamp.clone(), written));
        self.drafts
            .insert(file.to_path_buf(), Draft { opened, ..draft });
    }
}

impl ProjectView {
    pub(super) fn open_knowledge(
        &mut self,
        opens: Opens,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = cx.new(|cx| TextareaState::new(window, cx));
        cx.subscribe(&text, |this, _, event: &InputEvent, cx| {
            if let (InputEvent::Change, Some(page)) = (event, &mut this.forms.knowledge.file) {
                page.has_moved = true;
                let stays = |said: &Said| matches!(said, Said::ChangedOutside | Said::DraftIsBack);
                page.said = page.said.take().filter(stays);
                cx.notify();
            }
        })
        .detach();
        let known = opens.text.clone();
        let file = opens.file.clone();
        self.leave_the_page(cx);
        self.forms.knowledge.file = Some(FilePage {
            only_read: why_only_read(&opens.owner),
            opens,
            text,
            rows: None,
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
                if !this
                    .forms
                    .knowledge
                    .file
                    .as_mut()
                    .is_some_and(|page| is_shown(&page))
                {
                    return;
                }
                let draft = this.forms.knowledge.drafts.remove(&file);
                let has_draft = draft.is_some();
                let Some(page) = this.forms.knowledge.file.as_mut() else {
                    return;
                };
                let text = match read {
                    Ok(Found::Text(opened)) => {
                        if opened.access != Access::Free && page.only_read.is_none() {
                            page.only_read = Some(say::knowledge::only_to_be_read().to_owned());
                        }
                        let text = opened.text.to_string();
                        page.opened = Some(opened);
                        page.is_new = false;
                        page.said = None;
                        text
                    }
                    Ok(Found::Missing) if page.opens.adds.is_some() || has_draft || page.is_new => {
                        page.is_new = true;
                        page.said = None;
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
                let text = match draft {
                    Some(draft) => {
                        page.is_new = draft.opened.is_none();
                        page.opened = draft.opened;
                        draft.text
                    }
                    None => text,
                };
                let added = page.opens.adds.take();
                let has_moved = added.is_some() || has_draft;
                this.show_text(with_a_line(text, added), window, cx);
                if let (Some(page), true) = (&mut this.forms.knowledge.file, has_moved) {
                    page.has_moved = true;
                    page.said = has_draft.then_some(Said::DraftIsBack);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn save_knowledge(&mut self, cx: &mut Context<Self>) {
        let home = self.cockpit.read(cx).data_home();
        let looked = self.forms.knowledge.looked.as_deref();
        let memory = looked.map(|looked| looked.memory.folder.clone());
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
        let is_a_note = memory.is_some_and(|memory| file.starts_with(memory));
        let is_closed: fn(&Path) -> bool = match is_a_note {
            true => |_| true,
            false => is_private,
        };
        page.is_saving = true;
        let versions = home.unwrap_or_else(std::env::temp_dir).join(KEPT);
        let written: Arc<str> = text.into();
        let saving = {
            let (file, text) = (file.clone(), Arc::clone(&written));
            cx.background_spawn(async move {
                let kept = Kept::new(versions, is_closed);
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
                let fields = &mut this.forms.knowledge;
                if let Ok(stamp) = &saved {
                    fields.settle_the_draft(&file, stamp, &written);
                }
                let is_shown = |page: &&mut FilePage| page.opens.file.as_ref() == Some(&file);
                if let Some(page) = fields.file.as_mut().filter(is_shown) {
                    page.is_saving = false;
                    page.said = Some(match saved {
                        Ok(stamp) => {
                            page.is_new = false;
                            page.opened = Some(as_written(page.opened.take(), stamp, &written));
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

    pub(super) fn take_theirs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.forms.knowledge.file.as_ref();
        if let Some(file) = page.and_then(|page| page.opens.file.clone()) {
            self.read_knowledge(file, window, cx);
        }
    }

    pub(super) fn keep_mine(&mut self, cx: &mut Context<Self>) {
        let page = self.forms.knowledge.file.as_ref();
        let Some(file) = page.and_then(|page| page.opens.file.clone()) else {
            return;
        };
        let read = cx.background_spawn(async move { open(&file) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                let Some(page) = &mut this.forms.knowledge.file else {
                    return;
                };
                match read {
                    Ok(Found::Text(now)) => page.opened = Some(now),
                    Ok(Found::Missing) => {
                        page.opened = None;
                        page.is_new = true;
                    }
                    _ => return,
                }
                this.save_knowledge(cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn leave_the_page(&mut self, cx: &mut Context<Self>) {
        let fields = &mut self.forms.knowledge;
        let Some(page) = fields.file.take().filter(|page| page.has_moved) else {
            return;
        };
        if let Some(file) = page.opens.file {
            let draft = Draft {
                text: page.text.read(cx).value().to_string(),
                opened: page.opened,
            };
            fields.drafts.insert(file, draft);
        }
    }

    pub fn close_knowledge(&mut self, cx: &mut Context<Self>) {
        self.leave_the_page(cx);
        self.look_at_knowledge(cx);
        cx.notify();
    }
}
