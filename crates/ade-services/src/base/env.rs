use std::collections::BTreeMap;
use std::path::Path;

use ade_core::{Base, Engine};

use super::address::Address;
use super::record::{Record, named_after};
use super::written::{Value, bases_in, that_name};
use super::{Trouble, file};

pub type Env = Vec<(String, String)>;

const NOWHERE: &str = "no-database-of-its-own.invalid";

#[derive(Debug, thiserror::Error)]
pub enum NotKnown {
    #[error("which database this worktree has cannot be read: {0}")]
    Record(#[from] std::io::Error),
    #[error("the address in {0} cannot be read")]
    Variable(String),
}

fn nowhere(engine: Engine) -> String {
    let scheme = match engine {
        Engine::Postgres => "postgres",
        Engine::Mysql => "mysql",
    };
    format!("{scheme}://{NOWHERE}/none")
}

pub(super) fn leads_nowhere(address: &str) -> bool {
    address.contains(NOWHERE)
}

pub(super) struct Known {
    addresses: BTreeMap<String, Address>,
}

impl Known {
    pub(super) fn of(root: &Path) -> Self {
        let read = bases_in(root).into_iter();
        let addresses = read.filter_map(|(name, value)| match value {
            Value::Address(address) => Some((name, address)),
            Value::Built | Value::TwoAnswers | Value::InParts => None,
        });
        Self {
            addresses: addresses.collect(),
        }
    }

    pub(super) fn reads(&self, base: &Base) -> bool {
        let Base::Server { variables, .. } = base else {
            return true;
        };
        let mut own = variables.iter();
        own.any(|variable| self.addresses.contains_key(variable))
    }

    pub(super) fn user_of(&self, base: &Base) -> String {
        let Base::Server { variables, .. } = base else {
            return String::new();
        };
        let mut own = variables.iter().filter_map(|it| self.addresses.get(it));
        own.find_map(|address| address.user.clone())
            .unwrap_or_default()
    }
}

fn of_a_file(root: &Path, copy: &Path, path: &str) -> Env {
    let (from, to) = (root.join(path), copy.join(path));
    let (from, to) = (from.to_string_lossy(), to.to_string_lossy());
    let own = that_name(root, &from).into_iter();
    own.map(|(name, value)| (name, value.replace(&*from, &to)))
        .collect()
}

pub(super) fn env_of<'a>(
    root: &Path,
    copy: &Path,
    bases: impl Iterator<Item = &'a Base>,
) -> (Env, Vec<Trouble>) {
    let known = Known::of(root);
    let (mut env, mut troubles) = (Env::new(), Vec::new());
    for base in bases {
        let (engine, name, variables) = match base {
            Base::File { path } => {
                env.extend(of_a_file(root, copy, path));
                continue;
            }
            Base::Server {
                engine,
                name,
                variables,
                ..
            } => (*engine, name, variables),
        };
        for variable in variables.iter().cloned() {
            let Some(address) = known.addresses.get(&variable) else {
                env.push((variable.clone(), nowhere(engine)));
                troubles.push(Trouble::IsUnread { variable });
                continue;
            };
            let own = named_after(&address.name, copy);
            env.push((variable.clone(), address.named(&own)));
            if address.name != *name {
                troubles.push(Trouble::IsAnother { variable });
            }
        }
    }
    (env, troubles)
}

pub(super) fn closed(root: &Path, copy: &Path) -> Env {
    let files = file::files_in(root);
    let files = files.iter().flat_map(|path| of_a_file(root, copy, path));
    let written = bases_in(root).into_iter();
    let servers = written.filter_map(|(name, value)| match value {
        Value::Address(address) if address.is_here => Some((name, nowhere(address.engine))),
        Value::Built | Value::TwoAnswers => Some((name, nowhere(Engine::Postgres))),
        Value::Address(_) | Value::InParts => None,
    });
    files.chain(servers).collect()
}

pub fn env_of_a_copy(copy: &Path) -> Result<Env, NotKnown> {
    let Some(record) = Record::read(copy)? else {
        return Ok(Env::new());
    };
    let bases = record.bases.iter().map(|own| &own.base);
    let (env, troubles) = env_of(&record.root, copy, bases);
    let unread = troubles.into_iter().find_map(|trouble| match trouble {
        Trouble::IsUnread { variable } => Some(variable),
        _ => None,
    });
    match unread {
        Some(variable) => Err(NotKnown::Variable(variable)),
        None => Ok(env),
    }
}

pub fn bases_named_in(root: &Path) -> Vec<String> {
    let known = Known::of(root).addresses.into_values();
    let mut names: Vec<String> = known
        .filter(|address| address.is_here)
        .map(|address| address.name)
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::record::Own;
    use super::*;

    const ENV: &str = "DATABASE_URL=postgres://app:x@localhost/harbor_dev\n\
        TEST_URL=postgres://app:x@localhost/harbor_test\nFAR=postgres://app@db.example.com/far\n";

    #[test]
    fn a_copy_tells_the_addresses_it_was_given_and_the_project_folder_none() {
        let folder = tempfile::tempdir().unwrap();
        let (root, copy) = (folder.path().join("harbor"), folder.path().join("slot-3"));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(".env"), ENV).unwrap();
        assert!(env_of_a_copy(&root).unwrap().is_empty());
        assert!(env_of_a_copy(&copy).unwrap().is_empty(), "it has none");
        let base = Base::Server {
            engine: ade_core::Engine::Postgres,
            service: "db".to_owned(),
            name: "harbor_dev".to_owned(),
            variables: vec!["DATABASE_URL".to_owned()],
        };
        let record = Record {
            root: root.clone(),
            branch: None,
            holders: Vec::new(),
            left: Vec::new(),
            bases: vec![Own {
                base,
                name: "harbor_dev_copy_3".to_owned(),
                is_made: true,
                is_begun: false,
            }],
        };
        record.writes(&copy).unwrap();
        let own = "postgres://app:x@localhost/harbor_dev_copy_3";
        let told = env_of_a_copy(&copy).unwrap();
        assert_eq!(told, [("DATABASE_URL".to_owned(), own.to_owned())]);
        assert_eq!(bases_named_in(&root), ["harbor_dev", "harbor_test"]);
        fs::write(root.join(".env.local"), "DATABASE_URL=postgres://$WHO/x\n").unwrap();
        let told = env_of_a_copy(&copy).unwrap_err().to_string();
        assert!(told.contains("DATABASE_URL"), "{told}");
        fs::write(folder.path().join("slot-3.base.json"), "{ half").unwrap();
        assert!(env_of_a_copy(&copy).is_err(), "it is not said to have none");
    }
}
