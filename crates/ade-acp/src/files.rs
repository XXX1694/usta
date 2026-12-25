use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use ade_core::is_private;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::speech::{Answer, INTERNAL, NOT_FOUND, Refusal};

const RUNS_LATER: [&str; 5] = [".git", ".claude", ".gemini", ".husky", ".mcp.json"];
const LONGEST: u64 = 16 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Read {
    pub(crate) path: PathBuf,
    #[serde(default)]
    line: Option<usize>,
    #[serde(default)]
    limit: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Write {
    pub(crate) path: PathBuf,
    pub(crate) content: String,
}

fn refused(error: &std::io::Error) -> Refusal {
    match error.kind() {
        ErrorKind::NotFound => Refusal::new(NOT_FOUND, "There is no such file"),
        _ => Refusal::new(INTERNAL, error.to_string()),
    }
}

async fn whole(path: &Path) -> Result<String, Refusal> {
    let size = tokio::fs::metadata(path).await;
    if size.map_err(|error| refused(&error))?.len() > LONGEST {
        return Err(Refusal::new(
            INTERNAL,
            "The file is too large to be read at once",
        ));
    }
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|error| refused(&error))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

impl Read {
    pub(crate) async fn is_answered(&self) -> Answer {
        let text = whole(&self.path).await?;
        let is_whole = self.line.is_none() && self.limit.is_none();
        let content = match is_whole {
            true => text,
            false => {
                let lines = text.split_inclusive('\n');
                let from = self.line.unwrap_or(1).saturating_sub(1);
                lines
                    .skip(from)
                    .take(self.limit.unwrap_or(usize::MAX))
                    .collect()
            }
        };
        Ok(json!({ "content": content }))
    }
}

impl Write {
    pub(crate) async fn before(&self) -> Result<Option<String>, Refusal> {
        match whole(&self.path).await {
            Ok(text) => Ok(Some(text)),
            Err(refusal) if refusal.code == NOT_FOUND => Ok(None),
            Err(refusal) => Err(refusal),
        }
    }

    pub(crate) async fn is_done(&self) -> Answer {
        let written = async {
            if let Some(folder) = self.path.parent() {
                tokio::fs::create_dir_all(folder).await?;
            }
            tokio::fs::write(&self.path, &self.content).await
        };
        written.await.map_err(|error| refused(&error))?;
        Ok(Value::Null)
    }
}

async fn real(path: &Path) -> Option<PathBuf> {
    let mut known = path;
    let mut rest = Vec::new();
    loop {
        if let Ok(real) = tokio::fs::canonicalize(known).await {
            return Some(rest.iter().rev().fold(real, |real, part| real.join(part)));
        }
        rest.push(known.file_name()?.to_owned());
        known = known.parent()?;
    }
}

pub(crate) async fn may_be_written_unasked(path: &Path, folder: &Path) -> bool {
    let is_hidden = |path: &Path| is_private(&path.to_string_lossy());
    let is_plain = path.is_absolute() && !is_hidden(path);
    let places = (real(path).await, real(folder).await);
    let (Some(path), Some(folder)) = places else {
        return false;
    };
    let runs_later = |part: Component<'_>| {
        let part = part.as_os_str();
        RUNS_LATER
            .iter()
            .any(|known| part.eq_ignore_ascii_case(known))
    };
    let inside = path.strip_prefix(&folder);
    inside.is_ok_and(|inside| !inside.components().any(runs_later)) && is_plain && !is_hidden(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &Path, line: Option<usize>, limit: Option<usize>) -> Read {
        Read {
            path: path.to_owned(),
            line,
            limit,
        }
    }

    #[tokio::test]
    async fn a_part_of_a_file_is_read_by_its_lines() {
        let room = tempfile::tempdir().unwrap();
        let file = room.path().join("a");
        std::fs::write(&file, "one\ntwo\nthree").unwrap();
        let said = async |line, limit| {
            let answer = read(&file, line, limit).is_answered().await.unwrap();
            answer["content"].as_str().unwrap().to_owned()
        };
        assert_eq!(said(None, None).await, "one\ntwo\nthree");
        assert_eq!(said(Some(2), Some(1)).await, "two\n");
        assert_eq!(said(Some(3), None).await, "three");
        assert_eq!(said(Some(9), None).await, "");
        let gone = read(&room.path().join("b"), None, None).is_answered().await;
        assert_eq!(gone.unwrap_err().code, NOT_FOUND);
    }

    #[tokio::test]
    async fn only_a_plain_file_of_the_project_is_written_without_a_card() {
        let room = tempfile::tempdir().unwrap();
        let folder = room.path().join("harbor");
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(room.path().join("other")).unwrap();
        let link = folder.join("link");
        std::os::unix::fs::symlink(room.path().join("other"), &link).unwrap();
        std::fs::write(folder.join(".env"), "KEY=1").unwrap();
        std::os::unix::fs::symlink(folder.join(".env"), folder.join("notes.txt")).unwrap();
        let may = async |path: PathBuf| may_be_written_unasked(&path, &folder).await;
        assert!(may(folder.join("src/new/cart.rs")).await);
        for other in [
            room.path().join("other/a"),
            folder.join("../other/a"),
            link.join("a"),
            folder.join(".env"),
            folder.join("notes.txt"),
            folder.join(".git/hooks/pre-commit"),
            folder.join(".GIT/config"),
            folder.join(".claude/settings.local.json"),
            folder.join("app/.gemini/settings.json"),
            folder.join(".mcp.json"),
            PathBuf::from("cart.rs"),
        ] {
            assert!(!may(other.clone()).await, "{}", other.display());
        }
    }
}
