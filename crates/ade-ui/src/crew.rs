use std::collections::HashMap;

use ade_core::team::Member;
use ade_core::{EventId, Picture};

use crate::role::Role;

const COMMON: [&str; 3] = ["", "claude", "general-purpose"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    short: HashMap<EventId, String>,
}

pub fn capitalized(kind: &str) -> String {
    let spaced = kind.replace(['-', '_'], " ");
    let mut letters = spaced.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

pub fn role_of(member: &Member) -> Role {
    Role::of_agent(member.kind(), member.task())
}

fn noun(member: &Member) -> String {
    let is_common = COMMON.contains(&member.kind());
    match role_of(member) {
        Role::Anyone if !is_common => capitalized(member.kind()),
        role => role.noun().to_owned(),
    }
}

impl Names {
    pub fn of(picture: &Picture) -> Self {
        let mut alike: HashMap<String, usize> = HashMap::new();
        let nameless = || picture.members.iter().filter(|it| it.name().is_none());
        for member in nameless() {
            *alike.entry(noun(member)).or_default() += 1;
        }
        let mut met: HashMap<String, usize> = HashMap::new();
        let mut numbered = |noun: String| {
            let place = met.entry(noun.clone()).or_default();
            *place += 1;
            match alike.get(&noun) {
                Some(count) if *count > 1 => format!("{noun} {place}"),
                _ => noun,
            }
        };
        let short = picture.members.iter().filter_map(|member| {
            let name = match member.name() {
                Some(given) => capitalized(given),
                None => numbered(noun(member)),
            };
            Some((member.key()?, name))
        });
        Self {
            short: short.collect(),
        }
    }

    pub fn short(&self, key: EventId) -> Option<&str> {
        self.short.get(&key).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{BusEvent, Scene, Teams};

    use super::*;

    fn names(scene: Scene) -> Vec<String> {
        let staged = scene.set();
        let own = staged.events.iter().filter_map(|event| match event {
            BusEvent::Trace(trace) if Some(trace.session_id) == staged.shown => {
                Some(trace.as_ref())
            }
            _ => None,
        });
        let teams = Teams::from_events(own);
        let picture = teams.latest().unwrap().picture(Scene::held_at());
        let names = Names::of(&picture);
        let keys = picture.members.iter().filter_map(Member::key);
        keys.map(|key| names.short(key).unwrap().to_owned())
            .collect()
    }

    #[test]
    fn an_agent_is_called_by_what_it_is_and_counted_among_its_like() {
        assert_eq!(
            names(Scene::Team),
            ["Builder 1", "Builder 2", "Builder 3", "Tester"]
        );
        assert_eq!(names(Scene::TeamOne), ["Explorer"]);
    }

    #[test]
    fn a_name_that_claude_gave_stays() {
        let given = names(Scene::TeamNamed);
        assert!(
            given.iter().all(|name| !name.contains("Builder")),
            "{given:?}"
        );
    }

    #[test]
    fn no_two_agents_of_a_crowd_share_a_name() {
        let crowd = names(Scene::TeamCrowd);
        let each: std::collections::HashSet<_> = crowd.iter().collect();
        assert_eq!(each.len(), crowd.len(), "{crowd:?}");
    }
}
