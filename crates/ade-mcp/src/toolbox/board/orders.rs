use ade_board::{Archived, Limit, Order, archive};

use super::BoardView;
use crate::toolbox::machine::Listed;

impl BoardView {
    pub fn limit(&self) -> Limit {
        self.board.limit()
    }

    pub fn devices(&self) -> Vec<Listed> {
        let shared = self.shared.upgrade();
        shared.map_or_else(Vec::new, |shared| shared.machine.list())
    }

    pub fn start(&self, order: Order) -> Result<String, String> {
        self.board.start(order)
    }

    pub fn stop_lane(&self, run: &str, lane: usize) -> bool {
        self.board.stop_lane(run, lane)
    }

    pub fn earlier(&self) -> Vec<Archived> {
        archive(self.board.reports())
    }
}
