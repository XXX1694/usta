use std::collections::HashMap;

use super::Checkpoints;
use super::files::listed;
use super::shadow::{Shadow, text};
use crate::diff::{FileDiff, LARGEST, Side, classify, compared};
use crate::error::GitError;
use crate::snapshot::ChangeKind;

const MOST_FILES: usize = 300;
const FOLDER_OF_ANOTHER: &str = "160000";
const LINK: &str = "120000";

struct Edited {
    path: String,
    modes: (String, String),
    texts: (String, String),
    status: String,
}

impl Checkpoints {
    pub fn edits_between_points(&self, from: &str, to: &str) -> Result<Vec<FileDiff>, GitError> {
        let shadow = self.open()?;
        let commit = |id: &str| shadow.commit(&self.session, id);
        shadow.compared(&commit(from)?, &commit(to)?)
    }

    pub fn edits_between(&self, from: &str, to: &str) -> Result<Vec<FileDiff>, GitError> {
        self.open()?.compared(from, to)
    }
}

impl Edited {
    fn of(line: &str, path: String) -> Option<Self> {
        let mut parts = line.strip_prefix(':')?.split(' ').map(str::to_owned);
        Some(Self {
            path,
            modes: (parts.next()?, parts.next()?),
            texts: (parts.next()?, parts.next()?),
            status: parts.next()?,
        })
    }

    fn wanted(&self) -> impl Iterator<Item = &str> {
        let sides = [
            (&self.modes.0, &self.texts.0),
            (&self.modes.1, &self.texts.1),
        ];
        let is_text = |mode: &str| mode != FOLDER_OF_ANOTHER;
        let named = |id: &str| id.bytes().any(|letter| letter != b'0');
        sides
            .into_iter()
            .filter(move |(mode, id)| is_text(mode) && named(id))
            .map(|(_, id)| id.as_str())
    }

    fn compared(self, sides: &mut HashMap<String, Side>) -> FileDiff {
        let kind = match self.status.as_str() {
            "A" => ChangeKind::Added,
            "D" => ChangeKind::Deleted,
            _ if (self.modes.0 == LINK) != (self.modes.1 == LINK) => ChangeKind::TypeChanged,
            _ => ChangeKind::Modified,
        };
        let missing = Side::Missing;
        let before = sides.get(&self.texts.0).unwrap_or(&missing);
        let after = sides.get(&self.texts.1).unwrap_or(&missing);
        compared(self.path, kind, before, after)
    }
}

impl Shadow {
    fn compared(&self, from: &str, to: &str) -> Result<Vec<FileDiff>, GitError> {
        let edited = self.edited(from, to)?;
        let wanted = edited.iter().flat_map(Edited::wanted);
        let mut sides = self.sides(wanted.collect())?;
        let compared = edited.into_iter().map(|file| file.compared(&mut sides));
        Ok(compared.collect())
    }

    fn edited(&self, from: &str, to: &str) -> Result<Vec<Edited>, GitError> {
        let compare = [
            "diff-tree",
            "-r",
            "-z",
            "--raw",
            "--no-abbrev",
            "--no-renames",
            from,
            to,
        ];
        let mut parts = listed(&self.run(&compare, &[])?).into_iter();
        let mut edited = Vec::new();
        while let (Some(line), Some(path)) = (parts.next(), parts.next()) {
            edited.extend(Edited::of(&line, path));
        }
        edited.truncate(MOST_FILES);
        Ok(edited)
    }

    pub(super) fn sides(&self, wanted: Vec<&str>) -> Result<HashMap<String, Side>, GitError> {
        let asked: String = wanted.iter().map(|id| format!("{id}\n")).collect();
        let check = ["cat-file", "--batch-check=%(objectname) %(objectsize)"];
        let sizes = text(&self.run(&check, asked.as_bytes())?);
        let mut sides = HashMap::new();
        let mut small = String::new();
        for (id, size) in sizes.lines().filter_map(|line| line.split_once(' ')) {
            match size.parse::<u64>() {
                Ok(size) if size <= LARGEST => small += &format!("{id}\n"),
                Ok(_) => drop(sides.insert(id.to_owned(), Side::TooLarge)),
                Err(_) => {}
            }
        }
        let batch = ["cat-file", "--batch=%(objectname) %(objectsize)"];
        let given = self.run(&batch, small.as_bytes())?;
        let mut left = given.as_slice();
        while let Some(end) = left.iter().position(|byte| *byte == b'\n') {
            let head = text(&left[..end]);
            let Some((id, size)) = head.split_once(' ') else {
                break;
            };
            let from = end + 1;
            let to = from + size.parse::<usize>().unwrap_or_default();
            let Some(bytes) = left.get(from..to) else {
                break;
            };
            sides.insert(id.to_owned(), classify(bytes.to_vec()));
            left = left.get(to + 1..).unwrap_or_default();
        }
        Ok(sides)
    }
}
