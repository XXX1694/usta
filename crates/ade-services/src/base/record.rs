use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_core::Base;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::give::Work;

const ENDING: &str = "base.json";
const LONGEST: usize = 63;
const MARK: &str = "_copy_";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Own {
    pub(crate) base: Base,
    pub(crate) name: String,
    pub(crate) is_made: bool,
    #[serde(default)]
    pub(crate) is_begun: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    pub(crate) root: PathBuf,
    pub(crate) branch: Option<String>,
    #[serde(default)]
    pub(crate) holders: Vec<String>,
    pub(crate) bases: Vec<Own>,
    #[serde(default)]
    pub(crate) left: Vec<Own>,
}

impl Own {
    pub(crate) fn is_ours(&self) -> bool {
        self.is_made || self.is_begun
    }

    pub(crate) fn is_on_a_server(&self) -> bool {
        self.is_ours() && matches!(self.base, Base::Server { .. })
    }

    fn is_of(&self, base: &Base) -> bool {
        match (&self.base, base) {
            (Base::File { path }, Base::File { path: other }) => path == other,
            (
                Base::Server {
                    engine,
                    service,
                    name,
                    ..
                },
                Base::Server {
                    engine: other_engine,
                    service: other_service,
                    name: other_name,
                    ..
                },
            ) => (engine, service, name) == (other_engine, other_service, other_name),
            _ => false,
        }
    }
}

fn file_of(copy: &Path) -> PathBuf {
    let mut name = copy.as_os_str().to_owned();
    name.push(".");
    name.push(ENDING);
    PathBuf::from(name)
}

impl Record {
    pub(crate) fn of(copy: &Path) -> Option<Self> {
        Self::read(copy).ok().flatten()
    }

    pub(crate) fn read(copy: &Path) -> io::Result<Option<Self>> {
        match fs::read_to_string(file_of(copy)) {
            Ok(text) => Ok(Some(serde_json::from_str(&text)?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn writes(&self, copy: &Path) -> io::Result<()> {
        let text = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        let (file, draft) = (file_of(copy), file_of(copy).with_extension("tmp"));
        ade_core::disk::create_own_file(&draft)?;
        fs::write(&draft, text)?;
        fs::rename(&draft, &file)
    }

    pub(crate) fn forgets(copy: &Path) -> io::Result<()> {
        match fs::remove_file(file_of(copy)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    pub(crate) fn is_of(&self, work: Work<'_>) -> bool {
        let is_known = |holder: &str| self.holders.iter().any(|known| known == holder);
        let is_the_same_branch = work.branch.is_some() && self.branch.as_deref() == work.branch;
        is_known(work.holder) || work.after.is_some_and(is_known) || is_the_same_branch
    }

    pub(crate) fn goes_on(
        self,
        root: &Path,
        work: Work<'_>,
        approved: &[Base],
        copy: &Path,
    ) -> Self {
        let is_the_same_work = self.is_of(work);
        let mut holders = match is_the_same_work {
            true => self.holders,
            false => Vec::new(),
        };
        if !holders.iter().any(|known| known == work.holder) {
            holders.push(work.holder.to_owned());
        }
        let known = || self.bases.iter().chain(&self.left);
        let bases = approved.iter().map(|base| {
            let before = known().find(|own| own.is_of(base));
            Own {
                base: base.clone(),
                name: own_name(base, copy),
                is_made: before.is_some_and(|own| own.is_made),
                is_begun: before.is_some_and(|own| own.is_begun),
            }
        });
        let is_approved = |own: &&Own| approved.iter().any(|base| own.is_of(base));
        let is_remembered = |own: &&Own| own.is_on_a_server() || is_the_same_work && own.is_ours();
        let left = known().filter(|own| is_remembered(own) && !is_approved(own));
        Self {
            root: root.to_owned(),
            branch: work.branch.map(str::to_owned),
            holders,
            bases: bases.collect(),
            left: left.cloned().collect(),
        }
    }

    pub(crate) fn all_in(folder: &Path) -> Vec<(PathBuf, Self)> {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        let copies = entries.filter_map(|entry| {
            let path = entry.path().to_string_lossy().into_owned();
            let copy = path.strip_suffix(ENDING)?.strip_suffix('.')?;
            Some(PathBuf::from(copy))
        });
        copies
            .filter_map(|copy| Self::of(&copy).map(|record| (copy, record)))
            .collect()
    }
}

fn own_name(base: &Base, copy: &Path) -> String {
    let Base::Server { name, .. } = base else {
        return base.name().to_owned();
    };
    named_after(name, copy)
}

pub(crate) fn named_after(name: &str, copy: &Path) -> String {
    let folder = copy.file_name().unwrap_or_default().to_string_lossy();
    let digits = folder.trim_start_matches(|sign: char| !sign.is_ascii_digit());
    let is_a_number = !digits.is_empty() && digits.chars().all(|sign| sign.is_ascii_digit());
    let mark = match is_a_number {
        true => digits.to_owned(),
        false => {
            let print = Sha256::digest(copy.as_os_str().as_encoded_bytes());
            print.iter().take(3).map(|it| format!("{it:02x}")).collect()
        }
    };
    let end = format!("{MARK}{mark}");
    let begin: String = name.chars().take(LONGEST - end.len()).collect();
    begin + &end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_of_a_copy_is_named_after_both() {
        let name = |base: &str, copy: &str| named_after(base, Path::new(copy));
        assert_eq!(name("harbor_dev", "/w/harbor/slot-3"), "harbor_dev_copy_3");
        assert_eq!(name("harbor_dev", "/w/harbor/3"), "harbor_dev_copy_3");
        let long = name(&"a".repeat(80), "/w/slot-12");
        assert_eq!((long.len(), long.ends_with("_copy_12")), (63, true));
        let (one, two) = (name("harbor", "/w/one"), name("harbor", "/w/two"));
        assert_ne!(one, two);
        assert!(one.starts_with("harbor_copy_"), "{one}");
    }

    fn server(name: &str) -> Base {
        Base::Server {
            engine: ade_core::Engine::Postgres,
            service: "db".to_owned(),
            name: name.to_owned(),
            variables: Vec::new(),
        }
    }

    fn work<'a>(holder: &'a str, after: Option<&'a str>, branch: Option<&'a str>) -> Work<'a> {
        Work {
            holder,
            after,
            branch,
        }
    }

    #[test]
    fn the_same_work_is_known_by_its_session_and_not_only_by_its_branch() {
        let copy = Path::new("/w/slot-1");
        let begins = work("one", None, Some("task/one"));
        let first = Record::default().goes_on(copy, begins, &[], copy);
        let is_same = |holder, after, branch| first.is_of(work(holder, after, branch));
        assert!(is_same("one", None, Some("fix/x")), "it changed its branch");
        assert!(is_same("one", None, None), "it stands on no branch");
        assert!(
            is_same("two", Some("one"), Some("fix/x")),
            "a task after it"
        );
        assert!(is_same("two", None, Some("task/one")), "the same branch");
        assert!(!is_same("two", None, Some("task/two")));
        assert!(!is_same("two", None, None));
        let second = work("two", Some("one"), Some("fix/x"));
        let second = first.goes_on(copy, second, &[], copy);
        assert!(
            second.is_of(work("one", None, None)),
            "the first comes back"
        );
    }

    #[test]
    fn a_base_that_is_no_longer_asked_for_is_not_forgotten() {
        let copy = Path::new("/w/slot-1");
        let begins = work("one", None, None);
        let both = [server("harbor"), server("ledger")];
        let mut record = Record::default().goes_on(copy, begins, &both, copy);
        record.bases[0].is_made = true;
        record.bases[1].is_begun = true;
        let one = record.goes_on(copy, begins, &both[..1], copy);
        assert_eq!((one.bases.len(), one.left.len()), (1, 1));
        assert_eq!(one.left[0].name, "ledger_copy_1");
        let again = one.goes_on(copy, begins, &both, copy);
        assert!(again.bases[0].is_made && again.bases[1].is_begun);
        assert!(again.left.is_empty());
    }

    #[test]
    fn a_record_outlives_its_copy_and_is_found_then() {
        let folder = tempfile::tempdir().unwrap();
        let copy = folder.path().join("slot-1");
        fs::create_dir(&copy).unwrap();
        let record = Record {
            root: folder.path().to_owned(),
            branch: Some("task/one".to_owned()),
            holders: vec!["one".to_owned()],
            bases: vec![Own {
                base: Base::File {
                    path: "dev.db".to_owned(),
                },
                name: "dev.db".to_owned(),
                is_made: true,
                is_begun: false,
            }],
            left: Vec::new(),
        };
        record.writes(&copy).unwrap();
        assert_eq!(Record::of(&copy), Some(record.clone()));
        fs::remove_dir(&copy).unwrap();
        assert_eq!(Record::all_in(folder.path()), [(copy.clone(), record)]);
        Record::forgets(&copy).unwrap();
        assert_eq!(Record::of(&copy), None);
    }
}
