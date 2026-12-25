use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::index;
use ade_files::keys::on_the_other_layout;
use ade_files::tree::Entry;

const MOST_FOUND: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    Reading,
    Empty,
    NoAccess,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Folder { is_open: bool },
    File,
    Note(Note),
    Naming,
    Problem,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub path: PathBuf,
    pub name: String,
    pub depth: usize,
    pub kind: Kind,
    pub is_ignored: bool,
    pub leads_to: Option<PathBuf>,
    pub letters: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Folder {
    Reading,
    Read(Arc<[Entry]>),
    Shut,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Naming {
    pub folder: PathBuf,
    pub of: Option<PathBuf>,
    pub has_a_problem: bool,
}

#[derive(Debug, Default)]
pub struct Model {
    root: PathBuf,
    open: HashSet<PathBuf>,
    folders: HashMap<PathBuf, Folder>,
}

fn plain(path: &Path, depth: usize, kind: Kind) -> Row {
    Row {
        path: path.to_owned(),
        name: String::new(),
        depth,
        kind,
        is_ignored: false,
        leads_to: None,
        letters: None,
    }
}

impl Row {
    fn of(entry: &Entry, depth: usize, is_open: bool) -> Self {
        Self {
            path: entry.path.clone(),
            name: entry.name.clone(),
            depth,
            kind: match entry.is_folder {
                true => Kind::Folder { is_open },
                false => Kind::File,
            },
            is_ignored: entry.is_ignored,
            leads_to: entry.leads_to.clone(),
            letters: None,
        }
    }

    pub fn is_folder(&self) -> bool {
        matches!(self.kind, Kind::Folder { .. })
    }

    pub fn is_a_place(&self) -> bool {
        matches!(self.kind, Kind::Folder { .. } | Kind::File)
    }
}

impl Model {
    pub fn new(root: &Path, open: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            root: root.to_owned(),
            open: open.into_iter().collect(),
            folders: HashMap::new(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn open_folders(&self) -> Vec<PathBuf> {
        let mut open: Vec<PathBuf> = self.open.iter().cloned().collect();
        open.sort_unstable();
        open
    }

    pub fn is_open(&self, folder: &Path) -> bool {
        self.open.contains(folder)
    }

    pub fn opens(&mut self, folder: &Path, is_open: bool) {
        match is_open {
            true => self.open.insert(folder.to_owned()),
            false => self.open.remove(folder),
        };
    }

    pub fn shows(&mut self, path: &Path) {
        let folders = path.ancestors().skip(1);
        let inside = folders.take_while(|folder| folder.starts_with(&self.root));
        let inside: Vec<PathBuf> = inside.map(Path::to_owned).collect();
        self.open.extend(inside);
    }

    pub fn wanted(&self) -> Vec<PathBuf> {
        let mut wanted: Vec<PathBuf> = Vec::new();
        let mut folders = vec![self.root.clone()];
        while let Some(folder) = folders.pop() {
            match self.folders.get(&folder) {
                None => wanted.push(folder),
                Some(Folder::Read(entries)) => {
                    let open = entries.iter().filter(|entry| self.is_open_here(entry));
                    folders.extend(open.map(|entry| entry.path.clone()));
                }
                Some(Folder::Reading | Folder::Shut) => {}
            }
        }
        wanted
    }

    fn is_open_here(&self, entry: &Entry) -> bool {
        entry.is_folder && self.open.contains(&entry.path)
    }

    pub fn seen_folders(&self) -> Vec<PathBuf> {
        let known = self.folders.keys();
        let seen = known.filter(|folder| **folder == self.root || self.open.contains(*folder));
        seen.cloned().collect()
    }

    pub fn is_reading(&mut self, folder: &Path) {
        let known = self.folders.entry(folder.to_owned());
        known.or_insert(Folder::Reading);
    }

    pub fn has_read(&mut self, folder: &Path, read: Folder) {
        self.folders.insert(folder.to_owned(), read);
    }

    pub fn folder(&self, folder: &Path) -> Option<&Folder> {
        self.folders.get(folder)
    }

    pub fn rows(&self, naming: Option<&Naming>) -> Vec<Row> {
        let mut rows = Vec::new();
        self.add_rows(&self.root, 0, naming, &mut rows);
        rows
    }

    fn add_rows(&self, folder: &Path, depth: usize, naming: Option<&Naming>, rows: &mut Vec<Row>) {
        let new = naming.filter(|naming| naming.of.is_none() && naming.folder == folder);
        add_naming(new, depth, rows);
        let entries = match self.folders.get(folder) {
            Some(Folder::Read(entries)) => entries,
            Some(Folder::Shut) => {
                rows.push(plain(folder, depth, Kind::Note(Note::NoAccess)));
                return;
            }
            Some(Folder::Reading) | None => {
                rows.push(plain(folder, depth, Kind::Note(Note::Reading)));
                return;
            }
        };
        if entries.is_empty() && new.is_none() {
            rows.push(plain(folder, depth, Kind::Note(Note::Empty)));
        }
        for entry in entries.iter() {
            let renames =
                naming.filter(|naming| naming.of.as_deref() == Some(entry.path.as_path()));
            if renames.is_some() {
                add_naming(renames, depth, rows);
            } else {
                let is_open = self.is_open_here(entry);
                rows.push(Row::of(entry, depth, is_open));
                if is_open {
                    self.add_rows(&entry.path, depth + 1, naming, rows);
                }
            }
        }
    }
}

fn add_naming(naming: Option<&Naming>, depth: usize, rows: &mut Vec<Row>) {
    let Some(naming) = naming else {
        return;
    };
    rows.push(plain(&naming.folder, depth, Kind::Naming));
    if naming.has_a_problem {
        rows.push(plain(&naming.folder, depth, Kind::Problem));
    }
}

type Letters = (usize, usize);
type Met<'a> = (&'a str, Letters);

fn found_in(name: &str, typed: &str) -> Option<Letters> {
    let low = name.to_lowercase();
    let at = low.find(typed)?;
    let is_as_long = low.len() == name.len();
    Some(match is_as_long {
        true => (at, at + typed.len()),
        false => (0, 0),
    })
}

pub fn filtered(files: &index::Files, typed: &str) -> (Vec<Row>, usize) {
    let typed = typed.trim().to_lowercase();
    let other = on_the_other_layout(&typed);
    let mut folders: BTreeMap<&str, Vec<Met<'_>>> = BTreeMap::new();
    let mut count = 0;
    for path in &files.paths {
        let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
        let by_path = || match typed.contains('/') {
            true => path.to_lowercase().contains(&typed).then_some((0, 0)),
            false => None,
        };
        let by_keys = || {
            let other = other.as_deref()?;
            found_in(name, other).map(|_| (0, 0))
        };
        let letters = found_in(name, &typed).or_else(by_path).or_else(by_keys);
        if let Some(letters) = letters {
            count += 1;
            if count <= MOST_FOUND {
                folders.entry(folder).or_default().push((name, letters));
            }
        }
    }
    let mut rows = Vec::new();
    for (folder, names) in folders {
        let path = files.root.join(folder);
        let depth = usize::from(!folder.is_empty());
        if !folder.is_empty() {
            rows.push(Row {
                name: folder.to_owned(),
                ..plain(&path, 0, Kind::Folder { is_open: true })
            });
        }
        rows.extend(names.into_iter().map(|(name, letters)| Row {
            name: name.to_owned(),
            letters: Some(letters).filter(|(from, to)| from < to),
            ..plain(&path.join(name), depth, Kind::File)
        }));
    }
    (rows, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str, is_folder: bool) -> Entry {
        let name = path.rsplit('/').next().unwrap().to_owned();
        Entry {
            name,
            path: path.into(),
            is_folder,
            is_ignored: false,
            leads_to: None,
        }
    }

    fn read(entries: &[(&str, bool)]) -> Folder {
        let entries = entries
            .iter()
            .map(|(path, is_folder)| entry(path, *is_folder));
        Folder::Read(entries.collect())
    }

    fn told(rows: &[Row]) -> Vec<String> {
        let shown = rows.iter().map(|row| {
            let name = match row.kind {
                Kind::Folder { is_open: true } => format!("v {}", row.name),
                Kind::Folder { is_open: false } => format!("> {}", row.name),
                Kind::File => row.name.clone(),
                other => format!("{other:?}"),
            };
            format!("{}{name}", " ".repeat(row.depth))
        });
        shown.collect()
    }

    fn model() -> Model {
        let mut model = Model::new(Path::new("/w"), []);
        assert_eq!(model.wanted(), [PathBuf::from("/w")]);
        let top = read(&[("/w/lib", true), ("/w/test", true), ("/w/a.md", false)]);
        model.has_read(Path::new("/w"), top);
        model
    }

    #[test]
    fn an_open_folder_shows_what_is_in_it() {
        let mut model = model();
        assert_eq!(told(&model.rows(None)), ["> lib", "> test", "a.md"]);
        model.opens(Path::new("/w/lib"), true);
        assert_eq!(model.wanted(), [PathBuf::from("/w/lib")]);
        model.is_reading(Path::new("/w/lib"));
        assert!(model.wanted().is_empty());
        let rows = told(&model.rows(None));
        assert_eq!(rows, ["v lib", " Note(Reading)", "> test", "a.md"]);
        model.has_read(Path::new("/w/lib"), read(&[("/w/lib/x.dart", false)]));
        model.opens(Path::new("/w/test"), true);
        model.has_read(Path::new("/w/test"), read(&[]));
        let rows = told(&model.rows(None));
        assert_eq!(rows, ["v lib", " x.dart", "v test", " Note(Empty)", "a.md"]);
        model.has_read(Path::new("/w/test"), Folder::Shut);
        assert_eq!(told(&model.rows(None))[3], " Note(NoAccess)");
    }

    #[test]
    fn a_name_is_typed_where_the_file_will_stand() {
        let mut model = model();
        model.opens(Path::new("/w/lib"), true);
        model.has_read(Path::new("/w/lib"), read(&[]));
        let mut naming = Naming {
            folder: "/w/lib".into(),
            of: None,
            has_a_problem: true,
        };
        let rows = told(&model.rows(Some(&naming)));
        assert_eq!(rows, ["v lib", " Naming", " Problem", "> test", "a.md"]);
        naming = Naming {
            folder: "/w".into(),
            of: Some("/w/a.md".into()),
            has_a_problem: false,
        };
        let rows = told(&model.rows(Some(&naming)));
        assert_eq!(rows, ["v lib", " Note(Empty)", "> test", "Naming"]);
    }

    #[test]
    fn a_file_is_shown_by_opening_all_folders_over_it() {
        let mut model = model();
        model.shows(Path::new("/w/lib/split/x.dart"));
        for folder in ["/w", "/w/lib", "/w/lib/split"] {
            assert!(model.is_open(Path::new(folder)), "{folder}");
        }
        assert!(!model.is_open(Path::new("/")));
    }

    #[test]
    fn a_filter_shows_files_under_their_folders() {
        let paths = [
            "lib/split/Split.dart",
            "lib/split/sheet.dart",
            "main.dart",
            "split.md",
            "test/split/split_test.dart",
        ];
        let files = index::Files {
            root: "/w".into(),
            paths: paths.map(str::to_owned).to_vec(),
            is_cut: false,
        };
        let (rows, count) = filtered(&files, "spl");
        let wanted = [
            "split.md",
            "v lib/split",
            " Split.dart",
            "v test/split",
            " split_test.dart",
        ];
        assert_eq!(
            (told(&rows), count),
            (wanted.map(str::to_owned).to_vec(), 3)
        );
        assert_eq!(rows[2].letters, Some((0, 3)));
        assert_eq!(rows[2].path, Path::new("/w/lib/split/Split.dart"));
        let (by_keys, _) = filtered(&files, "ызд");
        assert_eq!(told(&by_keys), wanted);
        assert_eq!(filtered(&files, "lib/split/s").1, 2);
        assert_eq!(filtered(&files, "basket").1, 0);
    }
}
