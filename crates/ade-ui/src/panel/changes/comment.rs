use ade_core::{SessionId, enclosed};
use ade_git::{DiffLine, FileDiff};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Escape;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, TestSupportExt, Window, div};

use super::Target;
use super::lines::place_of;
use super::one_line::{change_button, edit_box};
use crate::fill;
use crate::folio::{blank, parted};
use crate::ids;
use crate::panel::Panel;
use crate::tips::{self, Tip};
use crate::tokens::{press, space};
use crate::widgets::mono;
use crate::words::Words as _;

pub fn pointed(path: &str, line: u32, comment: &str) -> String {
    let place = match path.contains(char::is_whitespace) {
        true => enclosed::mention(&enclosed::with_lines(path, line as usize, line as usize)),
        false => format!("@{path}:{line}"),
    };
    format!("{place} {}", comment.trim())
}

pub(super) fn targeted(panel: &Panel, session: SessionId, path: &str, line: &DiffLine) -> bool {
    let Some((number, removed)) = place_of(line) else {
        return false;
    };
    target_in(panel, session, path)
        .is_some_and(|target| target.line == number && target.removed == removed)
}

fn target_in<'a>(panel: &'a Panel, session: SessionId, path: &str) -> Option<&'a Target> {
    panel
        .review
        .target
        .as_ref()
        .filter(|target| target.session == session && target.path == path)
}

pub(super) fn left_behind(
    panel: &Panel,
    session: SessionId,
    path: &str,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    target_in(panel, session, path).map(|target| comment_box(panel, Some(target), cx))
}

pub(super) fn without_its_file(
    panel: &Panel,
    session: SessionId,
    files: &[FileDiff],
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let target = panel
        .review
        .target
        .as_ref()
        .filter(|target| target.session == session)?;
    let listed = files.iter().any(|file| file.path == target.path);
    (!listed).then(|| comment_box(panel, Some(target), cx))
}

pub(super) fn comment_box(
    panel: &Panel,
    apart_from: Option<&Target>,
    cx: &Context<Panel>,
) -> AnyElement {
    if let Some(edits) = edit_box(panel, cx).filter(|_| apart_from.is_none()) {
        return edits;
    }
    let theme = cx.theme();
    let empty = !panel.comments(cx);
    let send = Button::new(ids::COMMENT_SEND)
        .label(say::panel::add_to_message())
        .first(!panel.chat_leads, empty, cx)
        .on_click(cx.listener(|this, _, window, cx| this.send_comment(window, cx)));
    let cancel = Button::new(ids::COMMENT_CANCEL)
        .label(say::common::cancel())
        .word(theme.foreground, cx)
        .mr(-press::PAD)
        .on_click(cx.listener(|this, _, window, cx| {
            this.cancel_comment(cx);
            this.back_to_the_line(window, cx);
        }));
    let beside = h_flex()
        .gap(space::S2)
        .children(change_button(panel, cx))
        .child(cancel);
    let field = blank(ids::COMMENT_INPUT, &panel.review.comment);
    let field = match &panel.review.target {
        Some(target) => field
            .written_on(panel.page_of_the_comment(target, cx))
            .staying(panel.the_comment_stays(target, cx)),
        None => field,
    };
    v_flex()
        .id(ids::COMMENT_BOX)
        .w_full()
        .flex_none()
        .px(space::S5)
        .py(space::S3)
        .gap(space::S3)
        .bg(fill::card(cx))
        .font_family(theme.font_family.clone())
        .children(apart_from.map(|target| {
            mono(format!("{}:{}", target.path, target.line), cx)
                .truncate()
                .text_color(theme.muted_foreground)
        }))
        .children(super::why::facts(panel, cx))
        .child(
            div()
                .w_full()
                .on_action(cx.listener(|this, _: &Escape, window, cx| {
                    this.cancel_comment(cx);
                    this.back_to_the_line(window, cx);
                }))
                .child(field),
        )
        .child(parted(send, Some(beside.into_any_element())))
        .test_support()
        .into_any_element()
}

impl Panel {
    pub(super) fn comments(&self, cx: &App) -> bool {
        let written = self.review.comment.read(cx).value();
        let target = self.review.target.as_ref();
        let is_here = target.map(|target| target.session) == self.cockpit.read(cx).panel_session();
        target.is_some() && is_here && !written.trim().is_empty()
    }

    pub fn comment_on(
        &mut self,
        session: SessionId,
        path: String,
        line: u32,
        removed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let starts = self.review.target.is_none();
        self.review.line = None;
        self.review.target = Some(Target {
            session,
            path,
            line,
            removed,
        });
        self.review.comment.update(cx, |comment, cx| {
            if starts {
                comment.set_value("", window, cx);
            }
            comment.focus(window, cx);
        });
        self.asks_why(cx);
        cx.notify();
    }

    pub fn cancel_comment(&mut self, cx: &mut Context<Self>) {
        self.review.target = None;
        self.review.line = None;
        cx.notify();
    }

    pub fn send_comment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let written = self.review.comment.read(cx).value().trim().to_owned();
        if written.is_empty() {
            return;
        }
        let Some(target) = self.review.target.take() else {
            return;
        };
        let draft = pointed(&target.path, target.line, &written);
        self.review
            .comment
            .update(cx, |comment, cx| comment.set_value("", window, cx));
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.offer_draft(target.session, draft, cx);
        });
        tips::did(Tip::AskAboutALine, cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::pointed;

    #[test]
    fn a_comment_points_at_its_file_and_line() {
        assert_eq!(
            pointed("src/lib.rs", 42, " rename this \n"),
            "@src/lib.rs:42 rename this"
        );
        assert_eq!(
            pointed("docs/release notes.md", 3, "typo"),
            "@\"docs/release notes.md#L3\" typo"
        );
    }
}
