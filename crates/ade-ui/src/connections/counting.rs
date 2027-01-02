use ade_core::{Lack, ProjectId};
use ade_words as say;
use chrono::Local;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, div};

use super::{Connections, weigh_in};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::page;
use crate::settings::line::Line;
use crate::tokens::{Type, press};
use crate::words::Words as _;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Counting {
    pub(super) said: String,
    pub(super) below: Option<&'static str>,
    pub(super) way: Option<&'static str>,
}

fn trouble(lack: &Lack) -> &'static str {
    match lack {
        Lack::NoProgram => say::connections::claude_is_not_here(),
        Lack::TimedOut => say::connections::took_too_long(),
        Lack::Offline => say::connections::no_network(),
        _ => say::knowledge::could_not_count(),
    }
}

pub(super) fn told(project: ProjectId, connections: &Connections) -> Option<Counting> {
    let checked = connections.checked(project)?;
    let servers = checked.servers.as_ref().ok()?;
    let ground = checked.ground.as_deref()?;
    if servers.servers.is_empty() {
        return None;
    }
    let can_count = connections.can_look_around();
    let plain = |said: &str, way: Option<&'static str>| Counting {
        said: said.to_owned(),
        below: None,
        way: way.filter(|_| can_count),
    };
    let weights = connections.weights();
    if weights.is_weighing(project) {
        return Some(plain(say::knowledge::counting_tokens(), None));
    }
    let again = Some(say::knowledge::count_tokens_again());
    let counted = weights.of(project).map(|weighed| match &weighed.told {
        Ok(_) => {
            let clock = weighed.at.with_timezone(&Local).format("%H:%M");
            plain(&say::knowledge::counted_at(clock), again)
        }
        Err(lack) => plain(trouble(lack), again),
    });
    if counted.is_some() || !can_count {
        return counted;
    }
    Some(match ground.here.can_be_counted {
        false => plain(say::knowledge::trust_to_count(), None),
        true => Counting {
            said: say::connections::tools_are_not_counted().to_owned(),
            below: Some(say::connections::a_count_starts_and_asks()),
            way: Some(say::connections::count_the_tools()),
        },
    })
}

pub(super) fn counting(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    connections: &Connections,
    cx: &App,
) -> Option<Line> {
    let Counting { said, below, way } = told(project, connections)?;
    let checked = connections.checked(project)?;
    let places = checked.ground.as_deref()?.places.clone();
    let target = cockpit.clone();
    let written = [Some(said.as_str()), below, way].into_iter().flatten();
    let written = written.collect::<Vec<_>>().join("\n");
    let button = way.map(|way| {
        Button::new(ids::CONNECTIONS_COUNT)
            .label(way)
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(move |_, _, cx| weigh_in(&target, project, places.clone(), cx))
    });
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .type_body()
                .text_color(cx.theme().muted_foreground)
                .child(said.clone()),
        )
        .children(below.map(|below| page::hint(below, cx).test_text(below)));
    let drawn = page::entry(ids::CONNECTIONS_TOOLS)
        .aria_label(said.clone())
        .child(words)
        .children(button.map(|button| h_flex().flex_none().child(button)));
    Some(Line::told(written, drawn))
}
