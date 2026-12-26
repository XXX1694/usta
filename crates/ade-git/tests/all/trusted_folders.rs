use ade_git::{forget_trust, keep_trust_in, snapshot, trust, trusted_folders, untrusted_commands};

use crate::own_process::ran_in_its_own_process;
use crate::support::Repo;

fn a_trusted_one() -> Repo {
    let repo = Repo::new();
    repo.runs("filter.x.clean", "cat");
    assert!(snapshot(&repo.root).is_ok());
    repo
}

#[test]
fn a_forgotten_folder_is_asked_about_again() {
    let (one, other) = (a_trusted_one(), a_trusted_one());
    let known = trusted_folders();
    assert!(known.contains(&one.root) && known.contains(&other.root));

    forget_trust(&one.root).unwrap();

    let known = trusted_folders();
    assert!(!known.contains(&one.root) && known.contains(&other.root));
    assert_eq!(untrusted_commands(&one.root).len(), 1);
    assert!(untrusted_commands(&other.root).is_empty());
}

#[test]
fn what_was_forgotten_is_gone_from_the_disk_too() {
    if ran_in_its_own_process() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    keep_trust_in(home.path());
    assert!(trusted_folders().is_empty());
    let (one, other) = (a_trusted_one(), a_trusted_one());
    let kept = || std::fs::read_to_string(home.path().join("trusted-folders.json")).unwrap();
    let name = |repo: &Repo| repo.root.to_str().unwrap().to_owned();
    assert!(kept().contains(&name(&one)));

    forget_trust(&one.root).unwrap();

    assert_eq!(trusted_folders(), std::slice::from_ref(&other.root));
    assert!(!kept().contains(&name(&one)) && kept().contains(&name(&other)));
    trust(&one.root, &untrusted_commands(&one.root)).unwrap();
    assert_eq!(trusted_folders().len(), 2, "a new yes counts again");
}
