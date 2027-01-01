use ade_core::ProjectId;
use ade_core::week::Opened;
use gpui_kit::{Context, Entity};

use super::{CenterView, Cockpit};
use crate::board::{Desk, Place, Wish};
use crate::week;

impl Cockpit {
    pub fn desk(&self) -> &Entity<Desk> {
        &self.desk
    }

    fn show_board(&mut self, cx: &mut Context<Self>) {
        self.turn_from_commit();
        if self.view != CenterView::Board {
            week::opened(Opened::Board, self.pen(), cx);
        }
        self.view = CenterView::Board;
        cx.notify();
    }

    pub fn open_board_at(&mut self, place: Place, cx: &mut Context<Self>) {
        self.desk.update(cx, |desk, cx| desk.show(place, cx));
        self.show_board(cx);
    }

    pub fn open_start(
        &mut self,
        project: Option<ProjectId>,
        scenario: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let wish = Wish { project, scenario };
        self.desk.update(cx, |desk, cx| desk.wish_for(wish, cx));
        self.show_board(cx);
    }

    pub fn open_board(&mut self, cx: &mut Context<Self>) {
        let owner = self.shown_session().map(|id| id.to_string());
        let going = self.desk.read(cx).going(owner.as_deref());
        match going.map(|run| run.id.clone()) {
            Some(id) => self.open_board_at(Place::Run(id), cx),
            None => self.open_start(None, None, cx),
        }
    }
}
