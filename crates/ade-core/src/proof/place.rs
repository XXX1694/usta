use std::path::{Component, Path, PathBuf};

const SOMEWHERE: &str = "?";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Place {
    pub(super) root: PathBuf,
    pub(super) stands: PathBuf,
}

fn tidy(path: &Path) -> PathBuf {
    let mut tidy = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if tidy.file_name().is_some_and(|name| name != "..") => {
                tidy.pop();
            }
            part => tidy.push(part),
        }
    }
    tidy
}

pub(super) fn walked(from: &Path, to: Option<&str>) -> PathBuf {
    let is_plain = |to: &&str| *to != "-" && !to.starts_with('~') && !to.contains(['$', '`']);
    match to.filter(is_plain) {
        Some(to) => tidy(&from.join(to)),
        None => PathBuf::from(SOMEWHERE),
    }
}

impl Place {
    pub(super) fn at(root: PathBuf) -> Self {
        Self {
            stands: root.clone(),
            root,
        }
    }

    pub(super) fn is_all_of_it(&self, at: &Path) -> bool {
        self.root.starts_with(at)
    }

    pub(super) fn goes(&mut self, to: PathBuf) {
        let is_lost = to.starts_with(SOMEWHERE);
        self.stands = match is_lost || to.starts_with(&self.root) {
            true => to,
            false => self.root.clone(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_is_followed_from_folder_to_folder() {
        for (from, to, there) in [
            ("/shop", Some("api"), "/shop/api"),
            ("/shop/api", Some(".."), "/shop"),
            ("/shop", Some("./api/../web/"), "/shop/web"),
            ("/shop/api", Some("/shop"), "/shop"),
            ("/shop", Some("~/work"), SOMEWHERE),
            ("/shop", Some("$ROOT"), SOMEWHERE),
            ("/shop", Some("-"), SOMEWHERE),
            ("/shop", None, SOMEWHERE),
            ("", Some("api"), "api"),
            ("", Some(".."), ".."),
        ] {
            assert_eq!(walked(Path::new(from), to), Path::new(there), "{to:?}");
        }
    }

    #[test]
    fn a_folder_inside_is_only_a_part() {
        let place = Place::at(PathBuf::from("/shop"));
        for (at, is_all) in [
            ("/shop", true),
            ("/", true),
            ("/shop/api", false),
            (SOMEWHERE, false),
        ] {
            assert_eq!(place.is_all_of_it(Path::new(at)), is_all, "{at}");
        }
    }

    #[test]
    fn a_shell_that_left_the_project_comes_back_to_it() {
        let mut place = Place::at(PathBuf::from("/shop"));
        place.goes(PathBuf::from("/shop/api"));
        assert_eq!(place.stands, Path::new("/shop/api"));
        place.goes(PathBuf::from("/tmp"));
        assert_eq!(place.stands, Path::new("/shop"));
        place.goes(PathBuf::from(SOMEWHERE));
        assert!(
            !place.is_all_of_it(&place.stands),
            "nobody knows where it is"
        );
    }
}
