use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Escape, Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, Sizable as _, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Subscription, TestSupportExt, Window, div};

use super::Target;
use super::shelf::Shown;
use crate::closed::Part;
use crate::editor::page::one_line::{NewLine, changes_a_line};
use crate::folio::parted;
use crate::panel::Panel;
use crate::tokens::{press, space};
use crate::words::Words as _;
use crate::{fill, ids};

pub(super) struct LineEdit {
    target: Target,
    was: String,
    field: Entity<InputState>,
    _hears: Subscription,
}

impl LineEdit {
    fn is_of(&self, target: Option<&Target>) -> bool {
        target == Some(&self.target)
    }
}

pub(super) fn edit_box(panel: &Panel, cx: &Context<Panel>) -> Option<AnyElement> {
    let target = panel.review.target.as_ref();
    let line = panel.review.line.as_ref();
    let line = line.filter(|line| line.is_of(target))?;
    let save = Button::new(ids::LINE_SAVE)
        .label(say::common::save())
        .first(true, false, cx)
        .on_click(cx.listener(|this, _, window, cx| this.saves_the_line(window, cx)));
    let cancel = Button::new(ids::COMMENT_CANCEL)
        .label(say::common::cancel())
        .word(cx.theme().foreground, cx)
        .mr(-press::PAD)
        .on_click(cx.listener(|this, _, window, cx| {
            this.cancel_comment(cx);
            this.back_to_the_line(window, cx);
        }));
    let field = div()
        .id(ids::LINE_FIELD)
        .w_full()
        .font_family(cx.theme().mono_font_family.clone())
        .on_action(cx.listener(|this, _: &Escape, window, cx| {
            this.cancel_comment(cx);
            this.back_to_the_line(window, cx);
        }))
        .child(
            Input::new(&line.field)
                .small()
                .aria_label(say::code::change_the_line()),
        )
        .test_support();
    let whole = v_flex()
        .id(ids::COMMENT_BOX)
        .w_full()
        .flex_none()
        .px(space::S5)
        .py(space::S3)
        .gap(space::S3)
        .bg(fill::card(cx))
        .font_family(cx.theme().font_family.clone())
        .child(field)
        .child(parted(save, Some(cancel.into_any_element())))
        .test_support();
    Some(whole.into_any_element())
}

pub(super) fn change_button(panel: &Panel, cx: &Context<Panel>) -> Option<Button> {
    let target = panel.review.target.as_ref();
    let target = target.filter(|target| !target.removed && Part::Code.is_open())?;
    panel.text_of(target)?;
    let change = Button::new(ids::LINE_CHANGE).label(say::code::change_the_line());
    Some(
        change
            .control(cx)
            .on_click(cx.listener(|this, _, window, cx| this.edits_the_line(window, cx))),
    )
}

impl Panel {
    fn text_of(&self, target: &Target) -> Option<String> {
        let (_, Shown::Review(view)) = self.review.shelf.shown()? else {
            return None;
        };
        let file = view.files.iter().find(|file| file.path == target.path)?;
        let mut lines = file.hunks.iter().flat_map(|hunk| &hunk.lines);
        let line = lines.find(|line| line.new_line == Some(target.line))?;
        Some(line.text.clone())
    }

    pub(super) fn edits_a_line_at(
        &mut self,
        (session, path, line): (SessionId, String, u32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.review.target = Some(Target {
            session,
            path,
            line,
            removed: false,
        });
        self.edits_the_line(window, cx);
    }

    pub(super) fn edits_the_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.review.target.clone().filter(|it| !it.removed) else {
            return;
        };
        let Some(was) = self.text_of(&target).filter(|_| Part::Code.is_open()) else {
            return;
        };
        let field = cx.new(|cx| InputState::new(window, cx));
        field.update(cx, |field, cx| {
            field.set_value(was.clone(), window, cx);
            field.focus(window, cx);
        });
        let hears = cx.subscribe_in(&field, window, |this, _, event: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.saves_the_line(window, cx);
            }
        });
        self.review.line = Some(LineEdit {
            target,
            was,
            field,
            _hears: hears,
        });
        cx.notify();
    }

    fn saves_the_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(line) = self.review.line.take() else {
            return;
        };
        let now = line.field.read(cx).value().to_string();
        let root = match self.review.shelf.shown() {
            Some((_, Shown::Review(view))) => view.snapshot.root.clone(),
            _ => return,
        };
        self.cancel_comment(cx);
        self.back_to_the_line(window, cx);
        if now != line.was {
            let new = NewLine {
                path: root.join(&line.target.path),
                line: usize::try_from(line.target.line).unwrap_or(usize::MAX),
                was: line.was,
                now,
            };
            window.defer(cx, move |window, cx| changes_a_line(new, window, cx));
        }
    }
}
