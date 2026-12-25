use std::path::Path;

use ade_words as say;

const GIVEN: &str = "given";
const CHECK: &str = "check-";
const COMMENTS: [&str; 2] = ["comments-", "comment-"];
const ISSUE: &str = "issue-";

fn is_given(path: &Path) -> bool {
    let session = path.parent();
    let folder = session.and_then(Path::parent).and_then(Path::file_name);
    folder.is_some_and(|name| name == GIVEN)
}

pub(crate) fn told_by_its_file(path: &Path) -> Option<String> {
    let name = path.file_stem()?.to_str().filter(|_| is_given(path))?;
    if let Some(check) = name.strip_prefix(CHECK) {
        let check = check.rsplit_once('-').map_or(check, |(check, _)| check);
        return Some(say::pr::log_of(check));
    }
    if COMMENTS.iter().any(|begins| name.starts_with(begins)) {
        return Some(say::pr::review_comments().to_owned());
    }
    let number = name.strip_prefix(ISSUE)?.split('-').next()?;
    number
        .parse()
        .ok()
        .map(|number: u64| say::issue::text_of(number))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_given_is_called_by_its_meaning_and_a_file_by_its_name() {
        let named = |path: &str| told_by_its_file(Path::new(path));
        let log = "/data/given/01a2/check-build-android-1a2b3c4.txt";
        assert_eq!(named(log).as_deref(), Some("Log of build-android"));
        let talk = "/data/given/01a2/comments-42-1a2b3c4.txt";
        assert_eq!(named(talk).as_deref(), Some("Review comments"));
        let issue = "/data/given/01a2/issue-12.txt";
        assert_eq!(named(issue).as_deref(), Some("Text of issue 12"));
        assert_eq!(named("/data/given/01a2/other.txt"), None);
        assert_eq!(named("/work/harbor/check-test-1a2b3c4.txt"), None);
    }
}
