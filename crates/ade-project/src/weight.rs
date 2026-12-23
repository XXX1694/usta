use std::fs;
use std::path::{Path, PathBuf};

use crate::error::ProjectError;
use crate::kit::Kit;

const LETTERS_IN_A_TOKEN: usize = 4;
const RULES: [&str; 4] = [
    "CLAUDE.md",
    "CLAUDE.local.md",
    ".claude/CLAUDE.md",
    "AGENTS.md",
];
const RULE_FOLDER: &str = ".claude/rules";
const DEEPEST: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoadedBy {
    Usta,
    Rules,
    Agents,
    Skills,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextPart {
    pub by: LoadedBy,
    pub name: String,
    pub file: Option<PathBuf>,
    pub tokens: usize,
}

fn tokens(text: &str) -> usize {
    text.chars().count().div_ceil(LETTERS_IN_A_TOKEN)
}

pub fn context_parts(root: &Path, said_by_usta: &[(&str, &str)]) -> Vec<ContextPart> {
    let mut parts: Vec<ContextPart> = said_by_usta
        .iter()
        .map(|(name, text)| ContextPart {
            by: LoadedBy::Usta,
            name: (*name).to_owned(),
            file: None,
            tokens: tokens(text),
        })
        .collect();
    let mut rules: Vec<PathBuf> = RULES.iter().map(|name| root.join(name)).collect();
    markdown_in(&root.join(RULE_FOLDER), 0, &mut rules);
    for file in rules {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        if is_for_some_files_only(&text) {
            continue;
        }
        let name = file.strip_prefix(root).unwrap_or(&file);
        parts.push(ContextPart {
            by: LoadedBy::Rules,
            name: name.to_string_lossy().into_owned(),
            tokens: tokens(&text),
            file: Some(file),
        });
    }
    parts.extend(kit_parts(root).unwrap_or_default());
    parts.sort_by_key(|part| std::cmp::Reverse(part.tokens));
    parts
}

fn is_for_some_files_only(text: &str) -> bool {
    text.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"))
        .is_some_and(|(head, _)| head.lines().any(|line| line.starts_with("paths:")))
}

fn markdown_in(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .collect();
    entries.sort_unstable();
    for path in entries {
        if path.is_dir() && depth < DEEPEST {
            markdown_in(&path, depth + 1, found);
        } else if path.extension().is_some_and(|kind| kind == "md") {
            found.push(path);
        }
    }
}

fn kit_parts(root: &Path) -> Result<Vec<ContextPart>, ProjectError> {
    use crate::kit::KitKind;

    let kit = Kit::of_project(root);
    let items = kit.list()?;
    Ok(items
        .into_iter()
        .map(|item| ContextPart {
            by: match item.kind {
                KitKind::Agent => LoadedBy::Agents,
                KitKind::Skill => LoadedBy::Skills,
            },
            tokens: tokens(&item.name) + tokens(&item.description),
            file: kit.path(item.kind, &item.name).ok(),
            name: item.name,
        })
        .collect())
}
