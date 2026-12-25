use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentKind, Excerpt, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Action, App, Div, Empty, HighlightStyle, SharedString, StyledText, Window, div};

use super::found::{FileFace, LineFace};
use super::found_face::{instead_line, nothing_line};
use crate::files::bold;
use crate::key_caps::key_caps;
use crate::names::Script;
use crate::sidebar::quiet_logo;
use crate::signal::{self, Line};
use crate::tokens::{Type, face, size, space, width};
use crate::widgets::row_icon;

const PLACE: &str = "palette";

#[derive(Clone)]
pub(super) enum Face {
    Session {
        session: Arc<TaskSession>,
        line: Rc<Line>,
        project: Option<SharedString>,
    },
    Earlier {
        agent: AgentKind,
        project: Option<SharedString>,
        age: SharedString,
    },
    Project {
        stack: Option<String>,
        folder: Option<SharedString>,
    },
    Command {
        icon: IconName,
        aside: Option<SharedString>,
        action: fn() -> Box<dyn Action>,
    },
    Spoken {
        agent: AgentKind,
        project: Option<SharedString>,
        title: SharedString,
        age: SharedString,
        archived: Option<&'static str>,
        excerpt: Rc<Excerpt>,
    },
    File(Rc<FileFace>),
    Line(Rc<LineFace>),
    Sign(&'static str),
    Plain,
    Quiet,
    Nothing,
    Instead(&'static str),
    Here {
        icon: IconName,
        place: Option<SharedString>,
    },
    Message {
        said: SharedString,
    },
    Decision {
        project: Option<SharedString>,
        date: SharedString,
    },
    More,
}

fn beneath(text: impl IntoElement, cx: &App) -> Div {
    div()
        .w_full()
        .h(size::META_LINE)
        .pl(size::ICON + space::S3)
        .truncate()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

fn lit(excerpt: &Excerpt, cx: &App) -> StyledText {
    let bright = HighlightStyle {
        color: Some(cx.theme().foreground),
        ..HighlightStyle::default()
    };
    let found = excerpt.lit.iter().cloned();
    let text = SharedString::from(excerpt.text.clone());
    StyledText::new(text).with_highlights(found.map(|place| (place, bright)))
}

fn told_by(line: &Line, window: &Window, cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    let steps = line.steps;
    let steps = steps.map(|steps| SharedString::from(format!("{}/{}", steps.done, steps.total)));
    let script = Script::words(face::META.px());
    let taken = steps.as_ref();
    let taken = taken.map(|steps| script.reaches(steps, window, cx) + space::S2);
    let room = width::LANE_TOLD - taken.unwrap_or_default();
    let said = line.fitted(|said| script.reaches(said, window, cx) <= room);
    h_flex()
        .flex_none()
        .w(width::LANE_TOLD)
        .gap(space::S2)
        .text_color(match line.sign.needs_me() {
            true => cx.theme().foreground,
            false => quiet,
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .children(said.map(SharedString::from)),
        )
        .children(steps.map(|steps| {
            div()
                .flex_none()
                .tabular()
                .type_caption()
                .text_color(quiet)
                .child(steps)
        }))
}

fn has_room_beside(
    label: &SharedString,
    project: &SharedString,
    window: &Window,
    cx: &App,
) -> bool {
    let name = Script::words(face::BODY.px()).reaches(label, window, cx);
    let project = Script::words(face::META.px()).reaches(project, window, cx);
    let taken = size::ICON + space::S3 * 3. + name + project + width::LANE_TOLD;
    taken <= width::FOUND.px()
}

impl Face {
    pub(super) fn row(
        &self,
        label: &SharedString,
        letters: &[Range<usize>],
        window: &Window,
        cx: &App,
    ) -> Div {
        let quiet = cx.theme().muted_foreground;
        let aside = |text: SharedString| {
            div()
                .flex_none()
                .max_w(width::NAME)
                .truncate()
                .text_color(quiet)
                .child(text)
        };
        let (mark, end) = match self {
            Face::Session {
                session,
                line,
                project,
            } => (
                signal::mark(session, line.sign, true, PLACE),
                h_flex()
                    .gap(space::S3)
                    .children(
                        project
                            .clone()
                            .filter(|project| has_room_beside(label, project, window, cx))
                            .map(aside),
                    )
                    .child(told_by(line, window, cx)),
            ),
            Face::Earlier {
                agent,
                project,
                age,
            } => (
                signal::ended(*agent, cx),
                h_flex().children(project.clone().map(aside)).child(
                    div()
                        .flex_none()
                        .w(width::LANE_STATE)
                        .text_right()
                        .text_color(quiet)
                        .child(age.clone()),
                ),
            ),
            Face::Project { stack, folder } => (
                quiet_logo(stack.as_deref(), cx).into_any_element(),
                h_flex().children(folder.clone().map(aside)),
            ),
            Face::Command {
                icon,
                aside: said,
                action,
            } => (
                row_icon(*icon).text_color(quiet).into_any_element(),
                h_flex()
                    .children(said.clone().map(aside))
                    .children(key_caps(action().as_ref(), window, cx)),
            ),
            Face::Spoken {
                agent,
                project,
                age,
                archived,
                ..
            } => (
                signal::ended(*agent, cx),
                h_flex()
                    .gap(space::S3)
                    .text_color(quiet)
                    .children(project.clone().map(aside))
                    .children(*archived)
                    .child(age.clone()),
            ),
            Face::File(face) => return face.row(cx),
            Face::Line(face) => return face.row(cx),
            Face::Nothing => return nothing_line(label, cx),
            Face::Instead(sign) => return instead_line(label, sign, cx),
            Face::Sign(sign) => (
                Empty.into_any_element(),
                h_flex().text_color(quiet).child(*sign),
            ),
            Face::Quiet | Face::Plain => (Empty.into_any_element(), h_flex()),
            Face::Here { icon, place } => (
                row_icon(*icon).text_color(quiet).into_any_element(),
                h_flex().children(place.clone().map(aside)),
            ),
            Face::Message { said } => (
                row_icon(IconName::Undo2)
                    .text_color(quiet)
                    .into_any_element(),
                h_flex().child(aside(said.clone())),
            ),
            Face::Decision { project, date } => (
                row_icon(IconName::Bookmark)
                    .text_color(quiet)
                    .into_any_element(),
                h_flex()
                    .gap(space::S3)
                    .text_color(quiet)
                    .children(project.clone().map(aside))
                    .child(date.clone()),
            ),
            Face::More => (
                div().flex_none().size(size::ICON).into_any_element(),
                h_flex(),
            ),
        };
        let has_a_mark = !matches!(self, Face::Quiet | Face::Plain | Face::Sign(_));
        let label = match self {
            Face::Spoken { title, .. } => title,
            _ => label,
        };
        let line = h_flex()
            .flex_1()
            .min_w_0()
            .h(size::TITLE_LINE)
            .gap(space::S3)
            .children(has_a_mark.then_some(mark))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_body()
                    .when(matches!(self, Face::Quiet | Face::More), |label| {
                        label.text_color(quiet)
                    })
                    .map(|name| match letters.is_empty() {
                        true => name.child(label.clone()),
                        false => name.child(bold(label, letters.iter().cloned())),
                    }),
            )
            .child(end.flex_none().type_meta());
        match self {
            Face::Spoken { excerpt, .. } => v_flex()
                .flex_1()
                .min_w_0()
                .child(line.flex_none().w_full())
                .child(beneath(lit(excerpt, cx), cx)),
            _ => line,
        }
    }
}
