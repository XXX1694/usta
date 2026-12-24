use crate::error::GitError;
use crate::run::Git;

const CLEAN: i32 = 0;
const CONFLICTS: i32 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Foresight {
    Whole(String),
    Conflicts { tree: String, files: Vec<String> },
    Unknown,
}

impl Foresight {
    pub(crate) fn tree(&self) -> Option<&str> {
        match self {
            Foresight::Whole(tree) | Foresight::Conflicts { tree, .. } => Some(tree),
            Foresight::Unknown => None,
        }
    }
}

pub(crate) fn foresee(git: &Git<'_>, theirs: &str) -> Result<Foresight, GitError> {
    let output = git.output(&[
        "merge-tree",
        "--write-tree",
        "--name-only",
        "-z",
        "--no-messages",
        "--allow-unrelated-histories",
        "HEAD",
        theirs,
    ])?;
    let listed = names_in(&output.stdout);
    let Some((tree, files)) = listed.split_first() else {
        return Ok(Foresight::Unknown);
    };
    Ok(match output.status.code() {
        Some(CLEAN) => Foresight::Whole(tree.clone()),
        Some(CONFLICTS) if !files.is_empty() => Foresight::Conflicts {
            tree: tree.clone(),
            files: files.to_vec(),
        },
        _ => Foresight::Unknown,
    })
}

pub(crate) fn names_in(listing: &[u8]) -> Vec<String> {
    listing
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}

const A_REPOSITORY: &str = "160000";

pub(crate) fn written(git: &Git<'_>, from: &str, to: &str) -> Result<Vec<String>, GitError> {
    let list = [
        "diff-tree",
        "-r",
        "-z",
        "--no-renames",
        "--diff-filter=ACMT",
    ];
    let told = names_in(&git.run(&[&list[..], &[from, to]].concat())?);
    let (heads, paths): (Vec<_>, Vec<_>) = told
        .into_iter()
        .enumerate()
        .partition(|(at, _)| at % 2 == 0);
    let is_written = |head: &str| {
        let parts: Vec<&str> = head.split(' ').collect();
        matches!(parts.as_slice(), [_, mode, was, is, _] if *mode != A_REPOSITORY && was != is)
    };
    Ok(heads
        .into_iter()
        .zip(paths)
        .filter(|((_, head), _)| is_written(head))
        .map(|(_, (_, path))| path)
        .collect())
}

pub(crate) fn as_lines(paths: impl IntoIterator<Item = String>) -> String {
    let mut lines: Vec<String> = paths
        .into_iter()
        .filter(|path| !path.contains('\n'))
        .map(|path| format!("{path}\n"))
        .collect();
    lines.sort_unstable();
    lines.concat()
}

pub(crate) fn changed(
    git: &Git<'_>,
    kind: &str,
    from: &str,
    to: &str,
) -> Result<Vec<String>, GitError> {
    let kind = format!("--diff-filter={kind}");
    let list = [
        "diff-tree",
        "-r",
        "-z",
        "--no-renames",
        "--name-only",
        &kind,
        from,
        to,
    ];
    Ok(names_in(&git.run(&list)?))
}
