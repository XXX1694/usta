use std::collections::BTreeMap;
use std::path::Path;

use ade_core::Base;

use super::Trouble;
use super::address::Address;
use super::record::{Record, named_after};
use super::written::{Value, bases_in, that_name};

pub type Env = Vec<(String, String)>;

#[derive(Debug, thiserror::Error)]
#[error("which database this worktree has cannot be read: {0}")]
pub struct NotKnown(#[from] pub(super) std::io::Error);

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

    pub(super) fn user_of(&self, base: &Base) -> String {
        let Base::Server { variables, .. } = base else {
            return String::new();
        };
        let mut own = variables.iter().filter_map(|it| self.addresses.get(it));
        own.find_map(|address| address.user.clone())
            .unwrap_or_default()
    }
}

pub(super) fn env_of<'a>(
    root: &Path,
    copy: &Path,
    bases: impl Iterator<Item = &'a Base>,
) -> (Env, Vec<Trouble>) {
    let known = Known::of(root);
    let (mut env, mut troubles) = (Env::new(), Vec::new());
    for base in bases {
        match base {
            Base::File { path } => {
                let (from, to) = (root.join(path), copy.join(path));
                let (from, to) = (from.to_string_lossy(), to.to_string_lossy());
                for (name, value) in that_name(root, &from) {
                    env.push((name, value.replace(&*from, &to)));
                }
            }
            Base::Server {
                name, variables, ..
            } => {
                for variable in variables {
                    let is_another = || Trouble::IsAnother {
                        variable: variable.clone(),
                    };
                    let Some(address) = known.addresses.get(variable) else {
                        troubles.push(is_another());
                        continue;
                    };
                    if address.name != *name {
                        troubles.push(is_another());
                    }
                    let own = named_after(&address.name, copy);
                    env.push((variable.clone(), address.named(&own)));
                }
            }
        }
    }
    (env, troubles)
}

pub fn env_of_a_copy(copy: &Path) -> Result<Env, NotKnown> {
    let Some(record) = Record::read(copy)? else {
        return Ok(Env::new());
    };
    let bases = record.bases.iter().map(|own| &own.base);
    Ok(env_of(&record.root, copy, bases).0)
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
            bases: vec![Own {
                base,
                name: "harbor_dev_copy_3".to_owned(),
                is_made: true,
            }],
        };
        record.writes(&copy).unwrap();
        let own = "postgres://app:x@localhost/harbor_dev_copy_3";
        let told = env_of_a_copy(&copy).unwrap();
        assert_eq!(told, [("DATABASE_URL".to_owned(), own.to_owned())]);
        fs::write(folder.path().join("slot-3.base.json"), "{ half").unwrap();
        assert!(env_of_a_copy(&copy).is_err(), "it is not said to have none");
        assert_eq!(bases_named_in(&root), ["harbor_dev", "harbor_test"]);
    }
}
