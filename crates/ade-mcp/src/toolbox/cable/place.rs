const NOT_INSIDE: &str = "Give a path inside the folder of the app, without .. and without / at the \
                          start.";
const NO_LINK: &str = "Give a whole link with its scheme, for example shop://cart/7.";
const NO_PERMISSION: &str = "Give permission for allow and forbid, for example CAMERA.";
const OF_ANDROID: &str = "android.permission.";
const LEAD_ELSEWHERE: [&str; 5] = ["content", "file", "intent", "javascript", "tel"];

pub(super) fn inside(path: &str) -> Result<String, String> {
    let is_whole = path.split('/').all(|part| !matches!(part, "" | "." | ".."));
    let is_plain = !path.starts_with('-') && !path.chars().any(char::is_control);
    match is_whole && is_plain {
        true => Ok(path.to_owned()),
        false => Err(NOT_INSIDE.to_owned()),
    }
}

pub(super) fn link(link: &str) -> Result<String, String> {
    let is_of_a_scheme = |letter: char| letter.is_ascii_alphanumeric() || "+.-".contains(letter);
    let (scheme, rest) = link.split_once(':').ok_or(NO_LINK)?;
    let is_a_scheme = scheme.starts_with(|first: char| first.is_ascii_alphabetic())
        && scheme.chars().all(is_of_a_scheme)
        && !LEAD_ELSEWHERE.contains(&scheme.to_lowercase().as_str());
    let is_one_word = !link.chars().any(|it| it.is_whitespace() || it.is_control());
    match is_a_scheme && is_one_word && !rest.is_empty() {
        true => Ok(link.to_owned()),
        false => Err(NO_LINK.to_owned()),
    }
}

pub(super) fn permission(name: Option<&str>) -> Result<String, String> {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_');
    let name = name.filter(|name| name.chars().all(plain));
    let name = name.ok_or(NO_PERMISSION)?;
    Ok(match name.contains('.') {
        true => name.to_owned(),
        false => format!("{OF_ANDROID}{}", name.to_uppercase()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_path_inside_the_app_is_taken() {
        for path in ["files/cart.db", "Documents/a b.json", "cart.db"] {
            assert_eq!(inside(path).as_deref(), Ok(path));
        }
        for path in ["/sdcard/DCIM", "../com.whatsapp/files", "", "-r", "a//b"] {
            assert!(inside(path).is_err(), "{path}");
        }
    }

    #[test]
    fn a_link_has_a_scheme_and_leads_to_no_file() {
        for whole in [
            "shop://cart/7",
            "https://a.example/a?b=c&d=e",
            "com.shop:/x",
        ] {
            assert_eq!(link(whole).as_deref(), Ok(whole));
        }
        for other in [
            "cart",
            "file:///sdcard/a",
            "INTENT:#Intent;end",
            "a://a b",
            "a:",
        ] {
            assert!(link(other).is_err(), "{other}");
        }
    }

    #[test]
    fn a_permission_is_named_short_or_whole() {
        let whole = "android.permission.CAMERA";
        assert_eq!(permission(Some("camera")).as_deref(), Ok(whole));
        assert_eq!(permission(Some(whole)).as_deref(), Ok(whole));
        assert!(permission(Some("CAMERA; reboot")).is_err());
        assert!(permission(None).is_err());
    }
}
