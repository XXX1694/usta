use ade_core::forge::{Kind, Repo};
use ade_words as say;

const LONGEST_ON_A_BUTTON: usize = 28;
const CUT: &str = "…";

pub(crate) fn server_name(repo: &Repo) -> String {
    match repo.is_on_a_server_of_its_own() {
        true => repo.domain.clone(),
        false => repo.kind.name().to_owned(),
    }
}

fn its_end(domain: &str) -> String {
    let over = domain.chars().count().saturating_sub(LONGEST_ON_A_BUTTON);
    match over {
        0 => domain.to_owned(),
        over => {
            let end = domain.chars().skip(over + 1);
            CUT.chars().chain(end).collect()
        }
    }
}

pub(crate) fn sign_in_whole(repo: &Repo) -> String {
    match (repo.is_on_a_server_of_its_own(), repo.kind) {
        (true, _) => say::pr::sign_in_to(&repo.domain),
        (false, Kind::GitHub) => say::pr::sign_in_to_github().to_owned(),
        (false, Kind::GitLab) => say::pr::sign_in_to_gitlab().to_owned(),
    }
}

pub(crate) fn sign_in_on_a_button(repo: &Repo) -> String {
    match repo.is_on_a_server_of_its_own() {
        true => say::pr::sign_in_to(its_end(&repo.domain)),
        false => sign_in_whole(repo),
    }
}

pub(crate) fn sign_in_beside_its_name(repo: &Repo, usual: &'static str) -> String {
    match repo.is_on_a_server_of_its_own() {
        true => sign_in_on_a_button(repo),
        false => usual.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    #[test]
    fn a_server_that_is_not_the_usual_one_is_named_by_its_domain() {
        let said = |address: &str| {
            let repo = Repo::at(address).unwrap();
            said_in(Tongue::Russian, || {
                (sign_in_on_a_button(&repo), sign_in_whole(&repo))
            })
        };
        let both = |words: &str| (words.to_owned(), words.to_owned());
        assert_eq!(
            said("git@github.com:harbor/app.git"),
            both("Войти в GitHub")
        );
        assert_eq!(
            said("git@gitlab.com:harbor/app.git"),
            both("Войти в GitLab")
        );
        assert_eq!(
            said("git@gitlab.example.com:harbor/app.git"),
            both("Войти в gitlab.example.com")
        );
        let (button, title) = said("https://gitlab.com.harbor.login.example.org/a/b.git");
        assert_eq!(title, "Войти в gitlab.com.harbor.login.example.org");
        assert!(button.ends_with("login.example.org"), "{button}");
        assert!(!button.contains("gitlab.com"), "{button}");
    }
}
