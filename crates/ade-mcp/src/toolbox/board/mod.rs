mod ledger;
mod lender;
mod orders;
mod record;
mod seat;
mod shown;
mod steps;
mod tools;

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, PoisonError, Weak};
use std::time::Duration;

use ade_board::{Board, BoardState, LaneState, RunState, Seats, Shelf};
use ade_core::SessionId;
use tokio::sync::watch;

pub(super) use record::{Tape, claim_in};
pub use seat::SCENARIO;
pub(super) use shown::plan_of;
pub(super) use steps::types_a_password as a_step_types_a_password;
pub(super) use tools::answer;

use super::machine::Machine;
use super::{ScreenView, Shared, Toolbox};
use ledger::{Honest, Ledger};
use lender::Lender;
use shown::Shown;

const REPORTS: &str = "reports";
const TIME_TO_PUT_BACK: Duration = Duration::from_secs(15);

pub(super) struct Boards {
    board: OnceLock<Board>,
    lender: OnceLock<Arc<Lender>>,
    reports: PathBuf,
    ledger: Arc<Ledger>,
    shown: Shown,
}

impl Boards {
    pub(super) fn at(home: &Path) -> Self {
        let reports = home.join(REPORTS);
        Self {
            board: OnceLock::new(),
            lender: OnceLock::new(),
            ledger: Ledger::at(&reports),
            reports,
            shown: Shown::default(),
        }
    }

    pub(super) fn honest(&self, machine: Arc<dyn Machine>) -> Arc<dyn Machine> {
        Honest::over(machine, Arc::clone(&self.ledger))
    }

    fn lender(&self, shared: &Arc<Shared>) -> &Arc<Lender> {
        self.lender
            .get_or_init(|| Arc::new(Lender::of(shared, &self.ledger)))
    }

    fn board(&self, shared: &Arc<Shared>) -> &Board {
        self.board.get_or_init(|| {
            let seats: Arc<dyn Seats> = Arc::clone(self.lender(shared)) as Arc<dyn Seats>;
            match shared.machine.rules() {
                Some(rules) => Board::with(seats, &self.reports, rules.limit, rules.patience)
                    .keeping_time_with(rules.clock)
                    .told_of_short_memory_by(|| false),
                None => Board::new(seats, &self.reports),
            }
        })
    }

    pub(super) fn end_for(&self, session: SessionId) {
        self.shown.forget(session);
        self.end(Some(&session.to_string()));
    }

    pub(super) fn stop_all(&self) {
        if let Some(board) = self.board.get() {
            board.end(None, Duration::ZERO);
        }
    }

    pub(super) fn end_runs(&self) -> bool {
        self.end(None)
    }

    fn end(&self, owner: Option<&str>) -> bool {
        let board = self.board.get();
        let is_over = board.is_none_or(|board| board.end(owner, TIME_TO_PUT_BACK));
        if !is_over {
            tracing::warn!("a run did not end in time, a device may keep its settings");
        }
        is_over
    }

    pub(super) fn end_all(&self) {
        self.end(None);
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

    pub(super) fn folder(&self, session: SessionId) -> Option<PathBuf> {
        let folders = self
            .shared
            .folders
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        folders.get(&session).cloned()
    }

    fn shelf(&self, session: SessionId) -> Result<Shelf, String> {
        self.folder(session)
            .map(|folder| Shelf::of(&folder))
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

    pub fn keep_looks(&self, wanted: bool) {
        self.board.keep_looks(wanted);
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
