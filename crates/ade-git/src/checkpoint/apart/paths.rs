use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const PYTHON: &str = "pyvenv.cfg";
const PACKAGES: &str = "site-packages";
const LINKS: [&str; 2] = ["pth", "egg-link"];
const EDITABLE: &str = "__editable__";
const LARGEST: u64 = 256 * 1024;
const HIDDEN: &str = "/private";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Way {
    from: PathBuf,
    is_of_the_main_folder: bool,
    to: PathBuf,
}

#[derive(Clone, Debug)]
pub(super) struct Paths {
    ways: Vec<Way>,
}

pub(super) struct Copy<'a> {
    pub(super) work: &'a Path,
    pub(super) folder: &'a Path,
}

impl Paths {
    pub(super) fn between(given: &Path, project: &Path, common: &Path, copy: &Copy) -> Self {
        let given: PathBuf = given.components().collect();
        let inside = copy.folder.strip_prefix(copy.work).unwrap_or(Path::new(""));
        let above = given
            .ends_with(inside)
            .then(|| given.ancestors().nth(inside.components().count()))
            .flatten();
        let main = common.canonicalize().ok();
        let main = main.as_deref().and_then(Path::parent);
        let known = [
            (Some(project), copy.work, false),
            (Some(given.as_path()), copy.folder, false),
            (above, copy.work, false),
            (main, copy.work, true),
        ];
        let known = known
            .into_iter()
            .filter_map(|(from, to, is_main)| Some((from?, to, is_main)));
        let mut ways: Vec<Way> = known
            .filter(|(from, ..)| from.is_absolute() && from.parent().is_some())
            .flat_map(|(from, to, is_of_the_main_folder)| {
                let names = [Some(from.to_path_buf()), without_the_hidden_part(from)];
                names.into_iter().flatten().map(move |from| Way {
                    from,
                    is_of_the_main_folder,
                    to: to.to_path_buf(),
                })
            })
            .collect();
        ways.sort_unstable();
        ways.dedup_by(|next, kept| next.from == kept.from);
        ways.sort_by_key(|way| std::cmp::Reverse(way.from.as_os_str().len()));
        Self { ways }
    }

    pub(super) fn lead_here(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for way in &self.ways {
            if let Some(from) = way.from.to_str() {
                text = led(&text, from, &way.to.to_string_lossy());
            }
        }
        text
    }

    pub(super) fn of_a_link(&self, leads: &Path) -> Option<PathBuf> {
        let mut own = self.ways.iter().filter(|way| !way.is_of_the_main_folder);
        own.find_map(|way| Some(way.to.join(leads.strip_prefix(&way.from).ok()?)))
    }

    pub(super) fn change(&self, file: &Path) -> io::Result<()> {
        let about = fs::symlink_metadata(file)?;
        if !about.is_file() || about.len() > LARGEST {
            return Ok(());
        }
        let Ok(text) = String::from_utf8(fs::read(file)?) else {
            return Ok(());
        };
        let here = self.lead_here(&text);
        match here == text {
            true => Ok(()),
            false => fs::write(file, here),
        }
    }

    pub(super) fn change_a_python(&self, venv: &Path) {
        if !venv.join(PYTHON).is_file() {
            return;
        }
        for file in files_that_name_a_place(venv) {
            let _ = self.change(&file);
        }
    }
}

fn without_the_hidden_part(place: &Path) -> Option<PathBuf> {
    let shown = Path::new("/").join(place.strip_prefix(HIDDEN).ok()?);
    let is_the_same = shown.canonicalize().ok()? == place.canonicalize().ok()?;
    is_the_same.then_some(shown)
}

fn led(text: &str, from: &str, to: &str) -> String {
    let goes_on = |letter: char| letter.is_alphanumeric() || "-_.".contains(letter);
    let mut led = String::with_capacity(text.len());
    let mut done = 0;
    for (at, found) in text.match_indices(from) {
        let ends = at + found.len();
        if text[ends..].starts_with(goes_on) {
            continue;
        }
        led.push_str(&text[done..at]);
        led.push_str(to);
        done = ends;
    }
    led.push_str(&text[done..]);
    led
}

fn inside(folder: PathBuf) -> impl Iterator<Item = PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|entry| entry.path())
}

fn names_a_place(file: &Path) -> bool {
    let ends = file.extension().and_then(|end| end.to_str());
    let name = file.file_name().and_then(|name| name.to_str());
    ends.is_some_and(|end| LINKS.contains(&end))
        || name.is_some_and(|name| name.starts_with(EDITABLE))
}

fn files_that_name_a_place(venv: &Path) -> Vec<PathBuf> {
    let packages = inside(venv.join("lib")).map(|python| python.join(PACKAGES));
    let links = packages.flat_map(inside).filter(|file| names_a_place(file));
    let programs = inside(venv.join("bin"));
    [venv.join(PYTHON)]
        .into_iter()
        .chain(programs)
        .chain(links)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_folder_itself_leads_into_the_copy() {
        let work = Path::new("/apart/work");
        let copy = Copy { work, folder: work };
        let shop = Path::new("/work/shop");
        let paths = Paths::between(shop, shop, Path::new("/nowhere/.git"), &copy);
        for (text, wanted) in [
            (
                "BASE=sqlite:////work/shop/dev.db",
                "BASE=sqlite:////apart/work/dev.db",
            ),
            ("ROOT=\"/work/shop\"", "ROOT=\"/apart/work\""),
            ("/work/shop:/work/shop/bin", "/apart/work:/apart/work/bin"),
            ("API=/work/shop-api", "API=/work/shop-api"),
            ("OLD=/work/shop.old/x", "OLD=/work/shop.old/x"),
        ] {
            assert_eq!(paths.lead_here(text), wanted);
        }
    }

    #[test]
    fn a_folder_opened_by_another_name_leads_into_the_copy_by_every_name() {
        let work = Path::new("/apart/work");
        let copy = Copy {
            work,
            folder: &work.join("app"),
        };
        let (given, project) = (Path::new("/code/shop/app/"), Path::new("/disk/shop"));
        let paths = Paths::between(given, project, Path::new("/nowhere/.git"), &copy);
        for (text, wanted) in [
            ("/code/shop/app/dev.db", "/apart/work/app/dev.db"),
            ("/code/shop/dev.db", "/apart/work/dev.db"),
            ("/disk/shop/app/dev.db", "/apart/work/app/dev.db"),
            ("/code/shops/dev.db", "/code/shops/dev.db"),
        ] {
            assert_eq!(paths.lead_here(text), wanted);
            let link = paths.of_a_link(Path::new(text));
            assert_eq!(link.is_some(), text != wanted);
            assert!(link.is_none_or(|link| link == Path::new(wanted)));
        }
        let elsewhere = Paths::between(Path::new("/other"), project, Path::new("/x/.git"), &copy);
        assert_eq!(elsewhere.lead_here("/a/b"), "/a/b");
    }
}
