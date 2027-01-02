use std::rc::Rc;

use ade_core::ProjectId;
use ade_project::LogSource;
use ade_words as say;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Window};

use crate::dialogs::{self, Filling};
use crate::folio::{Blank, above, blank};
use crate::ids;
use crate::page;
use crate::sources::Sources;
use crate::tokens::space;

pub(crate) fn ask(
    sources: &Entity<Sources>,
    project: ProjectId,
    known: Option<&LogSource>,
    window: &mut Window,
    cx: &mut App,
) {
    let field = |text: Option<&str>, hint: &'static str, window: &mut Window, cx: &mut App| {
        let text = text.unwrap_or_default().to_owned();
        cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(hint)
                .default_value(text)
        })
    };
    let name = known.map(|known| known.name.as_str());
    let name = field(name, say::servers::name_of_a_log(), window, cx);
    let command = known.map(|known| known.command.as_str());
    let command = field(command, say::servers::command_of_a_log(), window, cx);
    let (first, shown) = (name.clone(), (name.clone(), command.clone()));
    let body = move |cx: &App| {
        let quiet = cx.theme().muted_foreground;
        let labelled = |label: &'static str, field: Blank| {
            v_flex()
                .w_full()
                .child(above(label, quiet))
                .child(field.named(label))
        };
        v_flex()
            .w_full()
            .pt(space::S2)
            .gap(space::S4)
            .child(labelled(
                say::servers::name(),
                blank(ids::LOG_NAME, &shown.0),
            ))
            .child(labelled(
                say::servers::command(),
                blank(ids::LOG_COMMAND, &shown.1).code(),
            ))
            .child(page::hint(say::servers::it_runs_in_a_terminal(), cx))
    };
    let written = move |cx: &App| {
        let (name, command) = (name.read(cx).value(), command.read(cx).value());
        LogSource::new(&name, &command)
    };
    let kept = written.clone();
    let filling = Filling {
        title: say::servers::log_from_a_server(),
        answer: say::common::save(),
        first,
        is_whole: Rc::new(move |cx| written(cx).is_some()),
    };
    let sources = sources.clone();
    dialogs::fill(filling, body, window, cx, move |_, cx| {
        if let Some(source) = kept(cx) {
            sources.update(cx, |sources, cx| sources.keep(project, source, cx));
        }
    });
}
