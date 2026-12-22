mod lender;
mod record;
mod seat;
mod tools;

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, PoisonError, Weak};

use ade_board::{Board, BoardState, LaneState, RunState, Seats, Shelf};
use ade_core::SessionId;
use tokio::sync::watch;

pub(super) use record::{Tape, claim_in};
pub use seat::SCENARIO;
pub(super) use tools::answer;

use super::{ScreenView, Shared, Toolbox};
use lender::Lender;

const REPORTS: &str = "reports";

pub(super) struct Boards {
    board: OnceLock<Board>,
    lender: OnceLock<Arc<Lender>>,
    reports: PathBuf,
}

impl Boards {
    pub(super) fn at(home: &Path) -> Self {
        Self {
            board: OnceLock::new(),
            lender: OnceLock::new(),
            reports: home.join(REPORTS),
        }
    }

    fn lender(&self, shared: &Arc<Shared>) -> &Arc<Lender> {
        self.lender
            .get_or_init(|| Arc::new(Lender::of(Arc::downgrade(shared), shared)))
    }

    fn board(&self, shared: &Arc<Shared>) -> &Board {
        self.board.get_or_init(|| {
            let seats: Arc<dyn Seats> = Arc::clone(self.lender(shared)) as Arc<dyn Seats>;
            Board::new(seats, &self.reports)
        })
    }

    pub(super) fn stop_for(&self, session: SessionId) {
        if let Some(board) = self.board.get() {
            board.stop_for(&session.to_string());
        }
    }

    pub(super) fn stop_all(&self) {
        if let Some(board) = self.board.get() {
            board.stop_all();
        }
        if let Some(lender) = self.lender.get() {
            lender.close();
        }
    }
}

impl Toolbox {
    pub fn works_in(&self, session: SessionId, folder: &Path) {
        let mut folders = self
            .shared
            .folders
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        folders.insert(session, folder.to_path_buf());
    }

    pub fn board(&self) -> BoardView {
        BoardView {
            board: self.shared.boards.board(&self.shared).clone(),
            shared: Arc::downgrade(&self.shared),
        }
    }

    fn shelf(&self, session: SessionId) -> Result<Shelf, String> {
        let folders = self
            .shared
            .folders
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        folders
            .get(&session)
            .map(|folder| Shelf::of(folder))
            .ok_or_else(|| "Usta does not know the project folder of this session.".to_owned())
    }
}

#[derive(Clone)]
pub struct BoardView {
    board: Board,
    shared: Weak<Shared>,
}

impl BoardView {
    pub fn state(&self) -> watch::Receiver<Arc<BoardState>> {
        self.board.state()
    }

    pub fn stop(&self, run: &str) -> bool {
        self.board.stop(run)
    }

    pub fn screen(&self, run: &RunState, lane: &LaneState) -> Option<ScreenView> {
        let wanted = lane.screen.as_deref()?;
        let shared = self.shared.upgrade()?;
        let own = shared
            .boards
            .lender
            .get()
            .map(|lender| Arc::clone(&lender.bench));
        let owner: Option<SessionId> = run.owner.parse().ok();
        let owners = owner.and_then(|owner| shared.benches().get(&owner).cloned());
        own.into_iter().chain(owners).find_map(|bench| {
            let screen = bench.screens().into_iter().find(|it| it.id == wanted)?;
            Some(ScreenView { screen, bench })
        })
    }
}
