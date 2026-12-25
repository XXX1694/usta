use std::path::{Path, PathBuf};

use ade_core::team::Member;
use ade_core::{EventId, Picture, Standing};
use gpui_kit::component::{ActiveTheme, Icon, Sizable, Size, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, Pixels, Role as Aria, SharedString, div};

use super::words::{AN_AGENT, MAIN};
use crate::crew::{Names, capitalized, role_of};
use crate::fill;
use crate::format::without_the_machine;
use crate::ids;
use crate::look::ActiveLook as _;
use crate::tokens::{size, team};

const MAIN_WITHIN: &str = "the main agent";
const MOST_NAMED: usize = 3;

pub(super) struct Cast {
    names: Names,
    root: PathBuf,
}

impl Cast {
    pub(super) fn of(picture: &Picture, root: &Path) -> Self {
        Self {
            names: Names::of(picture),
            root: root.to_owned(),
        }
    }

    pub(super) fn near(&self, text: &str) -> String {
        without_the_machine(text, &self.root)
    }

    pub(super) fn name(&self, key: Option<EventId>) -> String {
        match key {
            None => MAIN.to_owned(),
            Some(key) => self.names.short(key).unwrap_or(AN_AGENT).to_owned(),
        }
    }

    pub(super) fn within(&self, key: Option<EventId>) -> String {
        match key {
            Some(_) => self.name(key),
            None => MAIN_WITHIN.to_owned(),
        }
    }

    pub(super) fn together(&self, keys: &[Option<EventId>]) -> String {
        let told = keys.len().min(MOST_NAMED);
        let names: Vec<String> = keys[..told].iter().map(|key| self.name(*key)).collect();
        match (names.split_last(), keys.len() - told) {
            (None, _) => String::new(),
            (Some((only, [])), 0) => only.clone(),
            (Some((last, first)), 0) => format!("{} and {last}", first.join(", ")),
            (Some(_), more) => format!("{} and {more} more", names.join(", ")),
        }
    }
}

pub(super) fn wire(cx: &App) -> Hsla {
    cx.look().team.wire
}

pub(super) fn ink(standing: Standing, cx: &App) -> Hsla {
    match standing.is_open() {
        true => fill::soft(cx),
        false => fill::idle(cx),
    }
}

pub(super) fn sign(member: &Member, side: Pixels, ink: Hsla) -> Icon {
    Icon::new(role_of(member).icon())
        .with_size(Size::Size(side))
        .text_color(ink)
}

pub(super) fn mark(member: &Member, line: Pixels, cx: &App) -> AnyElement {
    let slot = h_flex().flex_none().w(team::SLOT).h(line).justify_center();
    if member.is_main() {
        let root = div()
            .size(team::ROOT)
            .rounded_full()
            .bg(cx.theme().muted_foreground);
        return slot.child(root).into_any_element();
    }
    slot.id(ids::team_role(member.key()))
        .role(Aria::Image)
        .aria_label(SharedString::from(capitalized(member.kind())))
        .child(sign(member, size::ICON.px(), ink(member.standing(), cx)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use ade_core::{Scene, Teams};

    use super::*;

    fn cast(scene: Scene) -> (Cast, Vec<Option<EventId>>) {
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
        let keys = picture.members.iter().map(Member::key).collect();
        (cast, keys)
    }

    #[test]
    fn nobody_is_called_by_a_task_alone() {
        let (cast, keys) = cast(Scene::Team);
        assert_eq!(cast.name(keys[2]), "Builder 3");
        assert_eq!(cast.name(None), "Main agent");
        assert_eq!(cast.within(None), "the main agent");
        assert_eq!(cast.name(Some(EventId::new())), "An agent");
    }

    #[test]
    fn several_agents_are_named_in_one_breath() {
        let (cast, keys) = cast(Scene::Team);
        assert_eq!(cast.together(&keys[..1]), "Builder 1");
        assert_eq!(cast.together(&keys[..2]), "Builder 1 and Builder 2");
        assert_eq!(
            cast.together(&keys[..3]),
            "Builder 1, Builder 2 and Builder 3"
        );
        assert_eq!(
            cast.together(&keys),
            "Builder 1, Builder 2, Builder 3 and 1 more"
        );
    }
}
