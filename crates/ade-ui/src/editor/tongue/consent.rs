use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Home;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consent {
    #[serde(default)]
    allowed: BTreeSet<PathBuf>,
    #[serde(default)]
    refused: BTreeSet<PathBuf>,
    #[serde(default)]
    quiet: BTreeSet<(PathBuf, String)>,
}

impl Consent {
    pub fn is_allowed(&self, project: &Path) -> bool {
        self.allowed.contains(project)
    }

    pub fn is_refused(&self, project: &Path) -> bool {
        self.refused.contains(project)
    }

    pub fn allows(&mut self, project: &Path) {
        self.refused.remove(project);
        self.allowed.insert(project.to_owned());
    }

    pub fn refuses(&mut self, project: &Path) {
        self.allowed.remove(project);
        self.refused.insert(project.to_owned());
    }

    pub(super) fn is_quiet(&self, home: &Home) -> bool {
        let known = (home.project.clone(), home.program.to_owned());
        self.quiet.contains(&known)
    }

    pub(super) fn keeps_quiet(&mut self, home: &Home) {
        let known = (home.project.clone(), home.program.to_owned());
        self.quiet.insert(known);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_is_for_one_project_and_the_last_one_counts() {
        let (shop, trip) = (Path::new("/work/shop"), Path::new("/work/trip"));
        let mut consent = Consent::default();
        consent.allows(shop);
        assert!(consent.is_allowed(shop) && !consent.is_allowed(trip));
        consent.refuses(shop);
        assert!(consent.is_refused(shop) && !consent.is_allowed(shop));
        let told = serde_json::to_string(&consent).unwrap();
        assert_eq!(serde_json::from_str::<Consent>(&told).unwrap(), consent);
        assert_eq!(
            serde_json::from_str::<Consent>("{}").unwrap(),
            Consent::default()
        );
    }
}
