use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::{App, AppContext as _, Context, Task};

use crate::carried::{self, Seen};
use crate::motion;
use crate::session::SessionView;
use crate::tokens::shelf;

const MOST: usize = 64;

pub(in crate::session) enum Face {
    Looking(#[expect(dead_code, reason = "dropping it stops the look")] Task<()>),
    Here(Rc<Seen>, Instant),
    Gone,
}

#[derive(Default)]
pub(in crate::session) struct Album {
    faces: HashMap<PathBuf, Face>,
    order: VecDeque<PathBuf>,
}

impl Album {
    pub(in crate::session) fn face(&self, path: &Path) -> Option<&Face> {
        self.faces.get(path)
    }

    pub(in crate::session) fn forget(&mut self, path: &Path, cx: &mut App) {
        self.order.retain(|known| known != path);
        if let Some(Face::Here(seen, _)) = self.faces.remove(path)
            && let Some(still) = &seen.still
        {
            cx.drop_image(still.clone(), None);
        }
    }

    fn forget_the_oldest(&mut self, cx: &mut App) {
        while self.order.len() > MOST {
            let Some(oldest) = self.order.front().cloned() else {
                return;
            };
            self.forget(&oldest, cx);
        }
    }
}

impl SessionView {
    pub(in crate::session) fn look_at(&mut self, path: &Path, cx: &mut Context<Self>) {
        let album = &mut self.shelf.album;
        if album.faces.contains_key(path) {
            return;
        }
        let (file, key) = (path.to_path_buf(), path.to_path_buf());
        let seen = cx.background_spawn(async move { carried::look(&file, shelf::THUMB) });
        let look = cx.spawn(async move |this, cx| {
            let seen = seen.await;
            this.update(cx, |view, cx| {
                let face = match seen {
                    Some(seen) => Face::Here(Rc::new(seen), motion::now(cx)),
                    None => Face::Gone,
                };
                if let Some(known) = view.shelf.album.faces.get_mut(&key) {
                    *known = face;
                }
                cx.notify();
            })
            .ok();
        });
        album.faces.insert(path.to_path_buf(), Face::Looking(look));
        album.order.push_back(path.to_path_buf());
        album.forget_the_oldest(cx);
    }
}
