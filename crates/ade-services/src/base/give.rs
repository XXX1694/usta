use std::path::{Path, PathBuf};

use ade_core::{Base, Lack};

use super::env::{Known, closed, env_of};
use super::file;
use super::record::{Own, Record};
use super::server::{LARGEST, Server};
use super::{Given, Trouble};
use crate::docker::Docker;

#[derive(Clone, Copy, Debug)]
pub struct Work<'a> {
    pub holder: &'a str,
    pub after: Option<&'a str>,
    pub branch: Option<&'a str>,
}

pub struct Bases {
    root: PathBuf,
    docker: Option<Docker>,
    approved: Vec<Base>,
}

pub fn given_in(root: &Path, folder: &Path) -> Vec<String> {
    let records = Record::all_in(folder).into_iter();
    let own = records.filter(|(_, record)| record.root == root);
    let mut names: Vec<String> = own
        .flat_map(|(_, record)| record.bases.into_iter().chain(record.left))
        .filter(Own::is_on_a_server)
        .map(|own| own.name)
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

impl Bases {
    pub fn of(root: &Path, docker: Option<Docker>, approved: Vec<Base>) -> Self {
        Self {
            root: root.to_owned(),
            docker,
            approved,
        }
    }

    pub fn known_to(&self, copy: &Path) -> Given {
        let mut given = Given::default();
        let record = match Record::read(copy) {
            Ok(Some(record)) => record,
            Ok(None) => return given,
            Err(error) => {
                tracing::error!(%error, "which bases a worktree has cannot be read");
                return self.is_closed_to(copy);
            }
        };
        let bases = record.bases.iter().map(|own| &own.base);
        (given.env, given.troubles) = env_of(&self.root, copy, bases);
        given.tells(&record);
        given
    }

    pub fn leaves_as_it_is(&self, copy: &Path) -> Given {
        let has_any = Record::of(copy).is_some_and(|record| !record.bases.is_empty());
        if !has_any {
            return self.is_closed_to(copy);
        }
        let mut given = self.known_to(copy);
        given.troubles.push(Trouble::ListIsUnread);
        given
    }

    fn is_closed_to(&self, copy: &Path) -> Given {
        Given {
            env: closed(&self.root, copy),
            troubles: vec![Trouble::ListIsUnread],
            ..Given::default()
        }
    }

    pub fn gives(&self, copy: &Path, work: Work<'_>) -> Given {
        let known = Record::of(copy).unwrap_or_default();
        let is_the_same_work = known.is_of(work);
        let mut record = known.goes_on(&self.root, work, &self.approved, copy);
        let mut given = Given::default();
        if self.approved.is_empty() {
            self.takes_back(copy, record);
            return given;
        }
        (given.env, given.troubles) = env_of(&self.root, copy, self.approved.iter());
        for at in 0..record.bases.len() {
            let made = self.gives_one(copy, &mut record, at, is_the_same_work);
            given.troubles.extend(made.err());
        }
        if let Err(error) = record.writes(copy) {
            tracing::error!(%error, "what a worktree was given is not written down");
            let names: Vec<&str> = record.bases.iter().map(|own| own.name.as_str()).collect();
            if given.not_written().is_none() {
                given.troubles.push(Trouble::NotWritten {
                    name: names.join(", "),
                    why: error.kind(),
                });
            }
        }
        given.tells(&record);
        given
    }

    fn gives_one(
        &self,
        copy: &Path,
        record: &mut Record,
        at: usize,
        is_the_same_work: bool,
    ) -> Result<(), Trouble> {
        let own = record.bases[at].clone();
        let is_kept = own.is_made && is_the_same_work;
        if let Base::File { path } = &own.base {
            if is_kept && file::stands_by_itself(&copy.join(path)) {
                return Ok(());
            }
            if !own.is_ours() && file::is_somebody_elses(copy, path) {
                return Err(Trouble::WasThere { path: path.clone() });
            }
            self.copies_the_file(copy, path)?;
            record.bases[at].is_made = true;
            return Ok(());
        }
        let known = Known::of(&self.root);
        if !known.reads(&own.base) {
            return Ok(());
        }
        let server = self.finds(&self.root, &own)?;
        let look = server.looks()?;
        if look.stands && !own.is_ours() {
            return Err(Trouble::Strange { name: own.name });
        }
        if look.stands && is_kept {
            return Ok(());
        }
        if look.size > LARGEST {
            if look.stands {
                server.drops()?;
            }
            (record.bases[at].is_made, record.bases[at].is_begun) = (false, false);
            return Err(Trouble::IsTooBig {
                name: own.base.name().to_owned(),
                size: look.size,
                most: LARGEST,
            });
        }
        (record.bases[at].is_made, record.bases[at].is_begun) = (false, true);
        record.writes(copy).map_err(|error| Trouble::NotWritten {
            name: own.name.clone(),
            why: error.kind(),
        })?;
        server.makes(&known.user_of(&own.base))?;
        record.bases[at].is_made = true;
        Ok(())
    }

    fn copies_the_file(&self, copy: &Path, path: &str) -> Result<(), Trouble> {
        let copied = file::copies(&self.root.join(path), &copy.join(path));
        copied.map_err(|error| Trouble::Said {
            name: path.to_owned(),
            why: error.to_string(),
        })
    }

    fn finds<'a>(&'a self, root: &Path, own: &'a Own) -> Result<Server<'a>, Trouble> {
        let docker = self.docker.as_ref();
        let docker = docker.ok_or(Trouble::Docker(Lack::NoProgram))?;
        Server::finds(docker, root, own)
    }

    fn takes_back(&self, copy: &Path, record: Record) {
        let mut stays = Record {
            bases: Vec::new(),
            left: Vec::new(),
            ..record.clone()
        };
        let (is_there, own) = (copy.exists(), record.bases.into_iter().chain(record.left));
        for own in own.filter(Own::is_ours) {
            if !own.is_on_a_server() {
                stays.left.extend(is_there.then_some(own));
                continue;
            }
            let dropped = self
                .finds(&record.root, &own)
                .and_then(|server| server.drops());
            if dropped.is_err() {
                tracing::info!("the base of a worktree is dropped another time");
                stays.left.push(own);
            }
        }
        let kept = match stays.left.is_empty() {
            true => Record::forgets(copy),
            false => stays.writes(copy),
        };
        if let Err(error) = kept {
            tracing::warn!(%error, "what a worktree was given is not written down");
        }
    }

    pub fn takes_back_from_the_gone(&self, folder: &Path) {
        for (copy, record) in Record::all_in(folder) {
            if record.root == self.root && !copy.exists() {
                self.takes_back(&copy, record);
            }
        }
    }
}
