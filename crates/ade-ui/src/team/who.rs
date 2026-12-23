use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ade_core::team::Member;
use ade_core::{AgentKind, AgentStatus, EventId, Picture, Standing};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, Pixels};

use super::words::{AN_AGENT, MAIN};
use crate::agent_look::{Sign, sign_of};
use crate::emblem::emblem;
use crate::fill;
use crate::format::without_the_machine;
use crate::ids;
use crate::role::Role;
use crate::tokens::team;
use crate::widgets::still_mark;

pub(super) struct Cast {
    names: HashMap<EventId, String>,
    root: PathBuf,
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
    pub(super) fn of(picture: &Picture, root: &Path) -> Self {
        let told = |it: &Member| match (it.task(), it.name()) {
            ("", name) => name.map(str::to_owned),
            (task, _) => Some(task.to_owned()),
        };
        let mut alike: HashMap<String, usize> = HashMap::new();
        for member in picture.members.iter().filter(|it| told(it).is_none()) {
            *alike.entry(noun(member)).or_default() += 1;
        }
        let mut met: HashMap<String, usize> = HashMap::new();
        let mut numbered = |noun: String| {
            let place = met.entry(noun.clone()).or_default();
            *place += 1;
            let is_one_of_many = alike.get(&noun).is_some_and(|count| *count > 1);
            match is_one_of_many {
                true => format!("{noun} {place}"),
                false => noun,
            }
        };
        let names = picture.members.iter().filter_map(|member| {
            let name = told(member).unwrap_or_else(|| numbered(noun(member)));
            Some((member.key()?, name))
        });
        Self {
            names: names.collect(),
            root: root.to_owned(),
        }
    }

    pub(super) fn near(&self, text: &str) -> String {
        without_the_machine(text, &self.root)
    }

    pub(super) fn name(&self, key: Option<EventId>) -> String {
        let Some(key) = key else {
            return MAIN.to_owned();
        };
        let known = self.names.get(&key).cloned();
        known.unwrap_or_else(|| AN_AGENT.to_owned())
    }

    pub(super) fn within(&self, key: Option<EventId>) -> String {
        match key {
            Some(_) => self.name(key),
            None => "the main agent".to_owned(),
        }
    }
}

pub(super) fn sign(member: &Member) -> Option<Sign> {
    if let Some(agent) = member.agent_id() {
        return Some(sign_of(Some(agent)));
    }
    let key = member.key()?;
    let is_yet_to_be_known = member.standing() == Standing::Starts;
    (!is_yet_to_be_known).then(|| sign_of(Some(&key.to_string())))
}

pub(super) fn ink(standing: Standing, cx: &App) -> Hsla {
    let theme = cx.theme();
    match standing {
        Standing::Starts | Standing::Works => theme.ring,
        Standing::AsksYou => fill::waiting(cx),
        Standing::Failed => theme.danger,
        Standing::Waits => fill::control(),
        Standing::Done => theme.muted_foreground,
        Standing::Stopped | Standing::Left => fill::idle(cx),
    }
}

fn status_of(standing: Standing) -> AgentStatus {
    match standing {
        Standing::Starts | Standing::Works => AgentStatus::Working,
        Standing::AsksYou => AgentStatus::NeedsYou,
        _ => AgentStatus::Idle,
    }
}

pub(super) fn mark(member: &Member, line: Pixels, cx: &App) -> AnyElement {
    let standing = member.standing();
    if member.is_main() {
        return h_flex()
            .flex_none()
            .w(team::SLOT)
            .h(line)
            .justify_center()
            .child(still_mark(AgentKind::Claude, status_of(standing), 0.0, cx))
            .into_any_element();
    }
    let role = emblem(
        ids::team_role(member.key()),
        role_of(member).icon(),
        capitalized(member.kind()),
        line,
        match standing.is_open() {
            true => fill::soft(cx),
            false => cx.theme().muted_foreground,
        },
    );
    h_flex()
        .flex_none()
        .w(team::SLOT)
        .justify_center()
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
        let cast = Cast::of(&picture, Path::new("/work/shop"));
        let members = picture.members.iter();
        members.map(|member| cast.name(member.key())).collect()
    }

    #[test]
    fn whoever_has_no_name_is_called_by_its_task() {
        assert_eq!(
            cast(Scene::Team),
            [
                "Keep receipts on the phone",
                "Add a receipt in the expense form",
                "Send receipts when there is a network",
                "Check the parts together",
            ]
        );
        assert_eq!(
            cast(Scene::TeamNamed),
            [
                "Keep receipts on the phone",
                "Add a receipt in the expense form",
                "Send receipts when there is a network",
            ],
            "the name the chat calls them by"
        );
        assert_eq!(
            cast(Scene::TeamOne),
            ["Find what makes the list of trips slow"]
        );
    }
}
