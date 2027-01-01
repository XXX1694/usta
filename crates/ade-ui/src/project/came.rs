use std::path::Path;

use ade_bridge::{Does, Installer, Step};
use ade_core::{Project, ProjectId};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, SharedString, TestSupportExt, div};

use super::ProjectView;
use crate::format::home_path;
use crate::ids;
use crate::page::Leaf;
use crate::tokens::{Type, space};
use crate::words::Words as _;

fn named(path: &Path, root: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(inside) => inside.display().to_string(),
        Err(_) => home_path(path),
    }
}

pub(crate) fn told_of_what_came(root: &Path, wrote: &[Step]) -> Option<String> {
    let settings = Installer::settings_path(root);
    let folder = settings.parent();
    let of_the_settings = wrote.iter().find(|step| step.path == settings);
    let of_the_settings = of_the_settings.and_then(|step| {
        let file = named(&step.path, root);
        match step.does {
            Does::Makes => Some(say::project::usta_made(file)),
            Does::Changes => Some(say::project::usta_wrote_into(file)),
            Does::Trims | Does::GivesBack | Does::Removes => None,
        }
    });
    let is_of_git = |step: &&Step| {
        let writes = matches!(step.does, Does::Makes | Does::Changes);
        writes && step.path != settings && Some(step.path.as_path()) != folder
    };
    let of_git = wrote.iter().find(is_of_git);
    let of_git = of_git.map(|step| say::project::and_hid_it(named(&step.path, root)));
    let mut said: Vec<String> = of_the_settings.into_iter().chain(of_git).collect();
    if said.is_empty() {
        return None;
    }
    said.push(say::project::out_again_by().to_owned());
    Some(said.join(" "))
}

impl ProjectView {
    pub(super) fn what_came(
        &mut self,
        project: &Project,
        leaf: Leaf,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let view = self.cockpit.read(cx);
        let wrote = view.what_usta_wrote_into(project.id)?;
        let said: SharedString = told_of_what_came(&project.root, wrote)?.into();
        self.told_of = Some(project.id);
        let line = div()
            .id(ids::PROJECT_USTA_WROTE)
            .w_full()
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .aria_label(said.clone())
            .child(said)
            .test_support();
        Some(leaf.row(line).pt(space::S5))
    }

    pub(super) fn has_seen_what_came(&mut self, cx: &mut Context<Self>) {
        let Some(told) = self.told_of.filter(|told| self.shown(cx) != Some(*told)) else {
            return;
        };
        self.told_of = None;
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.has_seen_what_usta_wrote_into(told, cx);
        });
    }

    pub(super) fn stays_out(
        &self,
        project: ProjectId,
        leaf: Leaf,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if !self.cockpit.read(cx).was_taken_out_of(project) {
            return None;
        }
        let cockpit = self.cockpit.clone();
        let again = Button::new(ids::PROJECT_INSTALL_HOOKS)
            .label(say::trouble::install_hooks())
            .word(cx.theme().foreground, cx)
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.install_hooks(project, cx));
            });
        let said = div()
            .id(ids::PROJECT_STAYS_OUT)
            .flex_1()
            .min_w_0()
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .aria_label(say::project::stays_out())
            .child(say::project::stays_out())
            .test_support();
        let line = h_flex()
            .w_full()
            .items_start()
            .gap(space::S4)
            .child(said)
            .child(div().flex_none().child(again));
        Some(leaf.row(line).pt(space::S5))
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use ade_bridge::{Does, Step};

    use super::told_of_what_came;

    fn step(path: &str, does: Does) -> Step {
        Step {
            path: PathBuf::from(path),
            does,
        }
    }

    #[test]
    fn a_new_file_and_its_line_in_git_are_named_by_their_place_in_the_project() {
        let wrote = [
            step("/work/shop/.claude", Does::Makes),
            step("/work/shop/.claude/settings.local.json", Does::Makes),
            step("/work/shop/.git/info/exclude", Does::Changes),
        ];
        let said = told_of_what_came(Path::new("/work/shop"), &wrote).unwrap();
        assert_eq!(
            said,
            "Usta made .claude/settings.local.json for its hooks. \
             One line in .git/info/exclude keeps it out of git. \
             Settings → Projects → Remove… takes it all out again."
        );
    }

    #[test]
    fn a_file_of_the_person_is_said_to_be_added_to_and_nothing_is_said_of_git_untouched() {
        let wrote = [step(
            "/work/shop/.claude/settings.local.json",
            Does::Changes,
        )];
        let said = told_of_what_came(Path::new("/work/shop"), &wrote).unwrap();
        assert_eq!(
            said,
            "Usta added its hooks to .claude/settings.local.json; the rest of the file is as it \
             was. Settings → Projects → Remove… takes it all out again."
        );
        assert_eq!(told_of_what_came(Path::new("/work/shop"), &[]), None);
    }

    #[test]
    fn a_line_in_a_git_folder_that_lies_elsewhere_is_named_by_its_whole_path() {
        let wrote = [
            step("/work/copy/.claude/settings.local.json", Does::Makes),
            step("/work/shop/.git/info/exclude", Does::Makes),
        ];
        let said = told_of_what_came(Path::new("/work/copy"), &wrote).unwrap();
        assert!(
            said.contains("One line in /work/shop/.git/info/exclude keeps"),
            "{said}"
        );
    }
}
