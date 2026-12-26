use ade_git::commits_sent_nowhere;

use crate::support::Repo;

fn shop_with_a_server() -> Repo {
    let repo = Repo::new();
    repo.write("menu.js", "latte 1300\n");
    repo.commit_all("menu");
    repo.git(&["update-ref", "refs/remotes/origin/main", "main"]);
    repo
}

fn count(repo: &Repo) -> usize {
    commits_sent_nowhere(&repo.root, "main").unwrap()
}

#[test]
fn my_commits_in_main_are_counted_until_some_branch_of_the_server_has_them() {
    let repo = shop_with_a_server();
    assert_eq!(count(&repo), 0);
    repo.write("raf.js", "raf 1400\n");
    repo.commit_all("raf");
    repo.git(&["update-ref", "refs/remotes/origin/task/matcha", "main"]);
    assert_eq!(count(&repo), 0, "the PR has it");
    repo.write("tea.js", "tea 750\n");
    repo.commit_all("tea");
    assert_eq!(count(&repo), 1, "nobody else has this one");
}

#[test]
fn what_came_there_as_one_commit_is_there() {
    let repo = shop_with_a_server();
    repo.write("raf.js", "raf 1400\n");
    repo.commit_all("raf");
    repo.git(&["switch", "--quiet", "-c", "there", "origin/main"]);
    repo.write("raf.js", "raf 1400\n");
    repo.write("matcha.js", "matcha 1600\n");
    repo.commit_all("raf and matcha, squashed");
    repo.git(&["update-ref", "refs/remotes/origin/main", "there"]);
    repo.git(&["switch", "--quiet", "main"]);
    assert_eq!(count(&repo), 0);
    repo.write("tea.js", "tea 750\n");
    repo.commit_all("tea");
    assert!(count(&repo) > 0);
}

#[test]
fn without_a_server_nothing_is_claimed() {
    let repo = Repo::new();
    repo.write("menu.js", "latte 1300\n");
    repo.commit_all("menu");
    assert_eq!(count(&repo), 0);
}
