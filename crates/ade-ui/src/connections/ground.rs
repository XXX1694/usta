use std::path::Path;
use std::sync::Arc;

use ade_core::{ProjectId, time};
use ade_project::knowledge::{Owner, Places, ServersHere, servers_here};
use ade_services::ToolWeights;
use gpui_kit::Context;

use super::{Connections, Weighed};
use crate::cockpit::Person;

pub(super) const OWN_SERVER: &str = "usta";
pub(super) const OWN_CARD: &str = "built-in";
const CONNECTOR: &str = "claude.ai ";

#[derive(Clone, Debug)]
pub struct Ground {
    pub places: Places,
    pub here: ServersHere,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Origin {
    Written(Owner),
    Connector,
    Unknown,
}

pub(super) fn carries_our_name(listed: &str) -> bool {
    let letters = listed.chars().filter(|letter| letter.is_alphanumeric());
    letters.flat_map(char::to_lowercase).eq(OWN_SERVER.chars())
}

impl Ground {
    pub(super) fn read(root: &Path, person: &Person) -> Self {
        let places = Places::around(root, &person.home, person.config.as_deref());
        let here = servers_here(&places, &[]);
        Self { places, here }
    }

    pub(super) fn origin_of(&self, listed: &str) -> Origin {
        match self.here.source_of(listed) {
            Some(source) => Origin::Written(source.owner.clone()),
            None if listed.starts_with(CONNECTOR) => Origin::Connector,
            None => Origin::Unknown,
        }
    }
}

impl Connections {
    pub fn is_unfolded(&self, project: ProjectId, server: &str) -> bool {
        self.unfolded.contains(&(project, server.to_owned()))
    }

    pub fn unfold(&mut self, project: ProjectId, server: &str, cx: &mut Context<Self>) {
        let key = (project, server.to_owned());
        if !self.unfolded.remove(&key) {
            self.unfolded.insert(key);
        }
        cx.notify();
    }

    pub fn pretend_the_ground(
        &mut self,
        project: ProjectId,
        ground: Ground,
        counted: Option<ToolWeights>,
        cx: &mut Context<Self>,
    ) {
        if let Some(checked) = self.checked.get_mut(&project) {
            checked.ground = Some(Arc::new(ground));
        }
        if let Some(counted) = counted {
            let weighed = Weighed {
                at: time::now(),
                told: Ok(Arc::new(counted)),
            };
            self.weights.pretend(project, weighed);
        }
        cx.notify();
    }
}
