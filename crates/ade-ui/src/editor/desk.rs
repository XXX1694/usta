use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

const MOST_RECENT: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Preview,
    ToStay,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    pub path: PathBuf,
    pub is_preview: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub file: String,
    pub folder: Option<String>,
}

#[derive(Debug, Default)]
pub struct Desk {
    tabs: Vec<Tab>,
    front: usize,
    recent: Vec<PathBuf>,
}

impl Desk {
    pub fn again(mut tabs: Vec<Tab>, front: usize) -> Self {
        let mut seen = HashSet::new();
        let was_front = tabs.get(front).map(|tab| tab.path.clone());
        tabs.retain(|tab| seen.insert(tab.path.clone()));
        let front = tabs
            .iter()
            .position(|tab| Some(&tab.path) == was_front.as_ref());
        Self {
            front: front.unwrap_or(0),
            tabs,
            recent: Vec::new(),
        }
    }

    pub fn recent(&self) -> &[PathBuf] {
        &self.recent
    }

    pub fn recalls(&mut self, mut recent: Vec<PathBuf>) {
        let mut seen = HashSet::new();
        recent.retain(|path| seen.insert(path.clone()));
        self.recent = recent;
        self.is_seen();
    }

    fn is_seen(&mut self) {
        let Some(front) = self.front().map(Path::to_owned) else {
            return;
        };
        if front.to_str().is_some() {
            self.recent.retain(|path| *path != front);
            self.recent.insert(0, front);
            self.recent.truncate(MOST_RECENT);
        }
    }

    pub fn memory(&self) -> (Vec<Tab>, usize) {
        let front = self.front().map(Path::to_owned);
        let told = self.tabs.iter().filter(|tab| tab.path.to_str().is_some());
        let tabs: Vec<Tab> = told.cloned().collect();
        let front = tabs
            .iter()
            .position(|tab| Some(&tab.path) == front.as_ref());
        (tabs, front.unwrap_or(0))
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn front(&self) -> Option<&Path> {
        let front = self.tabs.get(self.front)?;
        Some(&front.path)
    }

    pub fn open(&mut self, path: &Path, how: How) -> Option<PathBuf> {
        let left = self.puts_in_front(path, how);
        self.is_seen();
        left
    }

    fn puts_in_front(&mut self, path: &Path, how: How) -> Option<PathBuf> {
        if let Some(at) = self.place_of(path) {
            self.front = at;
            self.tabs[at].is_preview &= how == How::Preview;
            return None;
        }
        let fresh = Tab {
            path: path.to_owned(),
            is_preview: how == How::Preview,
        };
        let taken = self.tabs.iter().position(|tab| tab.is_preview);
        if let Some(at) = taken.filter(|_| how == How::Preview) {
            self.front = at;
            let left = std::mem::replace(&mut self.tabs[at], fresh);
            return Some(left.path);
        }
        self.front = (self.front + 1).min(self.tabs.len());
        self.tabs.insert(self.front, fresh);
        None
    }

    pub fn moves(&mut self, from: &Path, to: &Path) {
        for path in self.recent.iter_mut().filter(|path| *path == from) {
            to.clone_into(path);
        }
        if self.place_of(to).is_some() {
            self.close(from);
        } else if let Some(at) = self.place_of(from) {
            self.tabs[at].path = to.to_owned();
        }
    }

    pub fn keep(&mut self, path: &Path) {
        if let Some(at) = self.place_of(path) {
            self.tabs[at].is_preview = false;
        }
    }

    pub fn close(&mut self, path: &Path) -> bool {
        let Some(at) = self.place_of(path) else {
            return false;
        };
        self.tabs.remove(at);
        let is_before = at < self.front;
        let last = self.tabs.len().saturating_sub(1);
        self.front = (self.front - usize::from(is_before)).min(last);
        true
    }

    pub fn step(&mut self, by: isize) {
        let count = self.tabs.len().cast_signed();
        if count > 0 {
            let next = (self.front.cast_signed() + by).rem_euclid(count);
            self.front = next.cast_unsigned();
            self.is_seen();
        }
    }

    pub fn names(&self) -> Vec<Name> {
        let mut alike: HashMap<String, Vec<&Path>> = HashMap::new();
        for tab in &self.tabs {
            let same = alike.entry(file_of(&tab.path)).or_default();
            same.push(&tab.path);
        }
        let named = |tab: &Tab| {
            let file = file_of(&tab.path);
            let others = alike.get(&file).into_iter().flatten();
            let others = others.copied().filter(|other| *other != tab.path);
            let folder = told_apart(&tab.path, &others.collect::<Vec<_>>());
            Name { file, folder }
        };
        self.tabs.iter().map(named).collect()
    }

    fn place_of(&self, path: &Path) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.path == path)
    }
}

fn file_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

fn folders_of(path: &Path) -> Vec<String> {
    let parts = path.parent().into_iter().flat_map(Path::components);
    let names = parts.filter_map(|part| match part {
        Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
        _ => None,
    });
    let mut names: Vec<String> = names.collect();
    names.reverse();
    names
}

fn told_apart(path: &Path, others: &[&Path]) -> Option<String> {
    let own = folders_of(path);
    let others: Vec<Vec<String>> = others.iter().map(|other| folders_of(other)).collect();
    if others.is_empty() || own.is_empty() {
        return None;
    }
    let is_alone = |depth: &usize| {
        let near = &own[..*depth];
        !others.iter().any(|other| other.starts_with(near))
    };
    let depth = (1..=own.len()).find(is_alone).unwrap_or(own.len());
    let shown: Vec<&str> = own[..depth].iter().rev().map(String::as_str).collect();
    Some(shown.join("/"))
}

pub fn in_view(widths: &[f32], front: usize, first: usize, room: f32) -> Range<usize> {
    let count = widths.len();
    let fits = |range: Range<usize>| widths[range].iter().sum::<f32>() <= room;
    if count == 0 || fits(0..count) {
        return 0..count;
    }
    let front = front.min(count - 1);
    let mut first = first.min(front);
    while first < front && !fits(first..front + 1) {
        first += 1;
    }
    let mut end = front + 1;
    while end < count && fits(first..end + 1) {
        end += 1;
    }
    while first > 0 && fits(first - 1..end) {
        first -= 1;
    }
    first..end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desk(paths: &[&str]) -> Desk {
        let mut desk = Desk::default();
        for path in paths {
            assert_eq!(desk.open(Path::new(path), How::ToStay), None);
        }
        desk
    }

    fn shown(desk: &Desk) -> String {
        let tabs = desk.tabs().iter().map(|tab| {
            let mark = if tab.is_preview { "~" } else { "" };
            let front = if desk.front() == Some(tab.path.as_path()) {
                "*"
            } else {
                ""
            };
            format!("{front}{mark}{}", tab.path.display())
        });
        tabs.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_new_tab_stands_behind_the_one_in_front() {
        let mut desk = desk(&["a", "b", "c"]);
        assert_eq!(shown(&desk), "a b *c");
        desk.open(Path::new("a"), How::ToStay);
        desk.open(Path::new("d"), How::ToStay);
        assert_eq!(shown(&desk), "a *d b c");
    }

    #[test]
    fn a_preview_gives_its_place_to_the_next_one_until_it_is_kept() {
        let mut desk = desk(&["a"]);
        assert_eq!(desk.open(Path::new("b"), How::Preview), None);
        let left = desk.open(Path::new("c"), How::Preview);
        assert_eq!(left, Some(PathBuf::from("b")));
        assert_eq!(shown(&desk), "a *~c");
        desk.keep(Path::new("c"));
        assert_eq!(desk.open(Path::new("d"), How::Preview), None);
        assert_eq!(shown(&desk), "a c *~d");
        desk.open(Path::new("d"), How::ToStay);
        assert_eq!(shown(&desk), "a c *d");
        desk.open(Path::new("a"), How::Preview);
        assert_eq!(shown(&desk), "*a c d", "an open tab does not become one");
    }

    #[test]
    fn after_a_close_the_neighbour_is_in_front() {
        for (front, closed, wanted) in [
            ("b", "b", "a *c"),
            ("c", "c", "a *b"),
            ("c", "a", "b *c"),
            ("a", "c", "*a b"),
            ("a", "x", "*a b c"),
        ] {
            let mut desk = desk(&["a", "b", "c"]);
            desk.open(Path::new(front), How::ToStay);
            assert_eq!(desk.close(Path::new(closed)), closed != "x");
            assert_eq!(shown(&desk), wanted, "{closed} was closed");
        }
        let mut last = desk(&["a"]);
        assert!(last.close(Path::new("a")));
        assert_eq!(last.front(), None);
        last.open(Path::new("b"), How::ToStay);
        assert_eq!(shown(&last), "*b");
    }

    #[test]
    fn a_desk_is_the_same_after_a_restart() {
        let mut first = desk(&["a", "b"]);
        first.open(Path::new("c"), How::Preview);
        first.open(Path::new("b"), How::ToStay);
        let (tabs, front) = first.memory();
        let again = Desk::again(tabs.clone(), front);
        assert_eq!(shown(&again), "a *b ~c");
        let twice = [tabs.clone(), tabs].concat();
        assert_eq!(shown(&Desk::again(twice, 4)), "a *b ~c");
        assert_eq!(Desk::again(Vec::new(), 3).front(), None);
    }

    #[test]
    fn steps_go_round() {
        let mut desk = desk(&["a", "b", "c"]);
        for (by, wanted) in [(1, "*a b c"), (-1, "a b *c"), (-2, "*a b c"), (5, "a b *c")] {
            desk.step(by);
            assert_eq!(shown(&desk), wanted, "{by}");
        }
        let mut empty = Desk::default();
        empty.step(1);
        assert_eq!(empty.front(), None);
    }

    #[test]
    fn files_of_one_name_are_told_apart_by_the_nearest_folder() {
        let desk = desk(&[
            "/usta/src/session/mod.rs",
            "/usta/src/panel/mod.rs",
            "/usta/src/lib.rs",
            "/one/web/page.ts",
            "/two/web/page.ts",
            "/main.go",
            "/cmd/main.go",
        ]);
        let folders: Vec<Option<String>> =
            desk.names().into_iter().map(|name| name.folder).collect();
        let wanted = [
            Some("session"),
            Some("panel"),
            None,
            Some("one/web"),
            Some("two/web"),
            None,
            Some("cmd"),
        ];
        assert_eq!(folders, wanted.map(|folder| folder.map(str::to_owned)));
        assert_eq!(desk.names()[0].file, "mod.rs");
    }

    #[test]
    fn the_tab_in_front_is_always_in_view() {
        let widths = [100., 60., 80., 120., 40.];
        for (front, first, room, wanted) in [
            (0, 0, 400., 0..5),
            (0, 0, 250., 0..3),
            (2, 0, 250., 0..3),
            (3, 0, 250., 2..5),
            (4, 0, 250., 2..5),
            (1, 2, 250., 0..3),
            (3, 0, 50., 3..4),
            (9, 9, 50., 4..5),
        ] {
            let found = in_view(&widths, front, first, room);
            assert_eq!(found, wanted, "{front} in {room} from {first}");
        }
        assert_eq!(in_view(&[], 0, 0, 100.), 0..0);
    }
}
