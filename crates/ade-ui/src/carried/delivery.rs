use std::path::PathBuf;
use std::time::Instant;

use gpui_kit::{BackgroundExecutor, FutureExt as _};
use tokio::sync::mpsc::UnboundedReceiver;

use super::{Board, Came, Failed, settle, still_there};
use crate::tokens::shelf::{LATE, PATIENCE};

pub(crate) enum News {
    Promised(usize),
    Came(Came),
    Late,
    Over(Failed),
}

#[derive(PartialEq, Eq)]
enum Stage {
    Waits,
    Ends,
    Over,
}

pub(crate) struct Delivery {
    folder: PathBuf,
    coming: UnboundedReceiver<Came>,
    stage: Stage,
    since: Option<Instant>,
    promised: usize,
    answered: usize,
    has_come: bool,
    is_late: bool,
    replaced: usize,
    why: Failed,
}

impl Delivery {
    pub(super) fn new(folder: PathBuf, coming: UnboundedReceiver<Came>) -> Self {
        Self {
            folder,
            coming,
            stage: Stage::Waits,
            since: None,
            promised: 1,
            answered: 0,
            has_come: false,
            is_late: false,
            replaced: 0,
            why: Failed::NotCome,
        }
    }

    pub(crate) async fn next(&mut self, clock: &BackgroundExecutor) -> Option<News> {
        loop {
            match self.stage {
                Stage::Waits if self.answered >= self.promised => self.stage = Stage::Ends,
                Stage::Waits => {
                    if let Some(news) = self.wait(clock).await {
                        return Some(news);
                    }
                }
                Stage::Ends => {
                    if !std::mem::replace(&mut self.has_come, true)
                        && let Some(left) = still_there(&self.folder)
                        && let Some(file) = self.read(left, clock).await
                    {
                        self.replaced = usize::from(self.promised == 1);
                        return Some(News::Came(file));
                    }
                    self.stage = Stage::Over;
                    return Some(News::Over(self.why));
                }
                Stage::Over => match self.coming.recv().await? {
                    Came::Promised(_) | Came::Nothing | Came::OnBoard(_) => {}
                    _ if self.replaced > 0 => self.replaced -= 1,
                    came => return Some(News::Came(came)),
                },
            }
        }
    }

    async fn read(&mut self, board: Board, clock: &BackgroundExecutor) -> Option<Came> {
        let settled = clock.spawn(async move { settle(Came::OnBoard(board)) });
        match settled.await {
            Ok(file) => Some(Came::File(file)),
            Err(why) => {
                self.why = why;
                None
            }
        }
    }

    async fn wait(&mut self, clock: &BackgroundExecutor) -> Option<News> {
        let since = *self.since.get_or_insert_with(|| clock.now());
        let patience = if self.is_late { PATIENCE } else { LATE };
        let left = patience.saturating_sub(clock.now().saturating_duration_since(since));
        match self.coming.recv().with_timeout(left, clock).await {
            Ok(Some(Came::Promised(count))) => {
                self.promised = count.max(1);
                return Some(News::Promised(self.promised));
            }
            Ok(Some(Came::Nothing)) => self.answered += 1,
            Ok(Some(Came::OnBoard(board))) => {
                self.answered += 1;
                self.has_come = true;
                return self.read(board, clock).await.map(News::Came);
            }
            Ok(Some(came)) => {
                self.answered += 1;
                self.has_come = true;
                self.since = None;
                return Some(News::Came(came));
            }
            Err(_) if !self.is_late => {
                self.is_late = true;
                return Some(News::Late);
            }
            Ok(None) | Err(_) => self.stage = Stage::Ends,
        }
        None
    }
}
