use std::path::PathBuf;

use ade_core::ProjectId;
use ade_project::{Document, Draft, KitKind, ProjectError, drafts};
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Task};

use super::Cockpit;
use super::setup::Saved;
use crate::trash::Trash;

impl Cockpit {
    pub fn add_from_library(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        cx: &mut Context<Self>,
    ) {
        self.change_setup(
            project,
            move |place| match place.library() {
                Some(library) => library.copy_into(kind, &name, &place.kit()),
                None => Ok(()),
            },
            cx,
        );
    }

    pub fn looks_at_a_kit_link(
        &self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        cx: &App,
    ) -> Task<bool> {
        let place = self.place(project);
        cx.background_spawn(
            async move { place.is_some_and(|place| place.kit().is_a_link(kind, &name)) },
        )
    }

    pub fn remove_from_kit(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let trash = Trash::of(cx);
        self.change_setup(
            project,
            move |place| {
                let removed = place.kit().remove(kind, &name, |gone| trash.take(gone));
                removed.map_err(not_deleted)
            },
            cx,
        );
    }

    pub fn save_kit_items(
        &mut self,
        project: ProjectId,
        kind: KitKind,
        documents: Vec<Document>,
        replaced: Option<String>,
        keep_in_library: bool,
        cx: &mut Context<Self>,
    ) -> Saved {
        self.change_setup(
            project,
            move |place| {
                let kit = place.kit();
                match (&replaced, documents.first()) {
                    (Some(old), Some(new)) => kit.rename(kind, old, &new.name)?,
                    _ => {
                        if let Some(known) = documents.iter().find(|new| kit.has(kind, &new.name)) {
                            return Err(ProjectError::Invalid(match kind {
                                KitKind::Agent => say::project::agent_exists(&known.name),
                                KitKind::Skill => say::project::skill_exists(&known.name),
                            }));
                        }
                    }
                }
                for document in &documents {
                    kit.write(kind, document)?;
                    if let Some(library) = place.library().filter(|_| keep_in_library) {
                        library.write(kind, document)?;
                    }
                }
                Ok(())
            },
            cx,
        )
    }

    pub fn read_kit_item(
        &self,
        project: ProjectId,
        kind: KitKind,
        name: String,
        from_library: bool,
        cx: &mut Context<Self>,
    ) -> Task<Result<Document, String>> {
        let place = self.place(project);
        cx.background_spawn(async move {
            let place = place.ok_or_else(|| say::cockpit::project_was_removed().to_owned())?;
            let kit = if from_library {
                place
                    .library()
                    .ok_or_else(|| say::cockpit::ustas_data_folder_is().to_owned())?
            } else {
                place.kit()
            };
            kit.read(kind, &name).map_err(|error| error.to_string())
        })
    }

    pub fn prompt_drafts(
        &self,
        project: ProjectId,
        folder: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<Vec<Draft>, String>> {
        let taken: Vec<String> = self
            .setup(project)
            .map(|setup| {
                setup
                    .kit
                    .iter()
                    .filter(|item| item.kind == KitKind::Skill)
                    .map(|item| item.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        cx.background_spawn(
            async move { drafts(&folder, &taken).map_err(|error| error.to_string()) },
        )
    }
}

fn not_deleted(error: ProjectError) -> ProjectError {
    let why = match error {
        ProjectError::Unwritable { source, .. } => source.to_string(),
        other => other.to_string(),
    };
    ProjectError::Invalid(say::rule::not_deleted(why))
}
