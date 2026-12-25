use std::collections::HashMap;

use ade_core::SessionId;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Window};

use super::keys::Keys;
use super::row::{Row, height};
use super::shown::Shown;
use crate::cockpit::Cockpit;
use crate::ids;
use crate::kept::still;
use crate::lazy::{Lazy, lazy};

#[derive(Default)]
pub(super) struct Rows(HashMap<SessionId, Entity<Row>>);

impl Rows {
    pub(super) fn kept(window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(ids::HOME_ROWS, cx, |_, _| Self::default())
    }

    pub(super) fn leaves_only(&mut self, listed: &[SessionId]) {
        self.0.retain(|id, _| listed.contains(id));
    }

    pub(super) fn drawn(
        &mut self,
        shown: Shown,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        cx: &mut App,
    ) -> Lazy {
        let (id, height, is_here) = (shown.id, height(shown.leaf), shown.hand.is_here);
        let (row, is_the_same) = match self.0.get(&id) {
            Some(row) => (row.clone(), row.update(cx, |row, _| row.takes(shown))),
            None => {
                let (cockpit, keys) = (cockpit.clone(), keys.clone());
                let row = cx.new(|_| Row::new(cockpit, keys, shown));
                self.0.insert(id, row.clone());
                (row, true)
            }
        };
        lazy(height, is_here, move |window, _| {
            still(row, height, is_the_same, window)
        })
    }
}
