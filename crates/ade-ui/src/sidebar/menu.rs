use ade_bridge::Health;
use ade_core::ProjectId;
use ade_project::Ground;
use ade_words as say;
use gpui_kit::Context;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;

use super::Sidebar;
use crate::{fill, ids, new_session, projects};

impl Sidebar {
    pub(super) fn project_menu(
        &self,
        project: ProjectId,
        stop: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let cockpit = self.cockpit.clone();
        let projects = self.cockpit.read(cx).state().projects();
        let at = projects
            .iter()
            .position(|known| known.id == project)
            .unwrap_or_default();
        let last = at + 1 >= projects.len();
        let health = self.cockpit.read(cx).hook_health(project);
        let ground = self.cockpit.read(cx).ground_of(project);
        let left_alone = ground
            .filter(|ground| ground.leaves_the_settings_alone())
            .cloned();
        Button::new(ids::project_menu(project))
            .ghost()
            .icon(IconName::Ellipsis)
            .text_color(fill::idle(cx))
            .tooltip(say::sidebar::project_actions())
            .tab_stop(stop)
            .dropdown_menu(move |menu, _, _| {
                let (start, up, down, remove, hooks, settings, mover) = (
                    cockpit.clone(),
                    cockpit.clone(),
                    cockpit.clone(),
                    cockpit.clone(),
                    cockpit.clone(),
                    cockpit.clone(),
                    cockpit.clone(),
                );
                menu.item(PopupMenuItem::new(say::commands::new_session()).on_click(
                    move |_, window, cx| {
                        new_session::open(&start, Some(project), window, cx);
                    },
                ))
                .item(
                    PopupMenuItem::new(say::sidebar::project_settings()).on_click(
                        move |_, _, cx| {
                            settings.update(cx, |cockpit, cx| cockpit.open_project(project, cx));
                        },
                    ),
                )
                .item(PopupMenuItem::new(say::sidebar::change_folder()).on_click(
                    move |_, window, cx| {
                        projects::find_again(&mover, project, window, cx);
                    },
                ))
                .separator()
                .item(
                    PopupMenuItem::new(say::sidebar::move_up())
                        .disabled(at == 0)
                        .on_click(move |_, _, cx| {
                            up.update(cx, |cockpit, cx| {
                                cockpit.move_project(project, at.saturating_sub(1), cx);
                            });
                        }),
                )
                .item(
                    PopupMenuItem::new(say::sidebar::move_down())
                        .disabled(last)
                        .on_click(move |_, _, cx| {
                            down.update(cx, |cockpit, cx| {
                                cockpit.move_project(project, at + 1, cx);
                            });
                        }),
                )
                .separator()
                .item(
                    PopupMenuItem::new(hooks_label(health, left_alone.as_ref()))
                        .checked(health == Some(Health::Installed))
                        .disabled(
                            left_alone.is_some()
                                || matches!(health, None | Some(Health::Unreadable)),
                        )
                        .on_click(move |_, _, cx| {
                            hooks.update(cx, |cockpit, cx| cockpit.install_hooks(project, cx));
                        }),
                )
                .separator()
                .item(
                    PopupMenuItem::new(say::sidebar::remove_from_usta())
                        .danger()
                        .on_click(move |_, window, cx| {
                            projects::confirm_removal(&remove, project, window, cx);
                        }),
                )
            })
    }
}

fn hooks_label(health: Option<Health>, left_alone: Option<&Ground>) -> &'static str {
    match health {
        Some(Health::Installed) => say::sidebar::hooks_installed(),
        _ if left_alone == Some(&Ground::LockedSettings) => say::sidebar::settings_are_read_only(),
        _ if left_alone.is_some() => say::sidebar::settings_are_a_link(),
        Some(Health::Missing | Health::Outdated) => say::sidebar::install_hooks(),
        Some(Health::Unreadable) => say::sidebar::hooks_unreadable(),
        None => say::sidebar::hooks_off(),
    }
}
