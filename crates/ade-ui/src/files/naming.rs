use std::path::{Path, PathBuf};

use ade_files::tree::{BadName, NotMade, check_name, create_file, create_folder};
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, ScrollStrategy, SharedString, Subscription, Window,
};

use super::Files;
use super::acts::{Deed, about, name_of};
use super::model::{self, Folder, Kind};
use crate::editor::page::renames;

pub(super) struct Naming {
    place: model::Naming,
    is_folder: bool,
    pub(super) field: Entity<InputState>,
    pub(super) problem: Option<SharedString>,
    _hears: Subscription,
}

impl Naming {
    pub(super) fn place(&self) -> model::Naming {
        model::Naming {
            has_a_problem: self.problem.is_some(),
            ..self.place.clone()
        }
    }
}

pub(super) fn about_a_name(why: BadName) -> Option<&'static str> {
    match why {
        BadName::Empty => None,
        BadName::EndsWithASlash => Some(say::code::name_ends_with_a_slash()),
        BadName::LeadsAway => Some(say::code::name_leads_away()),
        BadName::TooLong => Some(say::code::name_too_long()),
    }
}

impl Files {
    pub fn names_a_new(
        &mut self,
        folder: &Path,
        is_folder: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if folder != self.model.root() {
            self.model.opens(folder, true);
            self.reads_what_is_wanted(cx);
        }
        self.names(folder, None, is_folder, window, cx);
    }

    pub fn names_anew(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let Some(folder) = path.parent().map(Path::to_owned) else {
            return;
        };
        self.names(&folder, Some(path.to_owned()), path.is_dir(), window, cx);
    }

    fn names(
        &mut self,
        folder: &Path,
        of: Option<PathBuf>,
        is_folder: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = of.as_deref().map(name_of).unwrap_or_default();
        let stem = match is_folder {
            true => name.len(),
            false => name.rfind('.').filter(|at| *at > 0).unwrap_or(name.len()),
        };
        let field = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let hears = cx.subscribe_in(
            &field,
            window,
            |files, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => files.checks_the_name(cx),
                InputEvent::PressEnter { .. } => files.takes_the_name(window, cx),
                InputEvent::Blur => files.names_no_more(cx),
                InputEvent::Focus => {}
            },
        );
        field.update(cx, |field, cx| {
            field.focus(window, cx);
            field.set_selected_range(0..stem, cx);
        });
        self.naming = Some(Naming {
            place: model::Naming {
                folder: folder.to_owned(),
                of,
                has_a_problem: false,
            },
            is_folder,
            field,
            problem: None,
            _hears: hears,
        });
        self.lays(cx);
        let at = self.rows.iter().position(|row| row.kind == Kind::Naming);
        if let Some(at) = at {
            self.scroll.scroll_to_item(at, ScrollStrategy::Nearest);
        }
    }

    pub(super) fn names_no_more(&mut self, cx: &mut Context<Self>) {
        if self.naming.take().is_some() {
            self.lays(cx);
        }
    }

    pub(super) fn has_lost(&self, naming: &Naming) -> bool {
        let folder = self.model.folder(&naming.place.folder);
        let (Some(of), Some(Folder::Read(entries))) = (&naming.place.of, folder) else {
            return false;
        };
        !entries.iter().any(|entry| entry.path == *of)
    }

    fn is_taken(&self, naming: &Naming, name: &str) -> bool {
        let Some(Folder::Read(entries)) = self.model.folder(&naming.place.folder) else {
            return false;
        };
        let itself = naming.place.of.as_deref();
        let mut others = entries
            .iter()
            .filter(|entry| Some(entry.path.as_path()) != itself);
        others.any(|entry| entry.name.to_lowercase() == name.to_lowercase())
    }

    fn checks_the_name(&mut self, cx: &mut Context<Self>) {
        let Some(naming) = &self.naming else {
            return;
        };
        let name = naming.field.read(cx).value().to_string();
        let problem: Option<SharedString> = match check_name(&name) {
            Err(BadName::EndsWithASlash) => None,
            Err(why) => about_a_name(why).map(Into::into),
            Ok(()) if self.is_taken(naming, &name) => Some(about(&NotMade::Taken)),
            Ok(()) => None,
        };
        self.has_a_problem(problem, cx);
    }

    fn has_a_problem(&mut self, problem: Option<SharedString>, cx: &mut Context<Self>) {
        if let Some(naming) = self.naming.as_mut().filter(|it| it.problem != problem) {
            naming.problem = problem;
            self.lays(cx);
        }
    }

    fn takes_the_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(naming) = &self.naming else {
            return;
        };
        let name = naming.field.read(cx).value().to_string();
        if let Err(why) = check_name(&name) {
            let problem = about_a_name(why).map(Into::into);
            return self.has_a_problem(problem, cx);
        }
        let (place, is_folder) = (naming.place.clone(), naming.is_folder);
        let folder = place.folder;
        let made = match place.of {
            Some(from) => {
                let to = folder.join(name);
                let renamed = renames(from.clone(), to.clone(), cx);
                cx.background_spawn(async move {
                    renamed.await?;
                    Ok(Deed::Renamed { from, to })
                })
            }
            None => cx.background_spawn(async move {
                match is_folder {
                    true => create_folder(&folder, &name).map(Deed::Created),
                    false => create_file(&folder, &name).map(Deed::Created),
                }
            }),
        };
        cx.spawn_in(window, async move |this, cx| {
            let made = made.await;
            cx.update(|window, cx| {
                this.update(cx, |files, cx| match made {
                    Ok(deed) => files.is_named(deed, window, cx),
                    Err(error) => files.has_a_problem(Some(about(&error)), cx),
                })
                .ok();
            })
            .ok();
        })
        .detach();
    }

    pub fn name_in_question(&self, cx: &App) -> Option<(String, Option<SharedString>)> {
        let naming = self.naming.as_ref()?;
        let name = naming.field.read(cx).value().to_string();
        Some((name, naming.problem.clone()))
    }
}
