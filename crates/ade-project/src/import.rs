use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::ProjectError;
use crate::frontmatter::Document;
use crate::kit::slug;

const EXTENSIONS: [&str; 4] = ["md", "markdown", "txt", "prompt"];
const MAX_BYTES: u64 = 256 * 1024;
const MAX_DESCRIPTION: usize = 180;
const MARKUP: [char; 5] = ['*', '_', '`', '#', '>'];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub source: PathBuf,
    pub document: Document,
}

pub fn drafts(folder: &Path, taken: &[String]) -> Result<Vec<Draft>, ProjectError> {
    if !folder.is_dir() {
        return Err(ProjectError::NotAFolder(folder.to_path_buf()));
    }
    let entries = fs::read_dir(folder).map_err(|source| ProjectError::Unreadable {
        path: folder.to_path_buf(),
        source,
    })?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| EXTENSIONS.contains(&extension.to_lowercase().as_str()))
        })
        .filter(|path| {
            fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_BYTES)
        })
        .collect();
    files.sort();

    let mut taken: HashSet<String> = taken.iter().cloned().collect();
    let mut found = Vec::new();
    for source in files {
        let Ok(text) = fs::read_to_string(&source) else {
            continue;
        };
        if text.trim().is_empty() {
            continue;
        }
        let stem = source
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut document = Document::parse(&text, &stem);
        document.name = unique(slug(&document.name), &mut taken);
        document.extra.clear();
        if document.description.trim().is_empty() {
            document.description = describe(&document.body);
        }
        found.push(Draft { source, document });
    }
    Ok(found)
}

fn unique(name: String, taken: &mut HashSet<String>) -> String {
    let mut candidate = name.clone();
    let mut turn = 2;
    while !taken.insert(candidate.clone()) {
        candidate = format!("{name}-{turn}");
        turn += 1;
    }
    candidate
}

pub fn describe(body: &str) -> String {
    let mut heading = None;
    let mut sentence = None;
    for line in body.lines() {
        let clean = clean(line);
        if clean.is_empty() || line.trim_start().starts_with("```") {
            continue;
        }
        if line.trim_start().starts_with('#') {
            heading.get_or_insert(clean);
        } else {
            sentence = Some(first_sentence(&clean));
            break;
        }
    }
    let described = match (heading, sentence) {
        (Some(heading), Some(sentence)) => format!("{}: {sentence}", heading.trim_end_matches('.')),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => String::new(),
    };
    shortened(&described)
}

fn clean(line: &str) -> String {
    let stripped: String = line.chars().filter(|next| !MARKUP.contains(next)).collect();
    let stripped = stripped.trim().trim_start_matches(['-', '+']).trim();
    stripped.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn first_sentence(text: &str) -> String {
    let end = text
        .char_indices()
        .find(|(at, next)| {
            matches!(next, '.' | '!' | '?')
                && text[at + next.len_utf8()..]
                    .chars()
                    .next()
                    .is_none_or(char::is_whitespace)
        })
        .map_or(text.len(), |(at, next)| at + next.len_utf8());
    text[..end].to_owned()
}

fn shortened(text: &str) -> String {
    if text.chars().count() <= MAX_DESCRIPTION {
        return text.to_owned();
    }
    let cut: String = text.chars().take(MAX_DESCRIPTION).collect();
    let kept = cut.rfind(' ').map_or(cut.as_str(), |space| &cut[..space]);
    format!("{}…", kept.trim_end_matches([',', ';', ':']))
}
