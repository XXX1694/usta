use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ade_core::is_private;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::speech::{Answer, INTERNAL, NOT_FOUND, Refusal};

const RUNS_LATER: [&str; 5] = [".git", ".claude", ".gemini", ".husky", ".mcp.json"];
const LONGEST: u64 = 16 * 1024 * 1024;
const MOST_LINKS: usize = 40;
pub(crate) const NO_FILE: &str = "There is no such file";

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
        ErrorKind::NotFound => Refusal::new(NOT_FOUND, NO_FILE),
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
    pub(crate) async fn place(&self) -> Option<PathBuf> {
        tokio::fs::canonicalize(&self.path).await.ok()
    }

    pub(crate) fn at(self, path: PathBuf) -> Self {
        Self { path, ..self }
    }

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

async fn led_by(link: &Path) -> Option<PathBuf> {
    let to = tokio::fs::read_link(link).await.ok()?;
    Some(link.parent()?.join(to))
}

pub(crate) async fn real(path: &Path) -> Option<PathBuf> {
    let mut known = path.to_owned();
    let mut rest = Vec::new();
    let mut links = 0;
    loop {
        if let Ok(real) = tokio::fs::canonicalize(&known).await {
            return Some(rest.iter().rev().fold(real, |real, part| real.join(part)));
        }
        if let Some(there) = led_by(&known).await {
            links += 1;
            if links > MOST_LINKS {
                return None;
            }
            known = there;
            continue;
        }
        rest.push(known.file_name()?.to_owned());
        known = known.parent()?.to_owned();
    }
}

pub(crate) async fn leads_to(path: &Path, folder: &Path) -> Option<PathBuf> {
    let inside = path.strip_prefix(folder).ok()?;
    let (place, folder) = (real(path).await?, real(folder).await?);
    (place != folder.join(inside)).then_some(place)
}

pub(crate) fn runs_later(inside: &Path) -> bool {
    inside.components().any(|part| {
        let part = part.as_os_str();
        let mut known = RUNS_LATER.iter();
        known.any(|known| part.eq_ignore_ascii_case(known))
    })
}

fn is_hidden(path: &Path) -> bool {
    is_private(&path.to_string_lossy())
}

pub(crate) async fn is_plain_in(path: &Path, folder: &Path) -> bool {
    let is_plain = path.is_absolute() && !is_hidden(path);
    let places = (real(path).await, real(folder).await);
    let (Some(path), Some(folder)) = places else {
        return false;
    };
    let inside = path.strip_prefix(&folder);
    is_plain && inside.is_ok_and(|inside| !runs_later(inside)) && !is_hidden(&path)
}

pub(crate) async fn may_be_read_unasked(path: &Path, place: &Path, folder: &Path) -> bool {
    let folder = real(folder).await;
    let is_inside = folder.is_some_and(|folder| place.starts_with(folder));
    is_inside && !is_hidden(path) && !is_hidden(place)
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
        let may = async |path: PathBuf| is_plain_in(&path, &folder).await;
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

    #[tokio::test]
    async fn a_link_to_a_file_that_is_not_there_yet_is_the_place_it_leads_to() {
        let room = tempfile::tempdir().unwrap();
        let room = room.path().canonicalize().unwrap();
        let folder = room.join("harbor");
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(room.join("other")).unwrap();
        for (name, to) in [
            ("whole", room.join("other/new")),
            ("beside", "../other/new".into()),
            ("chain", "beside".into()),
            ("folder", room.join("other/later")),
            ("hook", ".git/hooks/pre-commit".into()),
            ("round", "round".into()),
            ("own", "src/new.rs".into()),
        ] {
            std::os::unix::fs::symlink::<PathBuf, _>(to, folder.join(name)).unwrap();
        }
        let may = async |name: &str| is_plain_in(&folder.join(name), &folder).await;
        assert!(may("own").await, "it stays in the project");
        for out in ["whole", "beside", "chain", "folder/a", "hook", "round"] {
            assert!(!may(out).await, "{out}");
        }
        let leads = async |name: &str| leads_to(&folder.join(name), &folder).await;
        for name in ["whole", "beside", "chain"] {
            assert_eq!(leads(name).await, Some(room.join("other/new")), "{name}");
        }
        assert_eq!(leads("folder/a").await, Some(room.join("other/later/a")));
        assert_eq!(leads("src/cart.rs").await, None);
    }

    #[tokio::test]
    async fn only_a_plain_file_of_the_project_is_read_without_a_card() {
        let room = tempfile::tempdir().unwrap();
        let folder = room.path().join("harbor");
        std::fs::create_dir(&folder).unwrap();
        for name in ["harbor/cart.rs", "harbor/.env", "key"] {
            std::fs::write(room.path().join(name), "a").unwrap();
        }
        std::os::unix::fs::symlink(room.path().join("key"), folder.join("notes.txt")).unwrap();
        let may = async |name: &str| {
            let read = read(&room.path().join(name), None, None);
            let place = read.place().await.unwrap();
            may_be_read_unasked(&read.path, &place, &folder).await
        };
        assert!(may("harbor/cart.rs").await);
        for other in ["harbor/.env", "harbor/notes.txt", "key", "harbor/../key"] {
            assert!(!may(other).await, "{other}");
        }
    }
}
