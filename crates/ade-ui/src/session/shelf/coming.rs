use std::collections::VecDeque;
use std::path::PathBuf;

use ade_core::SessionId;
use gpui_kit::component::input::Paste;
use gpui_kit::{AppContext as _, AsyncWindowContext, Context, ExternalPaths, WeakEntity, Window};

use super::state::Copied;
use super::{MOST_PROMISED, SessionView, Stands};
use crate::carried::{self, Came, Delivery, Failed, Guard, News, Pasted};

struct Waiting {
    view: WeakEntity<SessionView>,
    session: SessionId,
    pending: VecDeque<u64>,
    lost: VecDeque<u64>,
}

fn copied(came: &Came) -> Option<Copied> {
    match came {
        Came::OnBoard(board) => Some(Copied {
            board: board.name.clone(),
            written: board.written,
        }),
        _ => None,
    }
}

impl SessionView {
    pub fn drop_files(
        &mut self,
        dropped: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.shown else {
            return;
        };
        match carried::claim(dropped.paths()) {
            Some(delivery) => self.wait_for_a_gift(session, delivery, window, cx),
            None => self.put_files(session, dropped.paths(), window, cx),
        }
        self.focus_composer(window, cx);
    }

    pub(in crate::session) fn paste_files(
        &mut self,
        _: &Paste,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((session, pasted)) = self.shown.zip(carried::to_paste(cx)) else {
            return;
        };
        cx.stop_propagation();
        match pasted {
            Pasted::Files(paths) => self.put_files(session, &paths, window, cx),
            Pasted::Picture(came) => {
                let copied = copied(&came);
                if copied
                    .as_ref()
                    .is_some_and(|copied| self.shelf.is_reading(session, copied))
                {
                    return;
                }
                let piece = self.lay(session, Stands::Coming { is_late: false }, cx);
                if let Some(laid) = self.shelf.piece_mut(session, piece) {
                    laid.read_from = copied;
                }
                self.settle_into(session, piece, came, window, cx);
            }
        }
    }

    pub(super) fn turn_a_picture(
        &mut self,
        session: SessionId,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let piece = self.lay(session, Stands::Coming { is_late: false }, cx);
        if let Some(piece) = self.shelf.piece_mut(session, piece) {
            piece.source = Some(path.clone());
        }
        let folder = carried::fresh_folder(cx);
        let turned = cx.background_spawn(async move { carried::turned(&path, &folder) });
        cx.spawn_in(window, async move |this, cx| {
            let path = turned.await;
            this.update_in(cx, |view, window, cx| {
                view.landed(session, piece, path, window, cx);
            })
            .ok();
        })
        .detach();
    }

    fn settle_into(
        &self,
        session: SessionId,
        piece: u64,
        came: Came,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (guard, mut questions) = Guard::new();
        let settled = cx.background_spawn(async move { carried::settle_guarded(came, &guard) });
        cx.spawn_in(window, async move |this, cx| {
            while let Some(asked) = questions.next().await {
                let is_guarded = cx.update(|_, cx| carried::is_guarded(cx));
                asked.send(is_guarded.unwrap_or(false)).ok();
            }
            let path = settled.await;
            this.update_in(cx, |view, window, cx| {
                let path = path.map_err(|why| carried::told_why(why, cx));
                view.landed(session, piece, path, window, cx);
            })
            .ok();
        })
        .detach();
    }

    fn landed(
        &mut self,
        session: SessionId,
        piece: u64,
        path: Result<PathBuf, Failed>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let holds_the_message = path.is_err() && self.shelf.is_promised(session);
        if holds_the_message {
            self.shelf.take_the_promise_back(session);
        }
        if let Some(piece) = self.shelf.piece_mut(session, piece) {
            piece.stands = match path {
                Ok(path) => Stands::Here(path),
                Err(why) => Stands::Lost {
                    why,
                    holds_the_message,
                },
            };
            self.shelf_changed(session, cx);
            self.keep_the_promise(session, window, cx);
        }
    }

    fn are_late(&mut self, session: SessionId, pieces: &VecDeque<u64>, cx: &mut Context<Self>) {
        for piece in pieces {
            if let Some(piece) = self.shelf.piece_mut(session, *piece)
                && let Stands::Coming { is_late } = &mut piece.stands
            {
                *is_late = true;
                cx.notify();
            }
        }
    }

    fn wait_for_a_gift(
        &mut self,
        session: SessionId,
        mut delivery: Delivery,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let first = self.lay(session, Stands::Coming { is_late: false }, cx);
        let mut waiting = Waiting {
            view: cx.weak_entity(),
            session,
            pending: VecDeque::from([first]),
            lost: VecDeque::new(),
        };
        cx.spawn_in(window, async move |_, cx| {
            let clock = cx.background_executor().clone();
            while let Some(news) = delivery.next(&clock).await {
                waiting.hear(news, cx).await;
            }
        })
        .detach();
    }
}

impl Waiting {
    async fn hear(&mut self, news: News, cx: &mut AsyncWindowContext) {
        let session = self.session;
        match news {
            News::Promised(count) => {
                let more = count.min(MOST_PROMISED).saturating_sub(self.pending.len());
                let laid = self.view.update(cx, |view, cx| {
                    (0..more)
                        .map(|_| view.lay(session, Stands::Coming { is_late: false }, cx))
                        .collect::<Vec<u64>>()
                });
                self.pending.extend(laid.unwrap_or_default());
            }
            News::Late => {
                self.view
                    .update(cx, |view, cx| view.are_late(session, &self.pending, cx))
                    .ok();
            }
            News::Came(came) => {
                let settled = cx.background_spawn(async move { carried::settle(came) });
                let path = settled.await;
                let piece = self.pending.pop_front().or(self.lost.pop_front());
                self.put(piece, path, cx);
            }
            News::Over(why) => {
                self.lost = std::mem::take(&mut self.pending);
                self.view
                    .update_in(cx, |view, window, cx| {
                        for piece in &self.lost {
                            view.landed(session, *piece, Err(why), window, cx);
                        }
                    })
                    .ok();
            }
        }
    }

    fn put(&self, piece: Option<u64>, path: Result<PathBuf, Failed>, cx: &mut AsyncWindowContext) {
        let session = self.session;
        self.view
            .update_in(cx, |view, window, cx| match (piece, path) {
                (Some(piece), path) => view.landed(session, piece, path, window, cx),
                (None, Ok(path)) => view.put_files(session, &[path], window, cx),
                (None, Err(_)) => {}
            })
            .ok();
    }
}
