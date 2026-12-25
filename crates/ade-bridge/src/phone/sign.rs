use axum::http::HeaderMap;

use crate::forwarder::PHONE_HEADER;

const LONGEST: usize = 80;
const LINK: &str = "https://claude.ai/code/";

fn is_plain(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-')
}

pub(crate) fn as_a_sign(told: &str) -> Option<&str> {
    let is_sound = (1..=LONGEST).contains(&told.len()) && told.chars().all(is_plain);
    is_sound.then_some(told)
}

pub(crate) fn phone_in(headers: &HeaderMap) -> Option<String> {
    let given = headers.get(PHONE_HEADER)?.to_str().ok()?;
    as_a_sign(given.trim()).map(str::to_owned)
}

pub(crate) fn as_a_link(told: &str) -> Option<&str> {
    let name = told.strip_prefix(LINK)?;
    as_a_sign(name).map(|_| told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_name_is_a_sign_of_the_phone() {
        assert_eq!(as_a_sign("cse_01AbC-9"), Some("cse_01AbC-9"));
        let long = "a".repeat(LONGEST + 1);
        for odd in ["", "a b", "a\"b", "../x", "я", "a\nb", long.as_str()] {
            assert_eq!(as_a_sign(odd), None, "{odd:?}");
        }
    }

    #[test]
    fn only_a_session_of_claude_ai_is_a_link() {
        let link = "https://claude.ai/code/session_01AbC";
        assert_eq!(as_a_link(link), Some(link));
        for odd in [
            "https://evil.example/code/session_1",
            "https://claude.ai.evil.example/code/session_1",
            "http://claude.ai/code/session_1",
            "https://claude.ai/code/",
            "https://claude.ai/code/../settings",
            "https://claude.ai/code/session_1?next=https://evil.example",
        ] {
            assert_eq!(as_a_link(odd), None, "{odd}");
        }
    }
}
