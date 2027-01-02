use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::RowKind;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Empty, FontWeight, HighlightStyle, Hsla, Role,
    SharedString, StyledText, TestSupportExt, Window, div,
};

use super::Files;
use super::marks::Mark;
use super::menu::menu;
use super::model::{Kind, Note, Row};
use crate::board::capital;
use crate::cockpit::{Does, Hand};
use crate::marks::tool_icon;
use crate::surface::Plates;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space, tree as token};
use crate::voice::{Spoken as _, Spot};
use crate::widgets::inline_icon;
use crate::{fill, ids, tip};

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
        Some(Mark::Added) => cx.theme().success,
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
            Note::NotThere => say::code::the_folder_is_not_there(),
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
        let spot = Spot::line(ids::FILES_NAME, &naming.field).sought();
        let field = Input::new(&naming.field)
            .appearance(false)
            .xsmall()
            .aria_label(say::code::name_of_the_file());
        line(depth, cx)
            .id(ids::FILES_NAME)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .ml(token::CHEVRON)
                    .border_b(layout::HAIRLINE)
                    .border_color(ink)
                    .child(div().flex_1().min_w_0().child(field))
                    .spoken_in_a_line(spot, cx),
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

    fn holds_unsaved(&self, row: &Row) -> bool {
        let mut unsaved = self.unsaved.iter();
        match row.is_folder() {
            true if self.model.is_open(&row.path) => false,
            true => unsaved.any(|path| path.starts_with(&row.path)),
            false => unsaved.any(|path| **path == *row.path),
        }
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
        let is_unsaved = self.holds_unsaved(row);
        let spoken = Self::spoken(row, mark, inside, &hands);
        let spoken = match is_unsaved {
            true => say::code::tab_unsaved(&spoken),
            false => spoken,
        };
        let Inks { name, mark: ink } = inks(row, mark, cx);
        let is_here = self.at.as_deref() == Some(&*row.path);
        let is_in_front = self.in_front.as_deref() == Some(&*row.path);
        let has_the_keyboard = is_here && self.focus.is_focused(window);
        let plates = Plates::of_chrome(cx);
        let ground = match (is_in_front || is_here, has_the_keyboard) {
            (_, true) => Some(plates.pressed),
            (true, false) if is_in_front => Some(plates.chosen),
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
        let told = match (mark, inside) {
            (Some(mark), _) => Some(capital(mark.spoken())),
            (None, 0) => None,
            (None, many) => Some(say::code::so_many_changed(many)),
        };
        let (hover, ring) = (plates.hover, cx.theme().primary);
        let (path, dropped_on) = (Arc::clone(&row.path), Arc::clone(&row.path));
        let places = self.rows.len();
        line(row.depth, cx)
            .id(ids::file_row(&row.path))
            .role(Role::TreeItem)
            .aria_label(spoken)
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
            .children(is_unsaved.then(|| {
                div()
                    .flex_none()
                    .size(size::DOT)
                    .rounded_full()
                    .bg(cx.theme().foreground)
            }))
            .children(letter.map(|letter| {
                div()
                    .id(ids::file_mark(&row.path))
                    .flex_none()
                    .type_note()
                    .text_color(ink)
                    .child(letter)
                    .when_some(told, |letter, told| letter.tooltip(tip::shown(told)))
                    .test_support()
            }))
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

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;
    use crate::look;
    use crate::look::pairs::TEXT;
    use crate::look::shade::ratio;

    #[gpui_kit::test]
    fn the_letter_of_a_new_file_reads_on_every_row(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            for worn in look::ready() {
                look::wear(worn, false, cx);
                let ground = cx.theme().background;
                for row in [ground, fill::hover(cx), fill::selected(cx), fill::card(cx)] {
                    for mark in [Mark::Added, Mark::Conflicted] {
                        let found = ratio(mark_ink(Some(mark), cx), row);
                        assert!(found >= TEXT, "{}: {mark:?} is {found:.2}:1", worn.id);
                    }
                }
            }
        });
    }
}
