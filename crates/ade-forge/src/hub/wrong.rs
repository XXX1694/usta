use ade_core::lack::{Lack, in_short};
use ade_core::program::Answer;

const GH: &str = "gh";
const HINT: &str = "hint:";
const LIMITED: [&str; 2] = ["rate limit", "HTTP 429"];
const NOT_SEEN: [&str; 3] = [
    "Could not resolve to a Repository",
    "Could not resolve to a PullRequest",
    "HTTP 404",
];
const TOO_OLD: [&str; 3] = ["Unknown JSON field", "unknown flag", "unknown command"];
const MOVED: [&str; 2] = ["Head branch was modified", "HTTP 409"];
const NOT_ALLOWED: [&str; 4] = [
    "is not mergeable",
    "correct permissions",
    "HTTP 403",
    "HTTP 405",
];

fn without_hints(said: &str) -> String {
    let mut in_a_hint = false;
    let kept = said.lines().filter(|line| {
        let is_deeper = line.starts_with(char::is_whitespace);
        in_a_hint = line.starts_with(HINT) || (in_a_hint && is_deeper);
        !in_a_hint
    });
    kept.collect::<Vec<_>>().join("\n")
}

pub(super) fn lack_of(answer: &Answer, account: Option<&str>) -> Lack {
    let said = without_hints(&String::from_utf8_lossy(&answer.complained));
    let has = |any: &[&str]| any.iter().any(|words| said.contains(words));
    if has(&LIMITED) {
        Lack::Limited { until: None }
    } else if has(&NOT_SEEN) {
        let account = account.map(str::to_owned);
        Lack::NotSeen { account }
    } else if has(&TOO_OLD) {
        Lack::TooOld(in_short(said.lines().next().unwrap_or_default()))
    } else if has(&MOVED) {
        Lack::Moved
    } else if has(&NOT_ALLOWED) {
        Lack::NotAllowed(in_short(said.lines().next().unwrap_or_default()))
    } else {
        let without_advice = Answer {
            complained: said.clone().into_bytes(),
            printed: Vec::new(),
            ..answer.clone()
        };
        Lack::heard(GH, &without_advice).unwrap_or_else(|| Lack::Said(in_short(&said)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(code: i32, said: &str) -> Lack {
        let answer = Answer {
            code: Some(code),
            printed: Vec::new(),
            complained: said.as_bytes().to_vec(),
            is_cut: false,
        };
        lack_of(&answer, Some("anya"))
    }

    #[test]
    fn what_gh_says_becomes_what_a_person_can_do() {
        let not_seen = || Lack::NotSeen {
            account: Some("anya".to_owned()),
        };
        let old = "Unknown JSON field: \"closingIssuesReferences\"";
        let with_fields = format!("{old}\nAvailable fields:\n  title");
        let policy = "X Pull request harbor/app#42 is not mergeable: the base branch policy";
        let refused = format!("{policy}\nTo use administrator privileges, add the flag");
        for (code, said, lack) in [
            (
                4,
                "To get started, please run:  gh auth login",
                Lack::NoSignIn,
            ),
            (1, "gh: Bad credentials (HTTP 401)", Lack::SignInExpired),
            (1, "error connecting to api.github.com", Lack::Offline),
            (
                1,
                "Get \"https://api.github.com/\": dial tcp 127.0.0.1:9: connect",
                Lack::Offline,
            ),
            (
                1,
                "GraphQL: Could not resolve to a Repository with the name 'harbor/app'.",
                not_seen(),
            ),
            (1, "gh: Not Found (HTTP 404)", not_seen()),
            (
                1,
                "GraphQL: API rate limit already exceeded for user ID 1.",
                Lack::Limited { until: None },
            ),
            (1, refused.as_str(), Lack::NotAllowed(policy.to_owned())),
            (1, with_fields.as_str(), Lack::TooOld(old.to_owned())),
            (
                1,
                "GraphQL: Head branch was modified. Review and try the merge again.",
                Lack::Moved,
            ),
        ] {
            assert_eq!(heard(code, said), lack, "{said}");
        }
    }

    #[test]
    fn advice_gh_adds_is_not_taken_for_the_answer() {
        let said = "hint: instead of polling use this:\n    gh event listen --event x\n  - It misses HTTP 404\nGraphQL: something broke\n";
        let lack = Lack::Said("GraphQL: something broke".to_owned());
        assert_eq!(heard(1, said), lack);
    }

    #[test]
    fn a_key_in_the_answer_goes_no_further() {
        let key = format!("ghp_{}", "a1B2".repeat(9));
        let Lack::Said(told) = heard(1, &format!("odd {key} \u{1b}[31m")) else {
            panic!("not said");
        };
        assert!(!told.contains(&key) && !told.contains('\u{1b}'), "{told}");
    }

    #[test]
    fn what_a_real_server_refused_is_understood() {
        let nowhere = "GraphQL: Could not resolve to a Repository with the name 'harbor/nowhere'. (repository)";
        let clash = "X Pull request harbor/app#3 is not mergeable: the merge commit cannot be cleanly created.";
        let signs_in = "To get started with GitHub CLI, please run:  gh auth login\nAlternatively, populate the GH_TOKEN environment variable with a GitHub API authentication token.";
        let no_network = "Post \"https://api.github.com/graphql\": proxyconnect tcp: dial tcp 127.0.0.1:9: connect: connection refused";
        let again = "job 160101294105 cannot be rerun";
        let limited = "HTTP 403: API rate limit exceeded for user ID 1. If you reach out to GitHub Support for help, please include the request ID 73D3:E4895 and timestamp 2026-12-25 21:22:28 UTC. (https://api.github.com/repos/harbor/app/pulls/42)";
        let not_seen = || Lack::NotSeen {
            account: Some("anya".to_owned()),
        };
        for (code, said, lack) in [
            (1, limited, Lack::Limited { until: None }),
            (4, signs_in, Lack::NoSignIn),
            (1, no_network, Lack::Offline),
            (1, nowhere, not_seen()),
            (
                1,
                "GraphQL: Could not resolve to a PullRequest with the number of 999. (repository.pullRequest)",
                not_seen(),
            ),
            (1, clash, Lack::NotAllowed(clash.to_owned())),
            (
                1,
                "GraphQL: Head branch was modified. Review and try the merge again. (mergePullRequest)",
                Lack::Moved,
            ),
            (1, again, Lack::Said(again.to_owned())),
        ] {
            assert_eq!(heard(code, said), lack, "{said}");
        }
    }
}
