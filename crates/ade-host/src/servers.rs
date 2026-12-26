use std::sync::Arc;

use ade_forge::{Doors, OnThisMac};
use ade_terminal::default_shell;

pub(crate) fn on_this_mac() -> Arc<dyn Doors> {
    let doors = OnThisMac::new(default_shell(), ade_git::is_in_the_history);
    Arc::new(doors)
}
