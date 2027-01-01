use ade_core::forge::{Pr, PrState};
use ade_words as say;

use super::line::name_of;

const MOST_COMMITS: usize = 20;

fn checks_told(pr: &Pr) -> String {
    let tally = pr.tally();
    let counted = tally.all();
    if counted == 0 {
        return say::issue::checks_none().to_owned();
    }
    if tally.going > 0 {
        return say::issue::checks_going(tally.done(), counted);
    }
    if tally.passed == counted {
        return say::issue::checks_passed().to_owned();
    }
    let failed: Vec<&str> = pr.failed().map(|check| check.name.as_str()).collect();
    let failed = (!failed.is_empty()).then(|| say::issue::checks_failed(failed.join(", ")));
    let partly = say::issue::checks_partly(tally.passed, counted);
    [Some(partly), failed]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn comment_about(pr: &Pr) -> String {
    let name = name_of(&pr.id);
    let first = match pr.state {
        PrState::Merged => say::issue::merged_in(name, &pr.title),
        _ => say::issue::work_is_in(name, &pr.title),
    };
    let commits = pr.commits.iter().take(MOST_COMMITS);
    let commits = commits.map(|commit| format!("- {}", commit.title));
    let commits = match pr.commits.len() {
        0 | 1 => String::new(),
        _ => commits.collect::<Vec<_>>().join("\n"),
    };
    let first = format!("{first}\n{}", pr.id.page());
    let parts = [first, commits, checks_told(pr)];
    let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join("\n\n")
}

#[cfg(test)]
mod tests {
    use ade_core::forge::{Outcome, Repo};
    use serde_json::json;

    use super::*;

    fn pr(state: &str, commits: &[&str], checks: &[(&str, Outcome)]) -> Pr {
        let id = Repo::at("git@github.com:harbor/app.git").unwrap().pr(42);
        let commits = commits
            .iter()
            .map(|title| json!({ "sha": "1a2b3c4", "title": title, "author": "anya" }));
        let checks = checks
            .iter()
            .map(|(name, outcome)| json!({ "name": name, "outcome": outcome, "group": "ci" }));
        serde_json::from_value(json!({
            "url": id.page(), "id": id, "title": "Uneven splits", "state": state,
            "is_draft": false, "head": "1a2b3c4d5e6f", "branch": "feature/splits",
            "base": "main", "from_a_fork": false, "joins": "yes", "gate": "open",
            "review": "not_needed", "checks": checks.collect::<Vec<_>>(),
            "commits": commits.collect::<Vec<_>>(), "changed_at": "2026-12-24T17:39:09Z",
        }))
        .unwrap()
    }

    #[test]
    fn a_comment_tells_what_was_done_where_it_is_and_how_the_checks_went() {
        let checks = [("test", Outcome::Passed), ("docs", Outcome::Skipped)];
        let commits = ["Split by percent", "Round the last"];
        assert_eq!(
            comment_about(&pr("merged", &commits, &checks)),
            "Done and merged in PR 42: Uneven splits\n\
             https://github.com/harbor/app/pull/42\n\n\
             - Split by percent\n- Round the last\n\n\
             All checks passed."
        );
    }

    #[test]
    fn a_comment_never_calls_a_check_passed_that_did_not_pass() {
        let last = |checks: &[(&str, Outcome)]| {
            let told = comment_about(&pr("open", &["Only one"], checks));
            assert!(told.starts_with("The work is in PR 42: Uneven splits\n"));
            assert!(!told.contains("Only one"), "the title says it");
            told.lines().last().unwrap().to_owned()
        };
        assert_eq!(last(&[]), "The server ran no checks.");
        let (test, lint) = ("test", "lint");
        assert_eq!(
            last(&[(test, Outcome::Failed), (lint, Outcome::Passed)]),
            "Checks passed: 1 of 2. Failed: test."
        );
        assert_eq!(
            last(&[(test, Outcome::Cancelled), (lint, Outcome::Passed)]),
            "Checks passed: 1 of 2."
        );
        assert_eq!(
            last(&[(test, Outcome::Runs), (lint, Outcome::Passed)]),
            "Checks are still going: 1 of 2."
        );
    }
}
