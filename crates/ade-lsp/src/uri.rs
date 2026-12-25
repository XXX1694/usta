use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const FILE: &str = "file://";

fn is_plain(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte)
}

pub fn of(path: &Path) -> String {
    let mut uri = FILE.to_owned();
    for byte in path.as_os_str().as_encoded_bytes() {
        if is_plain(*byte) {
            uri.push(char::from(*byte));
        } else {
            write!(uri, "%{byte:02X}").ok();
        }
    }
    uri
}

pub fn path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix(FILE)?;
    let rest = &rest[rest.find('/')?..];
    let rest = rest.split(['?', '#']).next()?;
    let mut bytes = Vec::with_capacity(rest.len());
    let mut left = rest.as_bytes();
    while let Some((first, after)) = left.split_first() {
        let coded = (*first == b'%')
            .then(|| after.get(..2))
            .flatten()
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        bytes.push(coded.unwrap_or(*first));
        left = if coded.is_some() { &after[2..] } else { after };
    }
    String::from_utf8(bytes).ok().map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_with_spaces_and_other_letters_goes_there_and_back() {
        for (given, wanted) in [
            ("/work/a.rs", "file:///work/a.rs"),
            ("/my work/a+b.rs", "file:///my%20work/a%2Bb.rs"),
            (
                "/\u{446}\u{435}\u{43d}\u{430}/#1.rs",
                "file:///%D1%86%D0%B5%D0%BD%D0%B0/%231.rs",
            ),
        ] {
            assert_eq!(of(Path::new(given)), wanted);
            assert_eq!(path(wanted).as_deref(), Some(Path::new(given)));
        }
        assert_eq!(path("file://localhost/a%20b"), Some("/a b".into()));
        assert_eq!(path("file:///100%"), Some("/100%".into()));
        assert_eq!(path("untitled:one"), None);
    }
}
