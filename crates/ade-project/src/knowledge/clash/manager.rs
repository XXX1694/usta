use super::text::Text;
use super::{About, Clash, Ground, Manager, Spot};

const ENOUGH: usize = 3;
const LOCKS: [(&str, Manager); 6] = [
    ("package-lock.json", Manager::Npm),
    ("npm-shrinkwrap.json", Manager::Npm),
    ("pnpm-lock.yaml", Manager::Pnpm),
    ("yarn.lock", Manager::Yarn),
    ("bun.lock", Manager::Bun),
    ("bun.lockb", Manager::Bun),
];
const OF_THE_REGISTRY: [&str; 12] = [
    "publish", "view", "login", "logout", "whoami", "pack", "version", "config", "info", "search",
    "org", "token",
];

impl Manager {
    pub fn name(self) -> &'static str {
        match self {
            Manager::Npm => "npm",
            Manager::Pnpm => "pnpm",
            Manager::Yarn => "yarn",
            Manager::Bun => "bun",
        }
    }

    fn of(command: &str) -> Option<Self> {
        let mut words = command.split_whitespace();
        let first = words.next()?;
        let then = words.next()?;
        let manager = [Manager::Npm, Manager::Pnpm, Manager::Yarn, Manager::Bun]
            .into_iter()
            .find(|manager| manager.name() == first)?;
        let is_of_the_project = !OF_THE_REGISTRY.contains(&then)
            && !then.starts_with('-')
            && !words.any(|word| word == "-g" || word == "--global");
        is_of_the_project.then_some(manager)
    }
}

pub fn manager(texts: &[&Text], ground: &Ground) -> Option<Clash> {
    let mut locks: Vec<Manager> = LOCKS
        .iter()
        .filter(|(name, _)| ground.places.root.join(name).is_file())
        .map(|(_, manager)| *manager)
        .collect();
    locks.dedup();
    let [used] = locks[..] else {
        return None;
    };
    let mut named: Vec<(Manager, Spot)> = Vec::new();
    for text in texts {
        for said in text.said() {
            for command in said.code() {
                if let Some(manager) = Manager::of(command) {
                    named.push((manager, Spot::of(text.source, said.number, said.text)));
                }
            }
        }
    }
    let (said, _) = named.first()?;
    let said = *said;
    let is_one = named.iter().all(|(manager, _)| *manager == said);
    if said == used || !is_one || named.len() < ENOUGH {
        return None;
    }
    let mut spots: Vec<Spot> = named.into_iter().map(|(_, spot)| spot).collect();
    spots.dedup();
    spots.truncate(2);
    Some(Clash {
        about: About::OtherManager { said, used },
        spots,
    })
}
