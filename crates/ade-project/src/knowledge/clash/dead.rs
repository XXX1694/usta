use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use super::super::source::{Loads, Owner, Sort};
use super::super::sources::Knowledge;
use super::{About, Clash, Ground, Spot};

const FOLDER: &str = ".claude/rules/";

pub fn dead(known: &Knowledge, ground: &Ground) -> Vec<Clash> {
    if ground.tree.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    for source in known.of(Sort::Rules) {
        let (Owner::Project, Loads::OnTouch(paths)) = (&source.owner, &source.loads) else {
            continue;
        };
        let Some(base) = source.name.find(FOLDER).map(|at| &source.name[..at]) else {
            continue;
        };
        let Some(fits) = every(paths) else {
            continue;
        };
        let mut files = ground
            .tree
            .iter()
            .filter_map(|file| file.strip_prefix(base));
        if let (false, Some(pattern)) = (files.any(|file| fits.is_match(file)), paths.first()) {
            let line = line_of(source.file.as_deref(), pattern);
            found.push(Clash {
                about: About::Dead {
                    pattern: pattern.clone(),
                },
                spots: vec![Spot::of(source, line, pattern)],
            });
        }
    }
    found
}

fn line_of(file: Option<&std::path::Path>, pattern: &str) -> usize {
    let text = file.and_then(|file| std::fs::read_to_string(file).ok());
    let text = text.unwrap_or_default();
    let at = text.lines().position(|line| line.contains(pattern));
    at.map_or(1, |at| at + 1)
}

fn every(paths: &[String]) -> Option<GlobSet> {
    let mut globs = GlobSetBuilder::new();
    for path in paths {
        let path = path.trim_start_matches("./").trim_end_matches('/');
        let whole = match path.strip_prefix('/') {
            Some(inside) => inside.to_owned(),
            None if path.contains('/') => path.to_owned(),
            None => format!("**/{path}"),
        };
        for pattern in [format!("{whole}/**"), whole] {
            let glob = GlobBuilder::new(&pattern)
                .literal_separator(true)
                .case_insensitive(true)
                .build();
            globs.add(glob.ok()?);
        }
    }
    globs.build().ok()
}
