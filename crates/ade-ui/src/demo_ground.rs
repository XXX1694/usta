use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::knowledge::{Places, memory};

const FOLDER: &str = "usta-demo";
const PROJECT: &str = "harbor";
const PERSON: &str = "person";
const TALK: &str = "talk.jsonl";
const ANSWER: &str = include_str!("demo_ground/talk.jsonl");
const FILES: [(&str, &str); 9] = [
    ("harbor/CLAUDE.md", include_str!("demo_ground/rules.md")),
    (
        "harbor/.claude/rules/split.md",
        include_str!("demo_ground/split.md"),
    ),
    (
        "harbor/.claude/agents/qa.md",
        include_str!("demo_ground/qa.md"),
    ),
    (
        "harbor/.claude/skills/release-notes/SKILL.md",
        include_str!("demo_ground/release-notes.md"),
    ),
    (
        "harbor/.ade/decisions/2026-12-18-one-cart-per-user.md",
        include_str!("demo_ground/one-cart.md"),
    ),
    (
        "harbor/.ade/decisions/2026-12-20-prices-in-cents.md",
        include_str!("demo_ground/cents.md"),
    ),
    ("harbor/lib/cart/cart.dart", "class Cart {}\n"),
    (
        "person/.claude/CLAUDE.md",
        include_str!("demo_ground/mine.md"),
    ),
    (TALK, ANSWER),
];
const NOTES: [(&str, &str); 3] = [
    ("MEMORY.md", include_str!("demo_ground/index.md")),
    ("tests-first.md", include_str!("demo_ground/tests-first.md")),
    ("maria.md", include_str!("demo_ground/maria.md")),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemoGround {
    pub root: PathBuf,
    pub person: PathBuf,
    pub talk: PathBuf,
}

impl DemoGround {
    pub fn in_folder(folder: &Path) -> Self {
        let folder = folder.join(FOLDER);
        Self {
            root: folder.join(PROJECT),
            person: folder.join(PERSON),
            talk: folder.join(TALK),
        }
    }

    pub fn stand(&self) {
        if let Err(error) = self.lay() {
            tracing::warn!(%error, "the files of the demo could not be written");
        }
    }

    fn lay(&self) -> io::Result<()> {
        let folder = self.root.parent().unwrap_or(&self.root);
        for (name, text) in FILES {
            write(&folder.join(name), text)?;
        }
        let places = Places::around(&self.root, &self.person, None);
        let notes = memory(&places).folder;
        for (name, text) in NOTES {
            write(&notes.join(name), text)?;
        }
        Ok(())
    }
}

fn write(file: &Path, text: &str) -> io::Result<()> {
    if file.exists() {
        return Ok(());
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, text)
}
