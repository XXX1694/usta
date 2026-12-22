use ade_core::SessionId;
use ade_git::{DiffLine, FileDiff};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Escape, Input};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, TestSupportExt, Window, div};

use super::Target;
use super::lines::place_of;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::space;
use crate::widgets::{Idle as _, mono};

pub fn pointed(path: &str, line: u32, comment: &str) -> String {
    let place = if path.contains(char::is_whitespace) {
        format!("\"{path}\":{line}")
    } else {
        format!("@{path}:{line}")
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
    target_in(panel, session, path)
        .map(|target| comment_box(panel, Some(target), cx).into_any_element())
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
    (!listed).then(|| comment_box(panel, Some(target), cx).into_any_element())
}

pub(super) fn comment_box(
    panel: &Panel,
    apart_from: Option<&Target>,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let theme = cx.theme();
    let empty = panel.review.comment.read(cx).value().trim().is_empty();
    v_flex()
        .id(ids::COMMENT_BOX)
        .w_full()
        .flex_none()
        .px(space::S3)
        .py(space::S2)
        .gap(space::S2)
        .font_family(theme.font_family.clone())
        .children(apart_from.map(|target| {
            mono(format!("{}:{}", target.path, target.line), cx)
                .truncate()
                .text_color(theme.muted_foreground)
        }))
        .child(
            div()
                .id(ids::COMMENT_INPUT)
                .w_full()
                .on_action(cx.listener(|this, _: &Escape, window, cx| {
                    this.cancel_comment(cx);
                    this.back_to_the_line(window, cx);
                }))
                .child(Input::new(&panel.review.comment))
                .test_support(),
        )
        .child(
            h_flex()
                .justify_end()
                .gap(space::S2)
                .child(
                    Button::new(ids::COMMENT_CANCEL)
                        .ghost()
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.cancel_comment(cx);
                            this.back_to_the_line(window, cx);
                        })),
                )
                .child(
                    Button::new(ids::COMMENT_SEND)
                        .primary()
                        .label("Send to agent")
                        .tooltip("Puts the comment into the message box; you send it")
                        .idle_solid(cx, empty)
                        .on_click(cx.listener(|this, _, window, cx| this.send_comment(window, cx))),
                ),
        )
        .test_support()
}

impl Panel {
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
        cx.notify();
    }

    pub fn cancel_comment(&mut self, cx: &mut Context<Self>) {
        self.review.target = None;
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
            "\"docs/release notes.md\":3 typo"
        );
    }
}
