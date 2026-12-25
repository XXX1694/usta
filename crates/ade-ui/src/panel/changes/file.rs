use ade_core::SessionId;
use ade_git::{ChangeKind, FileDiff, Hunk};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, App, Context, Div, Entity, Pixels, Svg, svg};

use super::comment::{left_behind, targeted};
use super::head::{Listed, pinned_head, section, sunk};
use super::lines::{Shown, split_rows};
use super::pictures::pictures;
use super::shelf::Drawn;
use crate::choice::menu_of;
use crate::closed::Part;
use crate::cockpit::{Cockpit, GitAction};
use crate::code::{HunkPlace, Numbering, code_column, gutter, quiet_line};
use crate::fill;
use crate::ids;
use crate::panel::Panel;
use crate::syntax::Lang;
use crate::theme::layout;
use crate::tokens::{size, space};
use crate::widgets::{Idle as _, ROW_GROUP};

pub(crate) fn story(file: &FileDiff) -> Option<String> {
    if file.binary {
        return Some(say::panel::binary_file().to_owned());
    }
    if file.too_large {
        return Some(say::panel::over_1_mb_not().to_owned());
    }
    let empty = file.hunks.is_empty();
    match file.kind {
        ChangeKind::Added | ChangeKind::Untracked if empty => {
            Some(say::panel::new_file_empty().to_owned())
        }
        ChangeKind::Deleted if empty => Some(say::panel::deleted_file_empty().to_owned()),
        ChangeKind::Renamed => file.old_path.as_ref().map(say::panel::moved_from),
        ChangeKind::TypeChanged => Some(say::panel::file_type_changed().to_owned()),
        ChangeKind::Conflicted => Some(say::panel::conflict_choose_what_stays().to_owned()),
        _ => None,
    }
}

fn listed<'a>(session: SessionId, drawn: &Drawn, file: &'a FileDiff, content: u64) -> Listed<'a> {
    Listed {
        session,
        path: &file.path,
        place: drawn.place(),
        first: drawn.is_first(),
        pinned: false,
        staged: file.staged,
        added: file.added,
        removed: file.removed,
        content,
    }
}

pub(super) fn file_section(
    panel: &Panel,
    session: SessionId,
    drawn: &Drawn,
    file: &FileDiff,
    content: u64,
    busy: bool,
    cx: &Context<Panel>,
) -> AnyElement {
    let listed = listed(session, drawn, file, content);
    let body = || hunks(panel, session, drawn, file, busy, cx);
    let body = panel.folded(session, &file.path, listed.viewed(panel), body, cx);
    let menu = file_menu(&listed, file.kind, drawn, busy, panel, cx).into_any_element();
    section(&listed, Some(menu), body, panel, cx)
}

pub(super) fn pinned(
    panel: &Panel,
    session: SessionId,
    drawn: &Drawn,
    file: &FileDiff,
    content: u64,
    shift: Pixels,
    cx: &Context<Panel>,
) -> AnyElement {
    let listed = Listed {
        pinned: true,
        ..listed(session, drawn, file, content)
    };
    let busy = panel.cockpit.read(cx).git_busy(session);
    let menu = file_menu(&listed, file.kind, drawn, busy, panel, cx).into_any_element();
    pinned_head(&listed, Some(menu), shift, panel, cx)
}

fn file_menu(
    file: &Listed<'_>,
    kind: ChangeKind,
    drawn: &Drawn,
    busy: bool,
    shown_in: &Panel,
    cx: &Context<Panel>,
) -> impl IntoElement + use<> {
    let panel = cx.weak_entity();
    let (session, staged) = (file.session, file.staged);
    let (path, drawn) = (file.path.to_owned(), drawn.clone());
    let can_be_edited = Part::Code.is_open() && kind != ChangeKind::Deleted;
    let cockpit = shown_in.cockpit.clone();
    let about = match can_be_edited {
        true => say::common::more(),
        false => say::panel::stage_or_discard(),
    };
    let id = file.id(ids::changed_file_menu(file.path));
    let button = Button::new(id.clone())
        .ghost()
        .flex_none()
        .child(tool(IconName::Ellipsis, cx))
        .tooltip(about)
        .tab_stop(shown_in.walks_in(file.place))
        .idle(cx, busy);
    menu_of(id, button, Anchor::TopRight, move |menu, _, _| {
        let (staging, dropping) = (panel.clone(), panel.clone());
        let (path, drawn) = (path.clone(), drawn.clone());
        let menu = match can_be_edited {
            true => edited_here(menu, session, path.clone(), cockpit.clone()),
            false => menu,
        };
        menu.item(
            PopupMenuItem::new(if staged {
                say::panel::unstage()
            } else {
                say::panel::stage()
            })
            .on_click(move |_, _, cx| {
                let action = if staged {
                    GitAction::Unstage(path.clone())
                } else {
                    GitAction::Stage(path.clone())
                };
                staging
                    .update(cx, |panel, cx| panel.act(session, action, cx))
                    .ok();
            }),
        )
        .separator()
        .item(
            PopupMenuItem::new(say::panel::discard_changes_dots())
                .danger()
                .on_click(move |_, window, cx| {
                    if let Some(file) = drawn.file() {
                        dropping
                            .update(cx, |panel, cx| {
                                panel.confirm_discard(session, file, window, cx);
                            })
                            .ok();
                    }
                }),
        )
    })
}

fn edited_here(
    menu: PopupMenu,
    session: SessionId,
    path: String,
    cockpit: Entity<Cockpit>,
) -> PopupMenu {
    let edit = PopupMenuItem::new(say::code::edit_here()).on_click(move |_, _, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.edit_file(session, &path, cx));
    });
    menu.item(edit).separator()
}

fn hunks(
    panel: &Panel,
    session: SessionId,
    drawn: &Drawn,
    file: &FileDiff,
    busy: bool,
    cx: &Context<Panel>,
) -> Div {
    let mut left = layout::REVIEW_LINES;
    let mut hidden = 0;
    let mut commented = false;
    let mut shown_to = None;
    let lang = Lang::of_path(&file.path);
    let numbers = || file.hunks.iter().flat_map(|hunk| &hunk.lines);
    let gutter = gutter(numbers().flat_map(|line| [line.old_line, line.new_line]));
    let numbering = Numbering::of(numbers().map(|line| line.new_line));
    let shown = panel.review.shelf.shown();
    let root = shown.and_then(|(_, shown)| shown.root());
    let picture = pictures(panel, file, root, cx);
    let story = story(file).filter(|_| picture.is_none());
    let mut body = sunk(cx)
        .children(picture)
        .children(story.map(|story| quiet_line(story, space::S3, cx)));
    for (index, hunk) in file.hunks.iter().enumerate() {
        if left == 0 {
            hidden += hunk.lines.len();
            continue;
        }
        let shown = hunk.lines.len().min(left);
        hidden += hunk.lines.len() - shown;
        left -= shown;
        commented |= hunk.lines[..shown]
            .iter()
            .any(|line| targeted(panel, session, &file.path, line));
        let place = HunkPlace {
            old_start: hunk.old_start,
            new_start: hunk.new_start,
            section: hunk
                .section
                .as_deref()
                .filter(|_| lang.is_some_and(Lang::has_sections)),
            shown_to,
        };
        let title = place.title().unwrap_or_default();
        shown_to = hunk.lines.iter().rev().find_map(|line| line.new_line);
        let is_bare = title.is_empty();
        body = body.child(
            quiet_line(title, code_column(Some(gutter)), cx)
                .when(is_bare, |line| line.h(size::CODE_LINE))
                .pr(space::S5 - space::GLYPH)
                .child(
                    undo(session, drawn, file, index, hunk, busy, cx)
                        .tab_stop(panel.walks_in(drawn.place())),
                ),
        );
        let rows = Shown {
            panel,
            session,
            file,
            hunk,
            place: drawn.place(),
            lang,
            gutter,
            numbering,
        };
        body = add_rows(body, panel.shows_split(), &rows, shown, cx);
    }
    body.when(hidden > 0, |body| {
        body.child(rest_of(panel, session, file, (hidden, gutter), cx))
    })
    .when(!commented, |body| {
        body.children(left_behind(panel, session, &file.path, cx))
    })
}

fn add_rows(body: Div, split: bool, rows: &Shown<'_>, shown: usize, cx: &Context<Panel>) -> Div {
    let lines = &rows.hunk.lines[..shown];
    if split {
        let pairs = split_rows(lines).into_iter().enumerate();
        body.children(pairs.map(|(at, (old, new))| rows.split_row(at, old, new, cx)))
    } else {
        let lines = lines.iter().enumerate();
        body.children(lines.map(|(at, line)| rows.unified_row(at, line, cx)))
    }
}

pub(crate) fn hidden_lines(hidden: usize, gutter: Pixels, cx: &App) -> Div {
    let text = say::panel::lines_not_shown(hidden);
    quiet_line(text, code_column(Some(gutter)), cx).pr(space::S3)
}

fn first_hidden(hunks: &[Hunk], shown: usize) -> Option<u32> {
    let lines = hunks.iter().flat_map(|hunk| &hunk.lines);
    lines.skip(shown).find_map(|line| line.new_line)
}

fn rest_of(
    panel: &Panel,
    session: SessionId,
    file: &FileDiff,
    (hidden, gutter): (usize, Pixels),
    cx: &App,
) -> Div {
    let row = hidden_lines(hidden, gutter, cx);
    let can_be_read = Part::Code.is_open() && file.kind != ChangeKind::Deleted;
    let line = first_hidden(&file.hunks, layout::REVIEW_LINES).filter(|_| can_be_read);
    let (cockpit, path) = (panel.cockpit.clone(), file.path.clone());
    row.children(line.map(|line| {
        Button::new(ids::changed_rest(&file.path))
            .ghost()
            .xsmall()
            .flex_none()
            .label(say::code::edit_here())
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.edit_file_at(session, &path, line, cx);
                });
            })
    }))
}

fn tool(icon: IconName, cx: &App) -> Svg {
    let theme = cx.theme();
    let lit = theme.muted_foreground;
    svg()
        .path(icon.path())
        .size(size::ICON_SM)
        .flex_none()
        .text_color(fill::at_rest(cx))
        .group_hover(ROW_GROUP, move |tool| tool.text_color(lit))
}

fn undo(
    session: SessionId,
    drawn: &Drawn,
    file: &FileDiff,
    index: usize,
    hunk: &Hunk,
    busy: bool,
    cx: &Context<Panel>,
) -> Button {
    let drawn = drawn.clone();
    let whole_file = !matches!(file.kind, ChangeKind::Modified | ChangeKind::Renamed);
    Button::new(ids::hunk_revert(&file.path, hunk.old_start))
        .ghost()
        .flex_none()
        .small()
        .child(tool(IconName::Undo2, cx))
        .tooltip(if whole_file {
            say::panel::discard_this_file()
        } else {
            say::panel::discard_this_change()
        })
        .idle(cx, busy || file.binary)
        .on_click(cx.listener(move |this, _, window, cx| {
            let Some(file) = drawn.file() else {
                return;
            };
            if whole_file {
                this.confirm_discard(session, file, window, cx);
            } else {
                let action = GitAction::RevertHunk { file, hunk: index };
                this.act(session, action, cx);
            }
        }))
}

#[cfg(test)]
mod tests {
    use ade_git::{DiffLine, LineKind};

    use super::*;

    #[test]
    fn what_is_not_shown_begins_at_a_line_of_the_new_text() {
        let line = |kind, old_line, new_line| DiffLine {
            kind,
            old_line,
            new_line,
            text: String::new(),
            missing_newline: false,
        };
        let lines = vec![
            line(LineKind::Context, Some(4), Some(4)),
            line(LineKind::Removed, Some(5), None),
            line(LineKind::Added, None, Some(5)),
        ];
        let hunks = [Hunk {
            old_start: 4,
            old_len: 2,
            new_start: 4,
            new_len: 2,
            section: None,
            lines,
        }];
        assert_eq!(first_hidden(&hunks, 0), Some(4));
        assert_eq!(first_hidden(&hunks, 1), Some(5));
        assert_eq!(first_hidden(&hunks, 3), None);
    }
}
