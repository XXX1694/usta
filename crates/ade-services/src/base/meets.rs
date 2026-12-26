use std::path::Path;

use super::address::Address;
use super::env::Env;
use super::written::{Value, bases_in};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Met {
    pub name: String,
    pub is_here: bool,
}

pub fn bases_met_in(folder: &Path, env: &Env) -> Vec<Met> {
    let given = |variable: &str| {
        let (_, value) = env.iter().find(|(name, _)| name == variable)?;
        Address::read(value)
    };
    let mut met: Vec<Met> = bases_in(folder)
        .into_iter()
        .map(|(variable, value)| {
            let written = match value {
                Value::Address(address) => Some(address),
                Value::Built | Value::TwoAnswers | Value::InParts => None,
            };
            match given(&variable).or(written) {
                Some(address) => Met {
                    name: address.name,
                    is_here: address.is_here,
                },
                None => Met {
                    name: variable,
                    is_here: true,
                },
            }
        })
        .collect();
    met.sort_unstable();
    met.dedup();
    met
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_is_said_to_meet_the_base_it_is_given_and_what_is_not_known_by_its_variable() {
        let folder = tempfile::tempdir().unwrap();
        let env = "DATABASE_URL=postgres://app:s3cret@localhost/harbor_dev\n\
                   DIRECT_URL=postgres://app:s3cret@localhost/harbor_dev\n\
                   FAR=postgres://app@db.example.com/live\nBUILT=postgres://$WHO@localhost/x\n";
        std::fs::write(folder.path().join(".env"), env).unwrap();
        let met = |name: &str, is_here| Met {
            name: name.to_owned(),
            is_here,
        };
        let common = bases_met_in(folder.path(), &Env::new());
        let wanted = [
            met("BUILT", true),
            met("harbor_dev", true),
            met("live", false),
        ];
        assert_eq!(common, wanted);
        let own = "postgres://app:s3cret@localhost/harbor_dev_copy_3".to_owned();
        let given = ["DATABASE_URL", "DIRECT_URL"].map(|name| (name.to_owned(), own.clone()));
        let met_there = bases_met_in(folder.path(), &given.to_vec());
        assert!(met_there.contains(&met("harbor_dev_copy_3", true)));
        assert!(!met_there.contains(&met("harbor_dev", true)));
        assert!(!format!("{met_there:?}").contains("s3cret"));
    }
}
