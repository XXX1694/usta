use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::{App, AppContext as _, Context, Task};

use crate::carried::{self, Seen};
use crate::motion;
use crate::session::SessionView;
use crate::tokens::shelf;

const MOST: usize = 64;
const IN_SIGHT: Duration = Duration::from_secs(2);

pub(in crate::session) enum Face {
    Looking(#[expect(dead_code, reason = "dropping it stops the look")] Task<()>),
    Here(Rc<Seen>, Instant),
    Gone,
}

#[derive(Default)]
pub(in crate::session) struct Album {
    faces: HashMap<PathBuf, Face>,
    seen: HashMap<PathBuf, Instant>,
}

impl Album {
    pub(in crate::session) fn face(&self, path: &Path) -> Option<&Face> {
        self.faces.get(path)
    }

    pub(in crate::session) fn forget(&mut self, path: &Path, cx: &mut App) {
        self.seen.remove(path);
        if let Some(Face::Here(seen, _)) = self.faces.remove(path)
            && let Some(still) = &seen.still
        {
            cx.drop_image(still.clone(), None);
        }
    }

    fn forget_what_nobody_sees(&mut self, now: Instant, cx: &mut App) {
        let spare = self.faces.len().saturating_sub(MOST);
        for path in unseen(&self.seen, now, spare) {
            self.forget(&path, cx);
        }
    }
}

fn unseen(seen: &HashMap<PathBuf, Instant>, now: Instant, spare: usize) -> Vec<PathBuf> {
    let mut old: Vec<(&PathBuf, Instant)> = seen
        .iter()
        .map(|(path, at)| (path, *at))
        .filter(|(_, at)| now.saturating_duration_since(*at) > IN_SIGHT)
        .collect();
    old.sort_by_key(|(_, at)| *at);
    let old = old.into_iter().take(spare);
    old.map(|(path, _)| path.clone()).collect()
}

impl SessionView {
    pub(in crate::session) fn look_at(&mut self, path: &Path, cx: &mut Context<Self>) {
        let now = motion::now(cx);
        let album = &mut self.shelf.album;
        album.seen.insert(path.to_path_buf(), now);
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
        album.forget_what_nobody_sees(now, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_in_sight_is_never_forgotten() {
        let start = Instant::now();
        let later = start + IN_SIGHT * 2;
        let seen: HashMap<PathBuf, Instant> = (0..100)
            .map(|at| {
                let when = if at < 30 { start } else { later };
                (PathBuf::from(format!("/{at}.png")), when)
            })
            .collect();
        assert_eq!(unseen(&seen, later, 36).len(), 30);
        assert_eq!(unseen(&seen, later, 10).len(), 10);
        assert!(unseen(&seen, start, 36).is_empty());
    }
}
