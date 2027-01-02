use std::path::Path;

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::{Tab, Tabs};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, App, Entity, Pixels, SharedString, TestSupportExt, Window, div};

use super::KEY_CONTEXT;
use super::desk::{How, Name, in_view};
use super::document::Document;
use super::hunt;
use super::page::CodePage;
use crate::choice::menu_of;
use crate::files::menu::past_versions;
use crate::names::{Script, short_title};
use crate::shortcuts::ToggleCode;
use crate::theme::layout;
use crate::tokens::{Type, face, size, space};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;
use crate::{fill, ids};

const SIGN_ROOM: Pixels = space::S5;
const TASK_IN_A_TAB: usize = 24;

fn width_of(name: &Name, window: &Window, cx: &App) -> Pixels {
    let words = Script::words(face::BODY.px()).reaches(&name.file, window, cx);
    let folder = name.folder.as_ref().map_or(Pixels::ZERO, |folder| {
        Script::words(face::NOTE.px()).reaches(folder, window, cx) + space::S1
    });
    words + folder + SIGN_ROOM + space::S2 * 2.
}

fn tab(page: &Entity<CodePage>, at: usize, name: Name, cx: &App) -> Option<Tab> {
    let read = page.read(cx);
    let (tab, count) = (
        read.desk().tabs().get(at)?.clone(),
        read.desk().tabs().len(),
    );
    let is_front = read.path_in_front() == Some(tab.path.as_path());
    let is_seen = is_front || (read.is_in_two(cx) && read.other_area() == Some(&tab.path));
    let document = read.document(&tab.path).map(|document| document.read(cx));
    let is_edited = document.is_some_and(Document::is_edited) || read.is_left_unsaved(&tab.path);
    let is_disputed = document.is_some_and(Document::waits_for_a_choice);
    let (bright, quiet) = (cx.theme().foreground, cx.theme().muted_foreground);
    let spoken = match (is_disputed, is_edited) {
        (true, _) => say::code::tab_disputed(&name.file),
        (false, true) => say::code::tab_unsaved(&name.file),
        (false, false) => name.file.clone(),
    };
    let mark = match is_disputed {
        true => cx.theme().warning,
        false => bright,
    };
    let (picks, closes) = (page.clone(), page.clone());
    let asked = tab.path.clone();
    let (picked, closed) = (tab.path.clone(), tab.path.clone());
    let sign = div()
        .relative()
        .flex_none()
        .size(size::ICON)
        .flex()
        .items_center()
        .justify_center()
        .when(is_edited || is_disputed, |sign| {
            sign.child(
                div()
                    .size(size::DOT)
                    .rounded_full()
                    .bg(mark)
                    .group_hover(ROW_GROUP, |dot| dot.invisible()),
            )
        })
        .child(
            div()
                .absolute()
                .invisible()
                .group_hover(ROW_GROUP, |close| close.visible())
                .child(
                    Button::new(ids::code_close(&tab.path))
                        .ghost()
                        .xsmall()
                        .icon(IconName::X)
                        .text_color(quiet)
                        .tooltip(say::common::close())
                        .on_click(move |_, window, cx| {
                            closes.update(cx, |page, cx| page.close(&closed, window, cx));
                        }),
                ),
        );
    Some(
        Tab::new(ids::code_tab(&tab.path))
            .selected(is_front)
            .set_position(at + 1, count)
            .accessibility_label(spoken)
            .on_click(move |event, window, cx| {
                let how = match event.click_count() {
                    0 | 1 => How::Preview,
                    _ => How::ToStay,
                };
                picks.update(cx, |page, cx| page.open(&picked, how, window, cx));
            })
            .group(ROW_GROUP)
            .relative()
            .flex_none()
            .h_full()
            .px(space::S2)
            .text_color(if is_seen { bright } else { quiet })
            .child(
                h_flex()
                    .id(ids::code_tab_menu(&tab.path))
                    .h_full()
                    .gap(space::S1)
                    .type_body()
                    .whitespace_nowrap()
                    .when(tab.is_preview, |words| words.italic())
                    .child(SharedString::from(name.file))
                    .children(name.folder.map(|folder| {
                        let whole = SharedString::from(tab.path.display().to_string());
                        div()
                            .id(ids::code_tab_folder(&tab.path))
                            .type_note()
                            .text_color(fill::idle(cx))
                            .child(SharedString::from(folder))
                            .tooltip(move |window, cx| {
                                Tooltip::new(whole.clone()).build(window, cx)
                            })
                    }))
                    .child(sign)
                    .test_support()
                    .context_menu(move |menu, _, _| menu.item(past_versions(&asked))),
            )
            .when(is_front, |tab| {
                let spare = match is_edited || is_disputed {
                    true => Pixels::ZERO,
                    false => size::ICON + space::S1,
                };
                tab.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right(spare)
                        .h(layout::HAIRLINE)
                        .bg(bright),
                )
            }),
    )
}

fn told_by_the_task(folder: &str, path: &Path, copies: &[(&Path, String)]) -> String {
    let here = copies.iter().find(|(root, _)| path.starts_with(root));
    let Some((root, task)) = here else {
        return folder.to_owned();
    };
    let copy = root.file_name().and_then(|name| name.to_str());
    let parts = folder.split('/').map(|part| match Some(part) == copy {
        true => task.as_str(),
        false => part,
    });
    parts.collect::<Vec<_>>().join("/")
}

fn names_by_task(page: &CodePage, cx: &App) -> Vec<Name> {
    let sessions = page.cockpit.read(cx).state().sessions();
    let mut held: Vec<_> = sessions.iter().filter(|it| it.slot.is_some()).collect();
    held.sort_by_key(|session| std::cmp::Reverse(session.updated_at));
    let copies: Vec<(&Path, String)> = held
        .into_iter()
        .map(|session| {
            let task = short_title(
                session.shown_title(),
                session.given_title.is_some(),
                |name| name.chars().count() <= TASK_IN_A_TAB,
            );
            (session.project_root.as_path(), task)
        })
        .collect();
    let desk = page.desk();
    let named = desk.names().into_iter().zip(desk.tabs());
    named
        .map(|(name, tab)| Name {
            folder: name
                .folder
                .map(|folder| told_by_the_task(&folder, &tab.path, &copies)),
            ..name
        })
        .collect()
}

pub(crate) fn tabs(
    page: &Entity<CodePage>,
    window: &Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let names = names_by_task(page.read(cx), cx);
    let widths: Vec<f32> = names
        .iter()
        .map(|name| width_of(name, window, cx).into())
        .collect();
    let (cockpit, first, front) = {
        let read = page.read(cx);
        let front = read.desk().tabs().iter().position(|tab| {
            let front = read.desk().front();
            front == Some(tab.path.as_path())
        });
        (read.cockpit.clone(), read.first_tab, front.unwrap_or(0))
    };
    let hunt = hunt::tab(page, cx);
    let taken = match hunt {
        Some(_) => hunt::width(window, cx),
        None => Pixels::ZERO,
    };
    let room = cockpit.read(cx).code_width() - layout::CORNER_ROOM.px();
    let room = room - taken;
    let shown = in_view(&widths, front, first, room.into());
    page.update(cx, |page, _| page.first_tab = shown.start);
    let hidden = names.len() - shown.len();
    let files = names.iter().enumerate();
    let files = files
        .filter(|(at, _)| shown.contains(at))
        .filter_map(|(at, name)| tab(page, at, name.clone(), cx));
    let row: Vec<Tab> = hunt.into_iter().chain(files).collect();
    let more = (hidden > 0).then(|| more_tabs(page, names, hidden, cx));
    h_flex()
        .key_context(KEY_CONTEXT)
        .flex_1()
        .min_w_0()
        .h_full()
        .gap(space::S1)
        .child(Tabs::new(ids::CODE_TABS).flex().h_full().children(row))
        .children(more)
        .child(div().flex_1())
        .children((!cockpit.read(cx).panel_has_the_chat()).then(|| to_the_chat(cx)))
}

fn to_the_chat(cx: &App) -> Button {
    Button::new(ids::CODE_TO_CHAT)
        .label(say::code::chat())
        .control(cx)
        .tooltip_with_action(say::code::chat(), &ToggleCode, None)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleCode), cx))
}

fn more_tabs(
    page: &Entity<CodePage>,
    names: Vec<Name>,
    hidden: usize,
    cx: &App,
) -> impl IntoElement + use<> {
    let button = Button::new(ids::CODE_MORE_TABS)
        .label(hidden.to_string())
        .control(cx)
        .opens(cx);
    let tabs = page.read(cx).desk().tabs();
    let paths: Vec<_> = tabs.iter().map(|tab| tab.path.clone()).collect();
    let page = page.clone();
    menu_of(
        ids::CODE_MORE_TABS,
        button,
        Anchor::TopRight,
        move |menu, _, _| {
            let all = names.iter().zip(&paths);
            all.fold(menu, |menu, (name, path)| {
                let label = match &name.folder {
                    Some(folder) => format!("{}  {folder}", name.file),
                    None => name.file.clone(),
                };
                let (page, path) = (page.clone(), path.clone());
                menu.item(PopupMenuItem::new(label).on_click(move |_, window, cx| {
                    page.update(cx, |page, cx| page.open(&path, How::Preview, window, cx));
                }))
            })
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_working_copy_is_called_by_its_task() {
        let copy = Path::new("/trees/harbor-1a2b/slot-1");
        let copies = [(copy, "Add raf".to_owned())];
        let file = copy.join("src/menu.js");
        assert_eq!(
            told_by_the_task("slot-1/src", &file, &copies),
            "Add raf/src"
        );
        let elsewhere = Path::new("/work/harbor/src/menu.js");
        assert_eq!(
            told_by_the_task("harbor/src", elsewhere, &copies),
            "harbor/src"
        );
    }
}
