use std::path::PathBuf;

use ade_core::ProjectId;
use ade_project::knowledge::{forget, keep_quiet};
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;
use crate::trash::Trash;

impl Cockpit {
    pub fn keep_clash_quiet(
        &self,
        project: ProjectId,
        mark: String,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let home = self.home();
        cx.background_spawn(async move {
            let Some(home) = home else {
                return;
            };
            if let Err(error) = keep_quiet(&home, &project.to_string(), &mark) {
                tracing::warn!(%error, "a hidden remark could not be kept");
            }
        })
    }

    pub fn forget_note(
        &self,
        folder: PathBuf,
        file: PathBuf,
        cx: &mut Context<Self>,
    ) -> Task<Result<(), String>> {
        let trash = Trash::of(cx);
        cx.background_spawn(async move {
            forget(&folder, &file, |file| trash.take(file)).map_err(|error| error.to_string())
        })
    }
}
