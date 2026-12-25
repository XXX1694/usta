use ade_core::lack::{Lack, in_short};
use ade_core::program::Answer;

const GLAB: &str = "glab";
const LIMITED: [&str; 2] = ["HTTP 429", "Too Many Requests"];
const NO_SIGN_IN: [&str; 3] = [
    "glab auth login",
    "has not been authenticated",
    "No token found",
];
const EXPIRED: [&str; 2] = ["HTTP 401", "401 Unauthorized"];
const NOT_SEEN: [&str; 2] = ["HTTP 404", "404 Not Found"];
const MOVED: [&str; 2] = ["HTTP 409", "SHA does not match HEAD"];
const NOT_ALLOWED: [&str; 4] = ["HTTP 403", "HTTP 405", "HTTP 422", "Method Not Allowed"];

pub(super) fn lack_of(answer: &Answer) -> Lack {
    let said = String::from_utf8_lossy(&answer.complained);
    let body = String::from_utf8_lossy(&answer.printed);
    let has = |any: &[&str]| {
        any.iter()
            .any(|words| said.contains(words) || body.contains(words))
    };
    let first = || in_short(said.lines().next().unwrap_or_default());
    if has(&LIMITED) {
        Lack::Limited { until: None }
    } else if has(&NO_SIGN_IN) {
        Lack::NoSignIn
    } else if has(&EXPIRED) {
        Lack::SignInExpired
    } else if has(&NOT_SEEN) {
        Lack::NotSeen { account: None }
    } else if has(&MOVED) {
        Lack::Moved
    } else if has(&NOT_ALLOWED) {
        Lack::NotAllowed(first())
    } else {
        Lack::heard(GLAB, answer).unwrap_or_else(|| Lack::Said(first()))
    }
}
