use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::imports::{imports, leads_to};
use super::page::{Opened, Page, markdown_in, open};
use super::places::{Places, real};
use super::settings::{Excludes, Instructions, Settings, State};
use super::source::{Included, Loads, NotLoaded, Owner, Sort, Source};
use super::weight::tokens;

const CLAUDE: &str = "CLAUDE.md";
const CLAUDE_INSIDE: &str = ".claude/CLAUDE.md";
const CLAUDE_LOCAL: &str = "CLAUDE.local.md";
const AGENTS: [&str; 2] = ["AGENTS.md", ".claude/AGENTS.md"];
const FOLDER: &str = "rules";
const FOLDER_INSIDE: &str = ".claude/rules";
const DEEPEST_FOLDER: usize = 6;
const MOST_STEPS: usize = 4;
const TOLD_BY_THE_ORGANIZATION: &str = "claudeMd";

struct Reading<'a> {
    places: &'a Places,
    excludes: Excludes,
    lets_outside: bool,
    met: HashSet<PathBuf>,
    found: Vec<Source>,
}

pub fn rules(places: &Places, settings: &Settings, state: &State, tree: &[String]) -> Vec<Source> {
    let mut reading = Reading {
        places,
        excludes: settings.excludes(),
        lets_outside: state.lets_files_from_outside(),
        met: HashSet::new(),
        found: Vec::new(),
    };
    reading.of_the_organization(settings);
    let instructions = settings.instructions();
    if instructions != Instructions::ManagedOnly {
        reading.file(&places.config.join(CLAUDE), &Owner::Mine);
        reading.folder(&places.config.join(FOLDER), &Owner::Mine);
        reading.on_the_way(reads_agents(places, instructions));
    }
    reading.below(tree);
    reading.found
}

fn reads_agents(places: &Places, instructions: Instructions) -> bool {
    match instructions {
        Instructions::ClaudeAndAgents => true,
        Instructions::ClaudeOnly | Instructions::ManagedOnly => false,
        Instructions::ClaudeOrAgents => {
            let mine = places.config.join(CLAUDE);
            !places
                .all_the_way_down()
                .iter()
                .flat_map(|folder| {
                    [CLAUDE, CLAUDE_INSIDE, CLAUDE_LOCAL].map(|name| folder.join(name))
                })
                .any(|file| file != mine && file.is_file())
        }
    }
}

impl Reading<'_> {
    fn of_the_organization(&mut self, settings: &Settings) {
        let folder = &self.places.organization;
        self.file(&folder.join(CLAUDE), &Owner::Organization);
        self.folder(&folder.join(FOLDER_INSIDE), &Owner::Organization);
        for layer in &settings.layers {
            let told = layer
                .said
                .get(TOLD_BY_THE_ORGANIZATION)
                .and_then(Value::as_str);
            if let (Owner::Organization, Some(told)) = (&layer.owner, told) {
                self.found.push(Source {
                    about: told.to_owned(),
                    tokens: Some(tokens(told)),
                    lines: told.lines().count(),
                    letters: told.chars().count(),
                    ..Source::new(
                        Sort::Rules,
                        Owner::Organization,
                        TOLD_BY_THE_ORGANIZATION,
                        Loads::AtStart,
                    )
                });
            }
        }
    }

    fn on_the_way(&mut self, reads_agents: bool) {
        for folder in self.places.all_the_way_down() {
            if !self.places.is_a_second_copy(&folder) {
                self.file(&folder.join(CLAUDE), &Owner::Project);
                self.file(&folder.join(CLAUDE_INSIDE), &Owner::Project);
                if reads_agents {
                    for name in AGENTS {
                        self.file(&folder.join(name), &Owner::Project);
                    }
                }
                self.folder(&folder.join(FOLDER_INSIDE), &Owner::Project);
            }
            self.file(&folder.join(CLAUDE_LOCAL), &Owner::MineHere);
        }
    }

    fn below(&mut self, tree: &[String]) {
        for name in tree {
            let Some((folder, owner)) = kept_below(name) else {
                continue;
            };
            let file = self.places.root.join(name);
            if self
                .places
                .folder
                .starts_with(self.places.root.join(folder))
            {
                continue;
            }
            self.on_touch(&file, &owner, vec![format!("{folder}/**")]);
        }
    }

    fn folder(&mut self, folder: &Path, owner: &Owner) {
        for file in markdown_in(folder, DEEPEST_FOLDER) {
            let paths = match open(&file) {
                Opened::Page(page) => page.paths(),
                _ => Vec::new(),
            };
            if paths.is_empty() {
                self.file(&file, owner);
            } else {
                self.on_touch(&file, owner, paths);
            }
        }
    }

    fn on_touch(&mut self, file: &Path, owner: &Owner, paths: Vec<String>) {
        if let Some(page) = self.page(file, owner, None) {
            let name = self.places.name_of(file);
            self.found
                .push(page.source(Sort::Rules, owner.clone(), name, Loads::OnTouch(paths)));
        }
    }

    fn file(&mut self, file: &Path, owner: &Owner) {
        self.with_its_own(file, owner, None, 0);
    }

    fn with_its_own(
        &mut self,
        file: &Path,
        owner: &Owner,
        included: Option<Included>,
        steps: usize,
    ) {
        let Some(page) = self.page(file, owner, included.clone()) else {
            return;
        };
        let name = self.places.name_of(file);
        self.found.push(Source {
            included,
            ..page.source(Sort::Rules, owner.clone(), name, Loads::AtStart)
        });
        for import in imports(&page.text) {
            let target = leads_to(&import.path, &real(file), &self.places.home);
            let included = Included {
                by: file.to_path_buf(),
                line: import.line,
            };
            if steps < MOST_STEPS {
                self.with_its_own(&target, owner, Some(included), steps + 1);
            } else if target.is_file() && self.met.insert(real(&target)) {
                self.refused(&target, owner, Some(included), NotLoaded::TooDeep);
            }
        }
    }

    fn page(&mut self, file: &Path, owner: &Owner, included: Option<Included>) -> Option<Page> {
        let target = real(file);
        if !file.is_file() || !self.met.insert(target.clone()) {
            return None;
        }
        let is_shared = matches!(owner, Owner::Project | Owner::MineHere);
        let refused = if *owner != Owner::Organization && self.excludes.covers(file) {
            NotLoaded::Excluded
        } else if is_shared && self.waits_for_approval(file, &target, included.is_some()) {
            NotLoaded::WaitsForApproval
        } else {
            match open(file) {
                Opened::Page(page) => return Some(page),
                Opened::Not(why) => why,
                Opened::Gone => return None,
            }
        };
        self.refused(file, owner, included, refused);
        None
    }

    fn waits_for_approval(&self, file: &Path, target: &Path, is_included: bool) -> bool {
        let home = match is_included {
            true => &self.places.folder,
            false => &self.places.root,
        };
        let is_brought = is_included || target != file;
        is_brought && !self.lets_outside && !target.starts_with(home)
    }

    fn refused(&mut self, file: &Path, owner: &Owner, included: Option<Included>, why: NotLoaded) {
        self.found.push(Source {
            file: Some(file.to_path_buf()),
            included,
            ..Source::new(
                Sort::Rules,
                owner.clone(),
                self.places.name_of(file),
                Loads::Not(why),
            )
        });
    }
}

fn kept_below(name: &str) -> Option<(&str, Owner)> {
    let below = |file: &str| name.strip_suffix(file)?.strip_suffix('/');
    if let Some(folder) = below(CLAUDE_LOCAL) {
        return Some((folder, Owner::MineHere));
    }
    let nested = || {
        let (folder, file) = name.split_once("/.claude/rules/")?;
        file.ends_with(".md").then_some(folder)
    };
    below(CLAUDE_INSIDE)
        .or_else(|| below(CLAUDE).filter(|folder| !folder.ends_with(".claude")))
        .or_else(nested)
        .filter(|folder| !folder.starts_with(".claude"))
        .map(|folder| (folder, Owner::Project))
}
