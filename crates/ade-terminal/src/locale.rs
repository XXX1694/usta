const CHOSEN_BY_THE_USER: [&str; 3] = ["LC_ALL", "LC_CTYPE", "LANG"];

#[cfg(target_os = "macos")]
const UTF8: &str = "UTF-8";
#[cfg(not(target_os = "macos"))]
const UTF8: &str = "C.UTF-8";

pub(crate) fn fallback(is_set: impl Fn(&str) -> bool) -> Option<(&'static str, &'static str)> {
    if CHOSEN_BY_THE_USER.iter().any(|name| is_set(name)) {
        None
    } else {
        Some(("LC_CTYPE", UTF8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_started_without_a_locale_gets_utf8_text() {
        assert_eq!(fallback(|_| false), Some(("LC_CTYPE", UTF8)));
    }

    #[test]
    fn a_locale_the_user_chose_is_left_alone() {
        for chosen in CHOSEN_BY_THE_USER {
            assert_eq!(fallback(|name| name == chosen), None);
        }
    }
}
