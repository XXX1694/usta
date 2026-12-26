use ade_git::asks_gh_who_you_are;

use crate::support::Repo;

#[test]
fn git_asks_gh_only_when_the_last_word_for_the_server_is_gh() {
    let repo = Repo::new();
    let asks = |domain: &str| asks_gh_who_you_are(&repo.root, domain);
    assert!(!asks("github.com"), "nobody was named");
    repo.git(&["config", "credential.helper", "osxkeychain"]);
    assert!(!asks("github.com"));
    let of_github = "credential.https://github.com.helper";
    repo.git(&["config", "--add", of_github, ""]);
    let gh = "!/opt/homebrew/bin/gh auth git-credential";
    repo.git(&["config", "--add", of_github, gh]);
    assert!(asks("github.com"));
    assert!(!asks("gitlab.com"));
}
