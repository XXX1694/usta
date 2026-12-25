use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::RowKind;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, ClipboardItem, Context, Div, Empty, Entity, FontWeight,
    HighlightStyle, Hsla, Role, SharedString, StyledText, TestSupportExt, Window, div,
};

use super::Files;
use super::marks::Mark;
use super::model::{Kind, Note, Row};
use crate::cockpit::{Does, Hand};
use crate::editor::page::outside::{self, opens_outside};
use crate::marks::tool_icon;
use crate::outside::Outside;
use crate::theme::layout;
use crate::tokens::{Type, radius, space, tree as token};
use crate::widgets::inline_icon;
use crate::{fill, ids};

#[derive(Clone, Debug)]
struct Carried(PathBuf);

struct Inks {
    name: Hsla,
    mark: Hsla,
}

fn inks(row: &Row, mark: Option<Mark>, cx: &App) -> Inks {
    let theme = cx.theme();
    let (bright, quiet) = (theme.foreground, theme.muted_foreground);
    let name = match (row.is_folder(), mark) {
        (_, Some(Mark::Conflicted)) => theme.danger,
        (false, Some(_)) => bright,
        (true, _) => quiet,
        (false, None) => fill::soft(cx),
    };
    Inks {
        name,
        mark: mark_ink(mark, cx),
    }
}

pub(crate) fn mark_ink(mark: Option<Mark>, cx: &App) -> Hsla {
    match mark {
        Some(Mark::Conflicted) => cx.theme().danger,
        Some(Mark::Added) => fill::added(cx),
        _ => fill::idle(cx),
    }
}

pub(crate) fn bold(name: &str, letters: impl IntoIterator<Item = Range<usize>>) -> StyledText {
    let style = HighlightStyle {
        font_weight: Some(FontWeight::BOLD),
        ..HighlightStyle::default()
    };
    let met: Vec<(Range<usize>, HighlightStyle)> = letters
        .into_iter()
        .map(|letters| (letters, style))
        .collect();
    StyledText::new(name.to_owned()).with_highlights(met)
}

fn sign(does: Does, cx: &App) -> impl IntoElement + use<> {
    let icon = tool_icon(match does {
        Does::Reads => RowKind::Read,
        Does::Edits => RowKind::Edit,
    });
    inline_icon(icon)
        .size(token::SIGN)
        .text_color(cx.theme().primary)
}

fn line(depth: usize, cx: &App) -> Div {
    let inset = space::S3 + token::STEP * depth as f32;
    h_flex()
        .w_full()
        .h(token::ROW)
        .pl(inset)
        .pr(space::S2)
        .gap(space::S1)
        .rounded(radius::MD)
        .type_meta()
        .text_color(fill::soft(cx))
}

impl Files {
    fn hands_at(&self, row: &Row) -> Vec<Hand> {
        if !row.is_folder() {
            return self.hands.get(&*row.path).cloned().unwrap_or_default();
        }
        if self.model.is_open(&row.path) {
            return Vec::new();
        }
        let inside = self
            .hands
            .iter()
            .filter(|(path, _)| path.starts_with(&row.path));
        let mut hands: Vec<Hand> = inside.flat_map(|(_, hands)| hands.clone()).collect();
        hands.sort_by_key(|hand| hand.does == Does::Reads);
        hands.truncate(1);
        hands
    }

    pub(super) fn row(
        &self,
        at: usize,
        row: &Row,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let line = match row.kind {
            Kind::Note(note) => self.note(row.depth, note, cx),
            Kind::Naming => self.name_field(row.depth, cx),
            Kind::Problem => self.problem(row.depth, cx),
            Kind::Folder { .. } | Kind::File => self.place(at, row, window, cx),
        };
        let line = div().w_full().px(space::S2).child(line);
        line.into_any_element()
    }

    fn note(&self, depth: usize, note: Note, cx: &App) -> AnyElement {
        let words = match note {
            Note::Reading => say::code::reading_dots(),
            Note::Empty => say::code::empty(),
            Note::NoAccess => say::code::no_access_to_the_folder(),
        };
        line(depth, cx)
            .pl(space::S3 + token::STEP * depth as f32 + token::CHEVRON.px() + space::S1)
            .type_note()
            .text_color(fill::idle(cx))
            .child(words)
            .into_any_element()
    }

    fn name_field(&self, depth: usize, cx: &App) -> AnyElement {
        let Some(naming) = &self.naming else {
            return div().h(token::ROW).into_any_element();
        };
        let ink = match naming.problem {
            Some(_) => cx.theme().danger,
            None => cx.theme().primary,
        };
        let field = Input::new(&naming.field)
            .appearance(false)
            .xsmall()
            .aria_label(say::code::name_of_the_file());
        line(depth, cx)
            .id(ids::FILES_NAME)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml(token::CHEVRON)
                    .border_b(layout::HAIRLINE)
                    .border_color(ink)
                    .child(field),
            )
            .test_support()
            .into_any_element()
    }

    fn problem(&self, depth: usize, cx: &App) -> AnyElement {
        let problem = self
            .naming
            .as_ref()
            .and_then(|naming| naming.problem.clone());
        line(depth, cx)
            .pl(space::S3 + token::STEP * depth as f32 + token::CHEVRON.px() + space::S1)
            .type_note()
            .text_color(fill::idle(cx))
            .children(problem)
            .into_any_element()
    }

    fn spoken(row: &Row, mark: Option<Mark>, inside: usize, hands: &[Hand]) -> String {
        let doing = hands.iter().map(|hand| match hand.does {
            Does::Reads => say::code::is_read_by(&hand.name),
            Does::Edits => say::code::is_edited_by(&hand.name),
        });
        let mark = mark.map(|mark| mark.spoken().to_owned());
        let inside = (inside > 0).then(|| say::code::so_many_changed(inside));
        let parts = [Some(row.name.to_string()), mark, inside]
            .into_iter()
            .flatten();
        parts.chain(doing).collect::<Vec<_>>().join(", ")
    }

    fn place(
        &self,
        at: usize,
        row: &Row,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let relative = self.relative(&row.path).unwrap_or_default();
        let is_folder = row.is_folder();
        let mark = self.marks.file(&relative).filter(|_| !is_folder);
        let inside = match is_folder {
            true => self.marks.folder(&relative),
            false => 0,
        };
        let hands = self.hands_at(row);
        let Inks { name, mark: ink } = inks(row, mark, cx);
        let is_here = self.at.as_deref() == Some(&*row.path);
        let is_in_front = self.in_front.as_deref() == Some(&*row.path);
        let has_the_keyboard = is_here && self.focus.is_focused(window);
        let ground = match (is_in_front || is_here, has_the_keyboard) {
            (_, true) => Some(fill::selected(cx)),
            (true, false) if is_in_front => Some(fill::hover(cx)),
            _ => None,
        };
        let chevron = match row.kind {
            Kind::Folder { is_open: true } => Some(IconName::ChevronDown),
            Kind::Folder { is_open: false } => Some(IconName::ChevronRight),
            _ => None,
        };
        let chevron = div()
            .flex_none()
            .size(token::CHEVRON)
            .children(chevron.map(|sign| inline_icon(sign).text_color(fill::idle(cx))));
        let who = match hands.as_slice() {
            [only] if !is_folder => Some(only.name.clone()),
            _ => None,
        };
        let letter: Option<SharedString> = match (mark, inside) {
            (Some(mark), _) => Some(mark.letter().into()),
            (None, 0) => row.leads_to.as_ref().map(|_| "→".into()),
            (None, many) => Some(many.to_string().into()),
        };
        let (hover, ring) = (fill::hover(cx), cx.theme().primary);
        let (path, dropped_on) = (Arc::clone(&row.path), Arc::clone(&row.path));
        let places = self.rows.len();
        line(row.depth, cx)
            .id(ids::file_row(&row.path))
            .role(Role::TreeItem)
            .aria_label(Self::spoken(row, mark, inside, &hands))
            .aria_level(row.depth + 1)
            .aria_position_in_set(at + 1)
            .aria_size_of_set(places)
            .aria_selected(is_here)
            .when_some(
                match row.kind {
                    Kind::Folder { is_open } => Some(is_open),
                    _ => None,
                },
                |line, is_open| line.aria_expanded(is_open),
            )
            .when(has_the_keyboard, |line| line.aria_active_descendant())
            .when(row.is_ignored, |line| line.opacity(token::IGNORED))
            .when_some(ground, |line, ground| line.bg(ground))
            .hover(move |line| line.bg(hover))
            .child(chevron)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(name)
                    .when(mark == Some(Mark::Deleted), |name| name.line_through())
                    .child(bold(&row.name, row.letters.map(|(from, to)| from..to))),
            )
            .children(who.map(|who| {
                div()
                    .flex_shrink_1()
                    .min_w_0()
                    .truncate()
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(SharedString::from(who))
            }))
            .children(hands.iter().map(|hand| sign(hand.does, cx)))
            .children(
                letter.map(|letter| div().flex_none().type_note().text_color(ink).child(letter)),
            )
            .on_click(cx.listener(move |files, event: &ClickEvent, window, cx| {
                files.at = Some(path.to_path_buf());
                window.focus(&files.focus, cx);
                match is_folder {
                    true if event.click_count() < 2 => files.toggles(&path, cx),
                    true => {}
                    false => files.opens(&path, event.click_count() < 2, cx),
                }
            }))
            .on_drag(Carried(row.path.to_path_buf()), |_, _, _, cx| {
                cx.new(|_| Empty)
            })
            .when(is_folder, |line| {
                line.drag_over::<Carried>(move |style, _, _, _| style.border_color(ring).bg(hover))
                    .on_drop(cx.listener(move |files, carried: &Carried, _, cx| {
                        files.moves_into(&carried.0, &dropped_on, cx);
                    }))
            })
            .test_support()
            .context_menu(menu(&cx.entity(), &row.path, is_folder))
            .into_any_element()
    }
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

fn menu(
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
