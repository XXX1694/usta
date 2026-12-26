use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const SIGN: &str = "pyvenv.cfg";
const PACKAGES: &str = "site-packages";
const LINKS: [&str; 2] = ["pth", "egg-link"];
const EDITABLE: &str = "__editable__";
const LARGEST: u64 = 256 * 1024;

pub(super) fn is_one(folder: &Path) -> bool {
    folder.join(SIGN).is_file()
}

pub(super) fn leads_into(venv: &Path, project: &Path, work: &Path) {
    let (Some(from), Some(to)) = (project.to_str(), work.to_str()) else {
        return;
    };
    for file in files_that_name_a_place(venv) {
        let _ = renames(&file, from, to);
    }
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
    [venv.join(SIGN)]
        .into_iter()
        .chain(programs)
        .chain(links)
        .collect()
}

fn renames(file: &Path, from: &str, to: &str) -> io::Result<()> {
    let about = fs::symlink_metadata(file)?;
    if !about.is_file() || about.len() > LARGEST {
        return Ok(());
    }
    let Ok(text) = String::from_utf8(fs::read(file)?) else {
        return Ok(());
    };
    if text.contains(from) {
        fs::write(file, text.replace(from, to))?;
    }
    Ok(())
}
