use ade_bridge::Health;
use ade_core::ProjectId;
use gpui_kit::Context;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;

use super::Sidebar;
use crate::{fill, ids, new_session, projects};

const MORE: &str = "Project actions";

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
        Button::new(ids::project_menu(project))
            .ghost()
            .icon(IconName::Ellipsis)
            .text_color(fill::idle(cx))
            .tooltip(MORE)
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
                menu.item(
                    PopupMenuItem::new("New session").on_click(move |_, window, cx| {
                        new_session::open(&start, Some(project), window, cx);
                    }),
                )
                .item(
                    PopupMenuItem::new("Project settings").on_click(move |_, _, cx| {
                        settings.update(cx, |cockpit, cx| cockpit.open_project(project, cx));
                    }),
                )
                .item(
                    PopupMenuItem::new("Change folder…").on_click(move |_, window, cx| {
                        projects::find_again(&mover, project, window, cx);
                    }),
                )
                .separator()
                .item(
                    PopupMenuItem::new("Move up")
                        .disabled(at == 0)
                        .on_click(move |_, _, cx| {
                            up.update(cx, |cockpit, cx| {
                                cockpit.move_project(project, at.saturating_sub(1), cx);
                            });
                        }),
                )
                .item(
                    PopupMenuItem::new("Move down")
                        .disabled(last)
                        .on_click(move |_, _, cx| {
                            down.update(cx, |cockpit, cx| {
                                cockpit.move_project(project, at + 1, cx);
                            });
                        }),
                )
                .separator()
                .item(
                    PopupMenuItem::new(hooks_label(health))
                        .checked(health == Some(Health::Installed))
                        .disabled(matches!(health, None | Some(Health::Unreadable)))
                        .on_click(move |_, _, cx| {
                            hooks.update(cx, |cockpit, cx| cockpit.install_hooks(project, cx));
                        }),
                )
                .separator()
                .item(PopupMenuItem::new("Remove from Usta…").danger().on_click(
                    move |_, window, cx| {
                        projects::confirm_removal(&remove, project, window, cx);
                    },
                ))
            })
    }
}

fn hooks_label(health: Option<Health>) -> &'static str {
    match health {
        Some(Health::Installed) => "Claude Code hooks installed",
        Some(Health::Missing | Health::Outdated) => "Install Claude Code hooks",
        Some(Health::Unreadable) => "Claude Code settings cannot be read",
        None => "Claude Code hooks are off",
    }
}
