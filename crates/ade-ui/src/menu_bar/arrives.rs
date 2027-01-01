use std::cell::Cell;
use std::rc::Rc;

use ade_core::SessionId;
use gpui_kit::{App, Entity};

use crate::cockpit::Cockpit;

pub fn opens_on(session: SessionId, cockpit: &Entity<Cockpit>, cx: &mut App) {
    let wished = Rc::new(Cell::new(true));
    let looks = move |cockpit: Entity<Cockpit>, cx: &mut App| {
        let is_known = cockpit.read(cx).state().session(session).is_some();
        if is_known && wished.replace(false) {
            cockpit.update(cx, |cockpit, cx| cockpit.open_session(session, cx));
        }
    };
    looks.clone()(cockpit.clone(), cx);
    cx.observe(cockpit, looks).detach();
}
