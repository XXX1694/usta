use std::ops::Range;
use std::path::Path;
use std::time::Instant;

use similar::{Algorithm, DiffOp};

use crate::diff::{Reader, Side};
use crate::error::GitError;
use crate::hunk::TIME_LIMIT;
use crate::repo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineChange {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

pub fn committed_text(file: &Path) -> Result<Option<String>, GitError> {
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        return Ok(None);
    };
    let folder = folder.canonicalize()?;
    let repo = repo::open(&folder)?;
    let root = repo::root(&repo)?;
    let path = folder.join(name);
    let inside = path.strip_prefix(&root).ok().and_then(Path::to_str);
    let Some(inside) = inside else {
        return Ok(None);
    };
    Ok(match Reader::new(&repo)?.committed(inside)? {
        Side::Text(text) => Some(text),
        _ => None,
    })
}

pub fn committed_bytes(root: &Path, path: &str, at_most: u64) -> Result<Option<Vec<u8>>, GitError> {
    let repo = repo::open(root)?;
    Reader::new(&repo)?.committed_bytes(path, at_most)
}

pub fn line_changes(old: &str, new: &str) -> Vec<LineChange> {
    let old: Vec<&str> = old.lines().collect();
    let new: Vec<&str> = new.lines().collect();
    let until = Some(Instant::now() + TIME_LIMIT);
    let ops = similar::capture_diff_slices_deadline(Algorithm::Myers, &old, &new, until);
    let changes = ops
        .into_iter()
        .filter(|op| !matches!(op, DiffOp::Equal { .. }));
    changes
        .map(|op| LineChange {
            old: op.old_range(),
            new: op.new_range(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_names_the_lines_before_and_after() {
        let old = "one\ntwo\nthree\nfour\nfive\n";
        let new = "one\nTWO\nthree\nfour\nand\nfive\n";
        let told = |new: &str| -> Vec<(Range<usize>, Range<usize>)> {
            let changes = line_changes(old, new).into_iter();
            changes.map(|it| (it.old, it.new)).collect()
        };
        assert_eq!(told(new), [(1..2, 1..2), (4..4, 4..5)]);
        assert_eq!(told("one\nthree\nfour\nfive\n"), [(1..2, 1..1)]);
        assert!(told(old).is_empty());
        assert!(
            told(old.trim_end()).is_empty(),
            "the last line end is no change"
        );
    }
}
