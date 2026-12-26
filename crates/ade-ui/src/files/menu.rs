use std::path::{Path, PathBuf};

use ade_words as say;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::{App, ClipboardItem, Context, Entity, Window};

use super::Files;
use crate::editor::page::leaving;
use crate::editor::page::outside::{self, opens_outside};
use crate::outside::Outside;

pub(crate) fn past_versions(path: &Path) -> PopupMenuItem {
    let path = path.to_owned();
    PopupMenuItem::new(say::commands::past_versions()).on_click(move |_, window, cx| {
        if let Some(page) = leaving::page(cx) {
            page.update(cx, |page, cx| page.shows_past_of_a_file(&path, window, cx));
        }
    })
}

fn programs(menu: PopupMenu, path: &Path, cx: &App) -> PopupMenu {
    let entry = |label: &'static str, with: Option<Outside>| {
        let path = path.to_owned();
        PopupMenuItem::new(label).on_click(move |_, window, cx| {
            opens_outside(with.clone(), &path, window, cx);
        })
    };
    let found = outside::programs(cx);
    let is_empty = found.is_empty();
    let menu = found.into_iter().fold(menu, |menu, outside| {
        menu.item(entry(outside.known.name, Some(outside)))
    });
    let menu = if is_empty { menu } else { menu.separator() };
    menu.item(entry(say::code::default_app(), None))
}

pub(super) fn menu(
    files: &Entity<Files>,
    path: &Path,
    is_folder: bool,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
    let (files, path) = (files.clone(), path.to_owned());
    move |menu, window, cx| {
        type Run = fn(&mut Files, &Path, &mut Window, &mut Context<Files>);
        let entry = |label: &'static str, run: Run| {
            let (files, path) = (files.clone(), path.clone());
            PopupMenuItem::new(label).on_click(move |_, window, cx| {
                files.update(cx, |files, cx| run(files, &path, window, cx));
            })
        };
        let new_file: Run = |files, path, window, cx| {
            let folder = files.folder_of(path);
            files.names_a_new(&folder, false, window, cx);
        };
        let new_folder: Run = |files, path, window, cx| {
            let folder = files.folder_of(path);
            files.names_a_new(&folder, true, window, cx);
        };
        let menu = match is_folder {
            true => menu,
            false => menu
                .item(entry(say::code::open(), |files, path, _, cx| {
                    files.opens(path, false, cx);
                }))
                .submenu(say::code::open_in_dots(), window, cx, {
                    let path = path.clone();
                    move |menu, _, cx| programs(menu, &path, cx)
                })
                .item(past_versions(&path))
                .separator(),
        };
        menu.item(entry(say::code::new_file(), new_file))
            .item(entry(say::code::new_folder(), new_folder))
            .item(entry(say::code::rename(), |files, path, window, cx| {
                files.names_anew(path, window, cx);
            }))
            .separator()
            .item(entry(
                say::code::give_to_the_chat(),
                |files, path, _, cx| {
                    let path = path.to_owned();
                    files.cockpit.update(cx, |cockpit, cx| {
                        cockpit.gives_to_the_chat(Some(path), cx);
                    });
                },
            ))
            .item(entry(say::code::copy_path(), |_, path, _, cx| {
                let text = path.to_string_lossy().into_owned();
                cx.write_to_clipboard(ClipboardItem::new_string(text));
            }))
            .item(entry(say::common::show_in_finder(), |_, path, _, cx| {
                cx.reveal_path(path);
            }))
            .separator()
            .item(entry(
                say::code::into_the_bin(),
                |files, path, window, cx| {
                    files.bins(path, window, cx);
                },
            ))
    }
}

impl Files {
    fn folder_of(&self, path: &Path) -> PathBuf {
        let is_folder = self
            .rows
            .iter()
            .any(|row| *row.path == *path && row.is_folder());
        match is_folder {
            true => path.to_owned(),
            false => path.parent().unwrap_or(self.model.root()).to_owned(),
        }
    }
}
