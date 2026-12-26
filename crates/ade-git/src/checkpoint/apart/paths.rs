use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const PYTHON: &str = "pyvenv.cfg";
const PACKAGES: &str = "site-packages";
const LINKS: [&str; 2] = ["pth", "egg-link"];
const EDITABLE: &str = "__editable__";
const LARGEST: u64 = 256 * 1024;

#[derive(Clone, Debug)]
pub(super) struct Paths {
    from: Vec<String>,
    to: String,
}

impl Paths {
    pub(super) fn between(project: &Path, common: &Path, work: &Path) -> Self {
        let main = common.canonicalize().ok();
        let main = main.as_deref().and_then(Path::parent);
        let from = [Some(project), main].into_iter().flatten();
        let mut from: Vec<String> = from
            .filter_map(|place| place.to_str().map(str::to_owned))
            .collect();
        from.sort_by_key(|place| std::cmp::Reverse(place.len()));
        from.dedup();
        Self {
            from,
            to: work.to_string_lossy().into_owned(),
        }
    }

    pub(super) fn lead_here(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for from in &self.from {
            text = led(&text, from, &self.to);
        }
        text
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
        let paths = Paths {
            from: vec!["/work/shop".to_owned()],
            to: "/apart/work".to_owned(),
        };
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
}
