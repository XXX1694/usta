use ade_core::EventBus;
use ade_host::{Place, claim};
use ade_ui::terminals::link_to_the_host;
use tokio::runtime::Runtime;

use crate::own_process::ran_in_its_own_process;

const BEHIND_A_CLOSED_DOOR: bool = false;

#[test]
fn a_host_that_holds_the_history_is_found_also_behind_a_closed_door() {
    if ran_in_its_own_process() {
        return;
    }
    let (runtime, folder) = (Runtime::new().unwrap(), tempfile::tempdir().unwrap());
    let (data, bus) = (folder.path().join("data"), EventBus::new(8));
    let store = data.join("usta.db");
    let links = || link_to_the_host(runtime.handle(), &data, &store, &bus, BEHIND_A_CLOSED_DOOR);
    assert!(links().is_none(), "nobody holds it");
    let holds = || claim(&Place::of(&data)).unwrap().unwrap();
    drop(holds());
    assert!(links().is_none(), "who held it has left");
    let _held = holds();
    assert!(links().is_some(), "two would write one history");
}
