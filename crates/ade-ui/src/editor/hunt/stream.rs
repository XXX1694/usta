use std::mem;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ade_files::search::{Ask, InFile, Overlay, Search};
use gpui_kit::component::input::Rope;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Task};

use super::Stop;
use crate::editor;
use crate::tokens::motion;

pub(crate) struct Quest {
    pub(crate) root: PathBuf,
    pub(crate) ask: Ask,
    pub(crate) unsaved: Vec<(PathBuf, Rope)>,
}

pub(crate) fn stream<T: 'static>(
    quest: Quest,
    stop: &Stop,
    cx: &Context<T>,
    met: impl Fn(&mut T, Vec<InFile>, bool, &mut Context<T>) + 'static,
) -> Task<()> {
    let stop = stop.flag();
    cx.spawn(async move |this, cx| {
        let clock = cx.background_executor().clone();
        clock.timer(motion::FAST).await;
        let heap: Arc<Mutex<Vec<InFile>>> = Arc::default();
        let puts = Arc::clone(&heap);
        let mut search = cx.background_spawn(async move {
            let Quest { root, ask, unsaved } = quest;
            let texts = unsaved.into_iter();
            let over: Overlay = texts
                .map(|(path, text)| (path, text.to_string().into()))
                .collect();
            if let Ok(search) = Search::new(&root, &ask) {
                search.run(&over, editor::is_private, &stop, |file| {
                    if let Ok(mut heap) = puts.lock() {
                        heap.push(file);
                    }
                });
            }
        });
        loop {
            let is_over = tokio::select! {
                biased;
                () = &mut search => true,
                () = clock.timer(motion::STEP) => false,
            };
            let found = heap.lock().map(|mut heap| mem::take(&mut *heap));
            let found = found.unwrap_or_default();
            let is_here = this.update(cx, |this, cx| met(this, found, is_over, cx));
            if is_over || is_here.is_err() {
                return;
            }
        }
    })
}
