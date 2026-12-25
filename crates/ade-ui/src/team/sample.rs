use std::path::Path;

use ade_core::team::Member;
use ade_core::{BusEvent, Picture, Scene, Standing, Teams, time};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, div};

use super::ring::{Mood, state};
use super::who::{Cast, mark};
use super::words;
use crate::tokens::{Type, size, space, width};

const TO_THE_QUESTION: usize = 2;
const TO_THE_FAILURE: usize = 4;
const TURNS: Mood = Mood {
    is_asked_beside: false,
    turns: true,
};

fn after(scene: Scene, cues: usize) -> Option<Picture> {
    let mut staged = scene.set();
    let mut events = std::mem::take(&mut staged.events);
    for _ in 0..cues {
        events.extend(staged.player.play()?.events);
    }
    let own = events.iter().filter_map(|event| match event {
        BusEvent::Trace(trace) if Some(trace.session_id) == staged.shown => Some(trace.as_ref()),
        _ => None,
    });
    let teams = Teams::from_events(own);
    let team = teams.latest()?;
    Some(team.picture(team.heard().unwrap_or_else(time::now)))
}

fn row(member: &Member, cast: &Cast, cx: &App) -> AnyElement {
    h_flex()
        .w(width::SAMPLE)
        .h(size::ROW)
        .gap(space::S2)
        .child(mark(member, size::TITLE_LINE.px(), cx))
        .child(
            div()
                .flex_none()
                .type_body()
                .font_medium()
                .text_color(cx.theme().foreground)
                .child(SharedString::from(cast.name(member.key()))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .ml(space::S1)
                .truncate()
                .type_body()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(words::now(member, cast))),
        )
        .child(state(member, TURNS, cx))
        .into_any_element()
}

fn one_of_each<'a>(
    members: impl Iterator<Item = &'a Member>,
    met: &mut Vec<Standing>,
) -> Vec<&'a Member> {
    let is_new = |member: &&Member| {
        let is_new = !met.contains(&member.standing());
        met.push(member.standing());
        is_new
    };
    members.filter(is_new).collect()
}

pub(crate) fn members(cx: &App) -> AnyElement {
    let scenes = [
        (Scene::Team, TO_THE_QUESTION),
        (Scene::Team, TO_THE_FAILURE),
        (Scene::TeamCrowd, 0),
    ];
    let pictures = scenes
        .into_iter()
        .filter_map(|(scene, cues)| after(scene, cues));
    let pictures: Vec<Picture> = pictures.collect();
    let mut met: Vec<Standing> = Vec::new();
    let mut rows = Vec::new();
    for picture in &pictures {
        let cast = Cast::of(picture, Path::new(""));
        for member in one_of_each(picture.members.iter(), &mut met) {
            rows.push(row(member, &cast, cx));
        }
    }
    v_flex().gap(space::S1).children(rows).into_any_element()
}
