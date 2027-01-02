use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::config::write_inside;
use crate::error::ProjectError;
use crate::frontmatter::{Document, model_in};
use crate::safe::leads_outside;

const SKILL_FILE: &str = "SKILL.md";
const MAX_NAME: usize = 64;
const ROLES: [(&str, &str); 4] = [
    ("planner", include_str!("../library/agents/planner.md")),
    (
        "implementer",
        include_str!("../library/agents/implementer.md"),
    ),
    ("reviewer", include_str!("../library/agents/reviewer.md")),
    ("qa", include_str!("../library/agents/qa.md")),
];

const BEFORE: [(&str, &str); 4] = [
    ("planner", include_str!("../library/before/planner.md")),
    (
        "implementer",
        include_str!("../library/before/implementer.md"),
    ),
    ("reviewer", include_str!("../library/before/reviewer.md")),
    ("qa", include_str!("../library/before/qa.md")),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KitKind {
    Agent,
    Skill,
}

impl KitKind {
    pub const ALL: [KitKind; 2] = [KitKind::Agent, KitKind::Skill];

    pub fn label(self) -> &'static str {
        match self {
            KitKind::Agent => "agent",
            KitKind::Skill => "skill",
        }
    }

    fn folder(self) -> &'static str {
        match self {
            KitKind::Agent => "agents",
            KitKind::Skill => "skills",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitItem {
    pub kind: KitKind,
    pub name: String,
    pub description: String,
    pub model: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kit {
    boundary: PathBuf,
    home: PathBuf,
}

impl Kit {
    pub fn of_project(root: &Path) -> Self {
        Self {
            boundary: root.to_path_buf(),
            home: root.join(".claude"),
        }
    }

    pub fn library(home: &Path) -> Self {
        let home = home.join("library");
        Self {
            boundary: home.clone(),
            home,
        }
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    pub fn seed(&self) -> Result<(), ProjectError> {
        if self.home.exists() {
            return self.renew();
        }
        fs::create_dir_all(&self.home).map_err(|source| ProjectError::Unwritable {
            path: self.home.clone(),
            source,
        })?;
        for (name, text) in ROLES {
            self.write(KitKind::Agent, &Document::parse(text, name))?;
        }
        Ok(())
    }

    fn renew(&self) -> Result<(), ProjectError> {
        for (name, before) in BEFORE {
            let untouched = Document::parse(before, name);
            let is_untouched = |known: Document| known == untouched;
            let now = ROLES.iter().find(|(role, _)| *role == name);
            if let Some((_, text)) = now
                && self.read(KitKind::Agent, name).is_ok_and(is_untouched)
            {
                self.write(KitKind::Agent, &Document::parse(text, name))?;
            }
        }
        Ok(())
    }

    pub fn path(&self, kind: KitKind, name: &str) -> Result<PathBuf, ProjectError> {
        if !valid_name(name) {
            return Err(ProjectError::Invalid(format!(
                "{name:?} cannot be the name of a {}: use letters, digits, dots and dashes",
                kind.label()
            )));
        }
        let folder = self.home.join(kind.folder());
        Ok(match kind {
            KitKind::Agent => folder.join(format!("{name}.md")),
            KitKind::Skill => folder.join(name).join(SKILL_FILE),
        })
    }

    pub fn name_of(&self, kind: KitKind, file: &Path) -> Option<String> {
        let named = match kind {
            KitKind::Agent => file.file_stem(),
            KitKind::Skill => file.parent().and_then(Path::file_name),
        };
        let name = named?.to_str()?.to_owned();
        let is_it = self.path(kind, &name).is_ok_and(|path| path == file);
        is_it.then_some(name)
    }

    pub fn has(&self, kind: KitKind, name: &str) -> bool {
        self.path(kind, name).is_ok_and(|path| path.is_file())
    }

    pub fn list(&self) -> Result<Vec<KitItem>, ProjectError> {
        let mut items = Vec::new();
        for kind in KitKind::ALL {
            let folder = self.home.join(kind.folder());
            let entries = match fs::read_dir(&folder) {
                Ok(entries) => entries,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(source) => {
                    return Err(ProjectError::Unreadable {
                        path: folder,
                        source,
                    });
                }
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let name = match kind {
                    KitKind::Agent => path
                        .extension()
                        .is_some_and(|extension| extension == "md")
                        .then(|| path.file_stem())
                        .flatten(),
                    KitKind::Skill => path
                        .join(SKILL_FILE)
                        .is_file()
                        .then(|| path.file_name())
                        .flatten(),
                };
                let Some(name) = name.and_then(|name| name.to_str()) else {
                    continue;
                };
                if let Ok(document) = self.read(kind, name) {
                    items.push(KitItem {
                        kind,
                        name: name.to_owned(),
                        model: model_in(&document.extra),
                        description: document.description,
                    });
                }
            }
        }
        items.sort_by(|left, right| (left.kind, &left.name).cmp(&(right.kind, &right.name)));
        Ok(items)
    }

    pub fn read(&self, kind: KitKind, name: &str) -> Result<Document, ProjectError> {
        let path = self.path(kind, name)?;
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Document::parse(&text, name)),
            Err(error) if error.kind() == ErrorKind::NotFound => Err(ProjectError::Missing {
                kind: kind.label(),
                name: name.to_owned(),
            }),
            Err(source) => Err(ProjectError::Unreadable { path, source }),
        }
    }

    pub fn write(&self, kind: KitKind, document: &Document) -> Result<PathBuf, ProjectError> {
        let path = self.path(kind, &document.name)?;
        if document.description.trim().is_empty() {
            return Err(ProjectError::Invalid(format!(
                "the {} {} needs a description",
                kind.label(),
                document.name
            )));
        }
        write_inside(&self.boundary, &path, &document.to_text())?;
        Ok(path)
    }

    pub fn rename(&self, kind: KitKind, old: &str, new: &str) -> Result<(), ProjectError> {
        if old == new {
            return Ok(());
        }
        let (from, to) = (self.path(kind, old)?, self.path(kind, new)?);
        let (from, to) = match kind {
            KitKind::Agent => (from, to),
            KitKind::Skill => (
                from.parent().map(Path::to_path_buf).unwrap_or(from),
                to.parent().map(Path::to_path_buf).unwrap_or(to),
            ),
        };
        if fs::symlink_metadata(&to).is_ok() {
            return Err(ProjectError::Invalid(format!(
                "a {} named {new} already exists",
                kind.label()
            )));
        }
        if leads_outside(&self.boundary, &from) || leads_outside(&self.boundary, &to) {
            return Err(ProjectError::LeadsOutside { path: to });
        }
        match fs::rename(&from, &to) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(source) => Err(ProjectError::Unwritable { path: to, source }),
        }
    }

    fn entry(&self, kind: KitKind, name: &str) -> Result<PathBuf, ProjectError> {
        let path = self.path(kind, name)?;
        Ok(match kind {
            KitKind::Agent => path,
            KitKind::Skill => path.parent().map(Path::to_path_buf).unwrap_or(path),
        })
    }

    pub fn is_a_link(&self, kind: KitKind, name: &str) -> bool {
        let found = self.entry(kind, name).ok().map(fs::symlink_metadata);
        found.is_some_and(|found| found.is_ok_and(|found| found.file_type().is_symlink()))
    }

    pub fn remove(
        &self,
        kind: KitKind,
        name: &str,
        trash: impl FnOnce(&Path) -> io::Result<()>,
    ) -> Result<(), ProjectError> {
        let target = self.entry(kind, name)?;
        let Ok(found) = fs::symlink_metadata(&target) else {
            return Ok(());
        };
        if target
            .parent()
            .is_none_or(|folder| leads_outside(&self.boundary, folder))
        {
            return Err(ProjectError::LeadsOutside { path: target });
        }
        let removed = if found.file_type().is_symlink() {
            fs::remove_file(&target)
        } else {
            trash(&target)
        };
        match removed {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(source) => Err(ProjectError::Unwritable {
                path: target,
                source,
            }),
        }
    }

    pub fn copy_into(&self, kind: KitKind, name: &str, other: &Kit) -> Result<(), ProjectError> {
        let document = self.read(kind, name)?;
        let written = other.write(kind, &document)?;
        if kind == KitKind::Skill
            && let (Some(from), Some(to)) = (self.path(kind, name)?.parent(), written.parent())
        {
            copy_beside(from, to, &other.boundary)?;
        }
        Ok(())
    }
}

fn copy_beside(from: &Path, to: &Path, boundary: &Path) -> Result<(), ProjectError> {
    let unreadable = |path: &Path, source| ProjectError::Unreadable {
        path: path.to_path_buf(),
        source,
    };
    let entries = fs::read_dir(from).map_err(|source| unreadable(from, source))?;
    for entry in entries.flatten() {
        let source = entry.path();
        let target = to.join(entry.file_name());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let unwritable = |source| ProjectError::Unwritable {
            path: target.clone(),
            source,
        };
        if leads_outside(boundary, &target) {
            return Err(ProjectError::LeadsOutside { path: target });
        }
        if kind.is_dir() {
            fs::create_dir_all(&target).map_err(unwritable)?;
            copy_beside(&source, &target, boundary)?;
        } else if kind.is_file() && entry.file_name() != SKILL_FILE {
            fs::copy(&source, &target).map_err(unwritable)?;
        }
    }
    Ok(())
}

pub fn valid_name(name: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    (1..=MAX_NAME).contains(&name.len())
        && name.bytes().all(allowed)
        && !name.starts_with('.')
        && !name.contains("..")
}

pub fn plain_name(name: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    valid_name(name) && name.bytes().all(allowed) && !name.starts_with('-') && !name.ends_with('-')
}

pub fn slug(text: &str) -> String {
    latin_slug(text).unwrap_or_else(|| "prompt".to_owned())
}

pub fn latin_slug(text: &str) -> Option<String> {
    let mut name = String::new();
    for next in text.chars().flat_map(char::to_lowercase) {
        if next.is_ascii_alphanumeric() {
            name.push(next);
        } else if let Some(latin) = latin(next) {
            name.push_str(latin);
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
    }
    let name: String = name.trim_end_matches('-').chars().take(MAX_NAME).collect();
    let name = name.trim_end_matches('-').to_owned();
    (!name.is_empty()).then_some(name)
}

fn latin(letter: char) -> Option<&'static str> {
    const CYRILLIC: [&str; 32] = [
        "a", "b", "v", "g", "d", "e", "zh", "z", "i", "y", "k", "l", "m", "n", "o", "p", "r", "s",
        "t", "u", "f", "h", "ts", "ch", "sh", "sch", "", "y", "", "e", "yu", "ya",
    ];
    match letter {
        'а'..='я' => CYRILLIC.get(letter as usize - 'а' as usize).copied(),
        'ё' => Some("e"),
        'ә' => Some("a"),
        'ғ' => Some("g"),
        'қ' => Some("q"),
        'ң' => Some("n"),
        'ө' => Some("o"),
        'ұ' | 'ү' => Some("u"),
        'һ' => Some("h"),
        'і' => Some("i"),
        _ => None,
    }
}
