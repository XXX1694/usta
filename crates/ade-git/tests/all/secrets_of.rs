use ade_git::secrets_of;

use crate::support::Repo;

fn hides(folder: &std::path::Path, secret: &str) -> bool {
    secrets_of(folder)
        .veiled(&format!("it says {secret}"))
        .is_some()
}

#[test]
fn a_private_file_in_a_folder_git_ignores_whole_is_learned() {
    let repo = Repo::empty();
    repo.write(".gitignore", "secrets/\nnode_modules/\n");
    repo.write("secrets/prod.env", "PASS=correct-horse\n");
    repo.write("secrets/mail/web.env", "PASS=battery-staple\n");
    repo.write("node_modules/pkg/.env", "PASS=of-a-stranger\n");
    repo.commit_all("begin");
    assert!(hides(&repo.root, "correct-horse"));
    assert!(hides(&repo.root, "battery-staple"));
    assert!(!hides(&repo.root, "of-a-stranger"));
}

#[test]
fn a_worktree_knows_the_secrets_of_its_project() {
    let repo = Repo::empty();
    repo.write(".gitignore", ".env\n");
    repo.commit_all("begin");
    repo.write(".env", "PASS=correct-horse\n");
    let beside = repo.base.join("beside");
    repo.git(&["worktree", "add", "--quiet", beside.to_str().unwrap()]);
    assert!(!beside.join(".env").exists());
    assert!(hides(&beside, "correct-horse"));
}
