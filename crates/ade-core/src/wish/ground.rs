use std::path::{Component, Path, PathBuf};

const FOR_A_WHILE: [&str; 2] = ["/tmp/", "/private/tmp/"];
const NOWHERE: [&str; 3] = ["/dev/null", "/dev/stdout", "/dev/stderr"];
const HOME: [&str; 3] = ["~", "$HOME", "${HOME}"];
const ALIAS: &str = "/private";
const MOST_BRACES: usize = 64;

#[derive(Clone, Copy, Debug, Default)]
pub struct Place<'a> {
    pub folder: Option<&'a Path>,
    pub at: Option<&'a Path>,
    pub own_branch: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Ground {
    folder: Option<PathBuf>,
    at: Option<PathBuf>,
    is_left: bool,
}

fn plain(path: &Path) -> Option<PathBuf> {
    let path = path
        .strip_prefix(ALIAS)
        .map_or_else(|_| path.to_owned(), |rest| Path::new("/").join(rest));
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                plain.file_name()?;
                plain.pop();
            }
            Component::CurDir => {}
            part => plain.push(part),
        }
    }
    Some(plain)
}

fn alternatives(word: &str) -> Vec<String> {
    let mut open = vec![word.to_owned()];
    let mut done = Vec::new();
    while let Some(word) = open.pop() {
        let inside = word.split_once('{').and_then(|(before, rest)| {
            let (inside, after) = rest.split_once('}')?;
            (inside.contains(',') && !inside.contains('{')).then_some((before, inside, after))
        });
        match inside {
            Some((before, inside, after)) if open.len() + done.len() < MOST_BRACES => {
                let each = inside.split(',');
                open.extend(each.map(|part| format!("{before}{part}{after}")));
            }
            _ => done.push(word),
        }
    }
    done
}

impl Ground {
    pub(super) fn of(place: Place<'_>) -> Self {
        let absolute = |path: &Path| path.is_absolute().then(|| plain(path)).flatten();
        let folder = place.folder.filter(|folder| folder.parent().is_some());
        let folder = folder.and_then(absolute);
        let at = place.at.and_then(absolute).or_else(|| folder.clone());
        let is_left = match (&folder, &at) {
            (Some(folder), Some(at)) => !at.starts_with(folder),
            _ => false,
        };
        Self {
            folder,
            at,
            is_left,
        }
    }

    pub(super) fn is_left(&self) -> bool {
        self.is_left
    }

    fn holds(&self, path: &Path) -> bool {
        let folder = self.folder.as_ref();
        plain(path).is_some_and(|path| folder.is_some_and(|folder| path.starts_with(folder)))
    }

    pub(super) fn holds_word(&self, word: &str) -> bool {
        match word.starts_with('/') {
            true => self.holds(Path::new(word)),
            false => !self.is_outside(word),
        }
    }

    pub(super) fn is_outside(&self, word: &str) -> bool {
        match word.contains('{') {
            true => alternatives(word).iter().any(|path| self.leads_out(path)),
            false => self.leads_out(word),
        }
    }

    fn leads_out(&self, path: &str) -> bool {
        let climbs = path.split('/').any(|part| part == "..");
        if NOWHERE.contains(&path) || !climbs && FOR_A_WHILE.iter().any(|it| path.starts_with(it)) {
            return false;
        }
        if path.starts_with('/') {
            return !self.holds(Path::new(path));
        }
        if HOME.iter().any(|home| path.starts_with(home)) {
            return true;
        }
        match (&self.at, &self.folder) {
            (Some(at), Some(_)) if climbs || self.is_left => !self.holds(&at.join(path)),
            _ => self.is_left || climbs,
        }
    }

    pub(super) fn goes_to(&mut self, to: Option<&str>) {
        let to = to.filter(|to| !to.starts_with(['~', '$', '-']));
        let next = to.and_then(|to| match to.starts_with('/') {
            true => plain(Path::new(to)),
            false => plain(&self.at.as_ref()?.join(to)),
        });
        self.is_left = match (&next, &self.folder, to) {
            (Some(next), Some(folder), _) => !next.starts_with(folder),
            (_, None, Some(to)) => {
                let climbs = to.split('/').any(|part| part == "..");
                self.is_left || climbs || to.starts_with('/')
            }
            _ => true,
        };
        self.at = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(at: Option<&str>) -> Ground {
        Ground::of(Place {
            folder: Some(Path::new("/work/atlas")),
            at: at.map(Path::new),
            own_branch: None,
        })
    }

    #[test]
    fn the_project_is_not_outside_of_itself() {
        let ground = ground(None);
        for path in [
            "build",
            "/work/atlas/build",
            "/work/atlas/app/../build",
            "app/../build",
            "/tmp/x",
            "/dev/null",
            "a..b",
            "{a,b}/c",
        ] {
            assert!(!ground.is_outside(path), "{path}");
        }
        for path in [
            "/",
            "/work/atlas-web",
            "/work/atlas/../harbor",
            "~/x",
            "${HOME}/x",
            "../x",
            "app/../../x",
            "/tmp",
            "/tmp/../etc",
            "{build,/etc}/x",
        ] {
            assert!(ground.is_outside(path), "{path}");
        }
        assert!(Ground::default().is_outside("/work/atlas/build"));
        assert!(!Ground::default().is_outside("build"));
    }

    #[test]
    fn what_is_relative_begins_where_the_agent_stands() {
        let inside = ground(Some("/private/work/atlas/app"));
        assert!(!inside.is_outside("../build"));
        assert!(inside.is_outside("../../build"));
        let elsewhere = ground(Some("/work/harbor"));
        assert!(elsewhere.is_left());
        assert!(elsewhere.is_outside("build"));
        assert!(!elsewhere.is_outside("../atlas/build"));
    }

    #[test]
    fn a_step_out_of_the_project_and_back_is_followed() {
        let mut ground = ground(None);
        for (to, is_left) in [
            (Some("/work/atlas/app"), false),
            (Some("lib"), false),
            (Some(".."), false),
            (Some("../.."), true),
            (Some("lib"), true),
            (Some("/work/atlas"), false),
            (Some("$DIR"), true),
            (Some("lib"), true),
            (Some("/work/atlas"), false),
            (None, true),
        ] {
            ground.goes_to(to);
            assert_eq!(ground.is_left(), is_left, "{to:?}");
        }
    }
}
