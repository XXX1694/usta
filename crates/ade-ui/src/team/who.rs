use std::collections::HashMap;

use ade_core::team::Member;
use ade_core::{AgentKind, AgentStatus, EventId, Picture, Standing};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, Pixels};

use super::words::MAIN;
use crate::agent_look::{Sign, sign_of};
use crate::emblem::emblem;
use crate::fill;
use crate::ids;
use crate::role::Role;
use crate::tokens::{space, team};
use crate::widgets::still_mark;

pub(super) struct Cast {
    names: HashMap<EventId, String>,
}

fn capitalized(kind: &str) -> String {
    let spaced = kind.replace(['-', '_'], " ");
    let mut letters = spaced.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

pub(super) fn role_of(member: &Member) -> Role {
    Role::of_agent(member.kind(), member.task())
}

fn noun(member: &Member) -> String {
    match Role::of(member.kind()) {
        Role::Anyone => role_of(member).noun().to_owned(),
        _ => capitalized(member.kind()),
    }
}

impl Cast {
    pub(super) fn of(picture: &Picture) -> Self {
        let mut alike: HashMap<String, usize> = HashMap::new();
        let nameless = || picture.members.iter().filter(|it| it.name().is_none());
        for member in nameless() {
            *alike.entry(noun(member)).or_default() += 1;
        }
        let mut met: HashMap<String, usize> = HashMap::new();
        let named = picture.members.iter().filter_map(|member| {
            let key = member.key()?;
            if let Some(name) = member.name() {
                return Some((key, name.to_owned()));
            }
            let noun = noun(member);
            let place = met.entry(noun.clone()).or_default();
            *place += 1;
            let is_one_of_many = alike.get(&noun).is_some_and(|count| *count > 1);
            Some((
                key,
                match is_one_of_many {
                    true => format!("{noun} {place}"),
                    false => noun,
                },
            ))
        });
        Self {
            names: named.collect(),
        }
    }

    pub(super) fn name(&self, key: Option<EventId>) -> String {
        let known = key.and_then(|key| self.names.get(&key));
        known.cloned().unwrap_or_else(|| MAIN.to_owned())
    }

    pub(super) fn within(&self, key: Option<EventId>) -> String {
        match key {
            Some(_) => self.name(key),
            None => "the main agent".to_owned(),
        }
    }
}

pub(super) fn sign(member: &Member) -> Sign {
    sign_of(member.agent_id().or(Some(member.kind())))
}

pub(super) fn ink(standing: Standing, cx: &App) -> Hsla {
    let theme = cx.theme();
    match standing {
        Standing::Starts | Standing::Works => theme.ring,
        Standing::AsksYou => fill::waiting(cx),
        Standing::Failed => theme.danger,
        Standing::Waits => fill::control(),
        Standing::Done => theme.muted_foreground,
        Standing::Left => fill::idle(cx),
    }
}

fn status_of(standing: Standing) -> AgentStatus {
    match standing {
        Standing::Starts | Standing::Works => AgentStatus::Working,
        Standing::AsksYou => AgentStatus::NeedsYou,
        _ => AgentStatus::Idle,
    }
}

pub(super) fn slot(child: impl IntoElement) -> AnyElement {
    h_flex()
        .flex_none()
        .size(team::SLOT)
        .justify_center()
        .child(child)
        .into_any_element()
}

pub(super) fn mark(member: &Member, is_alone: bool, line: Pixels, cx: &App) -> AnyElement {
    let standing = member.standing();
    if member.is_main() {
        return h_flex()
            .flex_none()
            .h(line)
            .child(still_mark(AgentKind::Claude, status_of(standing), 0.0, cx))
            .into_any_element();
    }
    let role = emblem(
        ids::team_role(member.key()),
        role_of(member).icon(),
        capitalized(member.kind()),
        line,
        ink(standing, cx),
    );
    h_flex()
        .flex_none()
        .h(line)
        .gap(space::S0_5)
        .when(!is_alone, |mark| {
            mark.child(slot(sign(member).mark(team::SIGN)))
        })
        .child(role)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use ade_core::{Scene, Teams};

    use super::*;

    fn cast(scene: Scene) -> Vec<String> {
        let staged = scene.set();
        let own = staged.events.iter().filter_map(|event| match event {
            ade_core::BusEvent::Trace(trace) if Some(trace.session_id) == staged.shown => {
                Some(trace.as_ref())
            }
            _ => None,
        });
        let teams = Teams::from_events(own);
        let picture = teams.latest().unwrap().picture(Scene::held_at());
        let cast = Cast::of(&picture);
        let members = picture.members.iter();
        members.map(|member| cast.name(member.key())).collect()
    }

    #[test]
    fn whoever_has_no_name_is_called_by_role_and_counted_among_the_like() {
        assert_eq!(
            cast(Scene::Team),
            [
                "Implementer 1",
                "Implementer 2",
                "Implementer 3",
                "Verifier"
            ]
        );
        assert_eq!(cast(Scene::TeamNamed), ["storage", "form", "upload"]);
        assert_eq!(cast(Scene::TeamOne), ["Explorer"]);
    }
}
