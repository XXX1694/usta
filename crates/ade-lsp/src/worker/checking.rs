use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use super::Worker;
use crate::pool::Key;

const SETTLES_FOR: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct Hands {
    at_work: BTreeSet<PathBuf>,
    settling: Vec<(PathBuf, Duration)>,
}

fn touch(folder: &Path, root: &Path) -> bool {
    folder.starts_with(root) || root.starts_with(folder)
}

impl Hands {
    fn are_in(&mut self, folders: BTreeSet<PathBuf>, now: Duration) {
        self.settling.retain(|(_, until)| *until > now);
        let left = self.at_work.difference(&folders).cloned();
        let left = left.map(|folder| (folder, now + SETTLES_FOR));
        self.settling.extend(left);
        self.at_work = folders;
    }

    pub(super) fn are_off(&self, root: &Path) -> Option<Duration> {
        if self.at_work.iter().any(|folder| touch(folder, root)) {
            return None;
        }
        let settling = self.settling.iter();
        let settling = settling.filter(|(folder, _)| touch(folder, root));
        let until = settling.map(|(_, until)| *until).max();
        Some(until.unwrap_or_default())
    }
}

impl Worker {
    pub(super) fn agents_work_in(&mut self, folders: BTreeSet<PathBuf>) {
        let now = self.now();
        self.hands.are_in(folders, now);
    }

    pub(super) fn is_in_hands(&self, root: &Path) -> bool {
        let off = self.hands.are_off(root);
        off.is_none_or(|at| at > self.now())
    }

    pub(super) fn owes_a_check(&mut self, key: &Key) {
        if let Some(server) = self.servers.get_mut(key) {
            server.owes_a_check |= key.tongue.check().is_some();
        }
    }

    pub(super) fn checks_what_it_owes(&mut self, key: &Key) {
        if self.is_in_hands(&key.root) {
            return;
        }
        let server = self.servers.get_mut(key);
        let server = server.filter(|server| server.owes_a_check && server.client().is_some());
        if let (Some(server), Some(check)) = (server, key.tongue.check()) {
            server.owes_a_check = false;
            server.tell(check, Some(&json!({ "textDocument": Value::Null })));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_free_when_the_agent_has_left_it_for_a_while() {
        let at = |seconds: u64| Duration::from_secs(seconds);
        let folders = |names: &[&str]| names.iter().map(PathBuf::from).collect();
        let mut hands = Hands::default();
        let free = |hands: &Hands, root: &str| hands.are_off(Path::new(root));
        assert_eq!(free(&hands, "/shop"), Some(at(0)));
        hands.are_in(folders(&["/shop"]), at(10));
        assert_eq!(free(&hands, "/shop"), None);
        assert_eq!(free(&hands, "/shop/cart"), None);
        assert_eq!(free(&hands, "/"), None);
        assert_eq!(free(&hands, "/shopping"), Some(at(0)));
        hands.are_in(folders(&["/trip"]), at(20));
        assert_eq!(free(&hands, "/shop"), Some(at(20) + SETTLES_FOR));
        hands.are_in(folders(&["/shop"]), at(21));
        assert_eq!(free(&hands, "/shop"), None, "it came back");
        hands.are_in(folders(&[]), at(60));
        assert_eq!(free(&hands, "/shop"), Some(at(60) + SETTLES_FOR));
    }
}
