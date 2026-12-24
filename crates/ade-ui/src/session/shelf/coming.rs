use std::path::PathBuf;

use ade_core::SessionId;
use gpui_kit::component::input::Paste;
use gpui_kit::{
    AppContext as _, AsyncWindowContext, Context, ExternalPaths, FutureExt as _, WeakEntity, Window,
};
use tokio::sync::mpsc::UnboundedReceiver;

use super::{SessionView, Stands};
use crate::carried::{self, Came, Pasted};
use crate::tokens::shelf;

struct Waiting {
    view: WeakEntity<SessionView>,
    session: SessionId,
    piece: u64,
    is_used: bool,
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
            Some((folder, coming)) => self.wait_for_a_gift(session, folder, coming, window, cx),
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
        let pasted = cx
            .read_from_clipboard()
            .and_then(|clipboard| carried::pasted(clipboard, cx));
        let Some((session, pasted)) = self.shown.zip(pasted) else {
            return;
        };
        cx.stop_propagation();
        match pasted {
            Pasted::Files(paths) => self.put_files(session, &paths, window, cx),
            Pasted::Picture(came) => {
                let piece = self.lay(session, Stands::Coming { is_late: false }, cx);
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
        let folder = carried::fresh_folder(cx);
        let turned = cx.background_spawn(async move { carried::turned(&path, &folder) });
        cx.spawn_in(window, async move |this, cx| {
            let path = Some(turned.await);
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
        let settled = cx.background_spawn(async move { carried::settle(came) });
        cx.spawn_in(window, async move |this, cx| {
            let path = settled.await;
            this.update_in(cx, |view, window, cx| {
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
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if path.is_none() {
            self.shelf.take_the_promise_back(session);
        }
        let pieces = self.shelf.places.get_mut(&session);
        let piece = pieces.and_then(|pieces| pieces.iter_mut().find(|known| known.id == piece));
        if let Some(piece) = piece {
            piece.stands = path.map_or(Stands::Lost, Stands::Here);
            self.shelf_changed(session, cx);
            self.keep_the_promise(session, window, cx);
        }
    }

    fn is_late(&mut self, session: SessionId, piece: u64, cx: &mut Context<Self>) {
        let pieces = self.shelf.places.get_mut(&session);
        let piece = pieces.and_then(|pieces| pieces.iter_mut().find(|known| known.id == piece));
        if let Some(Stands::Coming { is_late }) = piece.map(|piece| &mut piece.stands) {
            *is_late = true;
            cx.notify();
        }
    }

    fn wait_for_a_gift(
        &mut self,
        session: SessionId,
        folder: PathBuf,
        coming: UnboundedReceiver<Came>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let waiting = Waiting {
            view: cx.weak_entity(),
            session,
            piece: self.lay(session, Stands::Coming { is_late: false }, cx),
            is_used: false,
        };
        cx.spawn_in(window, async move |_, cx| {
            waiting.bring(folder, coming, cx).await;
        })
        .detach();
    }
}

impl Waiting {
    async fn bring(
        mut self,
        folder: PathBuf,
        mut coming: UnboundedReceiver<Came>,
        cx: &mut AsyncWindowContext,
    ) {
        let clock = cx.background_executor().clone();
        let started = clock.now();
        let (mut promised, mut refused, mut is_late) = (1, 0, false);
        while !self.is_used && refused < promised {
            let spent = clock.now().saturating_duration_since(started);
            let patience = if is_late {
                shelf::PATIENCE
            } else {
                shelf::LATE
            };
            let left = patience.saturating_sub(spent);
            match coming.recv().with_timeout(left, &clock).await {
                Ok(Some(Came::Promised(count))) => promised = count,
                Ok(Some(Came::Nothing)) => refused += 1,
                Ok(Some(came)) => self.lay(came, cx).await,
                Ok(None) => break,
                Err(_) if is_late => break,
                Err(_) => {
                    is_late = true;
                    let (session, piece) = (self.session, self.piece);
                    self.view
                        .update(cx, |view, cx| view.is_late(session, piece, cx))
                        .ok();
                }
            }
        }
        if !self.is_used {
            let left = carried::still_there(&folder).unwrap_or(Came::Nothing);
            self.lay(left, cx).await;
        }
        while let Some(came) = coming.recv().await {
            self.lay(came, cx).await;
        }
    }

    async fn lay(&mut self, came: Came, cx: &mut AsyncWindowContext) {
        let settled = cx.background_spawn(async move { carried::settle(came) });
        let path = settled.await;
        let session = self.session;
        let is_more = std::mem::replace(&mut self.is_used, true);
        self.view
            .update_in(cx, |view, window, cx| match (is_more, path) {
                (false, path) => view.landed(session, self.piece, path, window, cx),
                (true, Some(path)) => view.put_files(session, &[path], window, cx),
                (true, None) => {}
            })
            .ok();
    }
}
