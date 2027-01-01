#![cfg(unix)]

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ade_core::Moment;
use ade_git::{Checkpoints, GitError, forgets_earlier_states, keeps_no_points_where};

use crate::support::Repo;

const SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

#[derive(Clone, Default)]
struct Left(Arc<Mutex<HashSet<PathBuf>>>);

impl Left {
    fn known_to_the_store() -> (tempfile::TempDir, Self) {
        let notes = tempfile::tempdir().unwrap();
        let left = Self::default();
        let asked = left.clone();
        keeps_no_points_where(notes.path(), move |folder| {
            asked.0.lock().unwrap().contains(folder)
        });
        (notes, left)
    }

    fn leaves(&self, folder: &Path) {
        let folder = folder.canonicalize().unwrap();
        self.0.lock().unwrap().insert(folder);
    }

    fn comes_back_to(&self, folder: &Path) {
        let folder = folder.canonicalize().unwrap();
        self.0.lock().unwrap().remove(&folder);
    }
}

fn a_shop() -> Repo {
    let repo = Repo::new();
    repo.write("src/cart.rs", "one\n");
    repo.write("docs/notes.md", "note\n");
    repo.commit_all("shop");
    repo
}

fn is_refused(tried: Result<(), GitError>) {
    assert!(matches!(tried, Err(GitError::TakenOut(_))), "{tried:?}");
}

#[test]
fn where_usta_was_taken_out_no_point_is_kept_and_no_look_brings_the_folder_back() {
    let repo = a_shop();
    let (_notes, left) = Left::known_to_the_store();
    let kept = Checkpoints::of(&repo.root, SESSION).unwrap();
    let point = kept.take("before the leave").unwrap();
    let own = repo.path(".git/usta");
    assert!(own.join("checkpoints/objects").is_dir());

    left.leaves(&repo.root);

    assert_eq!(kept.list().unwrap(), [], "what still lies there is closed");
    forgets_earlier_states(&repo.path(".git")).unwrap();
    assert!(!own.exists());
    is_refused(kept.take("a message").map(drop));
    is_refused(kept.warm_up());
    is_refused(kept.mark(Moment::After).map(drop));
    is_refused(kept.mark(Moment::Again).map(drop));
    is_refused(kept.foresee(&point.id).map(drop));
    is_refused(kept.edits_between_points(&point.id, &point.id).map(drop));
    is_refused(kept.changes_since(&point.id).map(drop));
    is_refused(kept.go_back(&point.id).map(drop));
    is_refused(kept.print().map(drop));
    assert_eq!(kept.list().unwrap(), []);
    assert_eq!(kept.stands().unwrap(), []);
    kept.forget().unwrap();
    Checkpoints::sweep_the_old(&repo.root).unwrap();
    Checkpoints::are_saved_by_hand(&repo.root, &[repo.path("src/cart.rs")]).unwrap();
    assert!(!own.exists(), "nothing came back by itself");

    left.comes_back_to(&repo.root);

    kept.take("after the hooks were installed again").unwrap();
    assert_eq!(kept.list().unwrap().len(), 1);
}

#[test]
fn a_session_deeper_in_a_project_that_was_left_keeps_no_point_either() {
    let repo = a_shop();
    let (_notes, left) = Left::known_to_the_store();
    left.leaves(&repo.root);

    let deeper = Checkpoints::of(&repo.path("src"), SESSION).unwrap();

    is_refused(deeper.take("a message").map(drop));
    assert!(!repo.path(".git/usta").exists());
}

#[test]
fn a_project_that_is_a_folder_of_a_repository_is_left_alone_and_its_neighbour_is_not() {
    let repo = a_shop();
    let (_notes, left) = Left::known_to_the_store();
    left.leaves(&repo.path("src"));

    let there = Checkpoints::of(&repo.path("src"), SESSION).unwrap();
    is_refused(there.take("a message").map(drop));
    assert!(!repo.path(".git/usta").exists());

    let beside = Checkpoints::of(&repo.path("docs"), SESSION).unwrap();
    beside.take("a message").unwrap();
    assert_eq!(beside.list().unwrap().len(), 1);
    assert_eq!(
        there.list().unwrap(),
        [],
        "and the one that was left sees none"
    );
}

#[test]
fn a_leave_between_the_question_and_the_lock_leaves_no_folder_behind() {
    let repo = a_shop();
    let kept = Checkpoints::of(&repo.root, SESSION).unwrap();
    kept.take("before the leave").unwrap();
    let (root, own) = (repo.root.canonicalize().unwrap(), repo.path(".git/usta"));
    let notes = tempfile::tempdir().unwrap();
    let (is_out, git_dir) = (AtomicBool::new(false), repo.path(".git"));
    keeps_no_points_where(notes.path(), move |folder| {
        if folder != root {
            return false;
        }
        let was_out = is_out.swap(true, Ordering::SeqCst);
        if !was_out {
            forgets_earlier_states(&git_dir).unwrap();
        }
        was_out
    });

    is_refused(kept.take("a message that raced the leave").map(drop));

    assert!(!own.exists(), "the lock it made to ask is gone with it");
    is_refused(kept.warm_up());
    assert!(!own.exists());
    assert!(fs::read_dir(repo.path(".git")).unwrap().count() > 3);
}
