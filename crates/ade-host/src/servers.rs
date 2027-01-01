use std::sync::Arc;

use ade_forge::{Doors, OnThisMac};
use ade_terminal::default_shell;

use crate::awake::{Lid, NoLid};
use crate::lamp::Lamp;
use crate::queue::{Probe, Room};

fn on_this_mac() -> Arc<dyn Doors> {
    let doors = OnThisMac::new(default_shell(), ade_git::is_in_the_history);
    Arc::new(doors)
}

pub struct Mac {
    pub feels: Probe,
    pub doors: Arc<dyn Doors>,
    pub room: Room,
    pub lid: Box<dyn Lid>,
    pub lamp: Option<Lamp>,
}

impl Mac {
    pub fn itself() -> Self {
        Self {
            feels: Arc::new(ade_bridge::reaches_claude),
            doors: on_this_mac(),
            room: Arc::new(ade_core::disk::free_space),
            lid: Box::new(NoLid),
            lamp: None,
        }
    }
}
