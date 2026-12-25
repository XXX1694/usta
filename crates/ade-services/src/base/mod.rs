mod address;
mod file;
mod record;
mod server;
mod written;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ade_core::{Base, Lack};

use self::address::Address;
use self::record::{Own, Record, named_after, own_name};
use self::server::{Verb, Wish, asks};
use self::written::{Value, bases_in, that_name};
use crate::docker::Docker;
use crate::place::compose_file;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsure {
    IsElsewhere { variable: String },
    IsNobodys { variable: String, port: u16 },
    IsBuilt { variable: String },
    HasTwoAnswers { variable: String },
    ComposeUnread { variable: String },
    IsInParts { variable: String },
}

impl Unsure {
    pub fn variable(&self) -> &str {
        match self {
            Unsure::IsElsewhere { variable }
            | Unsure::IsNobodys { variable, .. }
            | Unsure::IsBuilt { variable }
            | Unsure::HasTwoAnswers { variable }
            | Unsure::ComposeUnread { variable }
            | Unsure::IsInParts { variable } => variable,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub bases: Vec<Base>,
    pub unsure: Vec<Unsure>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    Docker(Lack),
    ServiceSleeps { service: String },
    Strange { name: String },
    IsAnother { variable: String },
    Said { name: String, why: String },
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Given {
    pub env: Vec<(String, String)>,
    pub names: Vec<String>,
    pub files: Vec<String>,
    pub troubles: Vec<Trouble>,
}

impl std::fmt::Debug for Given {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let variables: Vec<&str> = self.env.iter().map(|(name, _)| name.as_str()).collect();
        formatter
            .debug_struct(stringify!(Given))
            .field("variables", &variables)
            .field("names", &self.names)
            .field("files", &self.files)
            .field("troubles", &self.troubles)
            .finish()
    }
}

fn service_at(ports: &[(String, u16)], port: u16) -> Option<String> {
    let mut own = ports.iter().filter(|(_, published)| *published == port);
    own.next().map(|(service, _)| service.clone())
}

fn published_in(root: &Path, docker: Option<&Docker>) -> Option<Vec<(String, u16)>> {
    if compose_file(root).is_none() {
        return Some(Vec::new());
    }
    let blueprint = docker?.blueprint(root).ok()?.ok()?;
    let plans = blueprint.plans.into_iter();
    let ports = plans.flat_map(|plan| {
        let own = plan.ports.into_iter();
        own.map(move |port| (plan.name.clone(), port.published))
    });
    Some(ports.collect())
}

fn takes(bases: &mut Vec<Base>, address: &Address, service: String, variable: String) {
    let known = bases.iter_mut().find_map(|base| match base {
        Base::Server {
            engine,
            service: known,
            name,
            variables,
        } if (*engine, &*known, &*name) == (address.engine, &service, &address.name) => {
            Some(variables)
        }
        _ => None,
    });
    match known {
        Some(variables) => variables.push(variable),
        None => bases.push(Base::Server {
            engine: address.engine,
            service,
            name: address.name.clone(),
            variables: vec![variable],
        }),
    }
}

impl Found {
    pub fn in_the_project(
        root: &Path,
        docker: Option<&Docker>,
        may_be_copied: impl Fn(&[String]) -> Vec<String>,
    ) -> Self {
        let files = may_be_copied(&file::files_in(root));
        let files = files.into_iter().map(|path| Base::File { path });
        let mut found = Self {
            bases: files.collect(),
            unsure: Vec::new(),
        };
        let written = bases_in(root);
        let is_here = |value: &Value| matches!(value, Value::Address(at) if at.is_here);
        let asks_docker = written.values().any(is_here);
        let ports = asks_docker.then(|| published_in(root, docker)).flatten();
        for (variable, value) in written {
            let address = match value {
                Value::Address(address) => address,
                Value::Built => {
                    found.unsure.push(Unsure::IsBuilt { variable });
                    continue;
                }
                Value::TwoAnswers => {
                    found.unsure.push(Unsure::HasTwoAnswers { variable });
                    continue;
                }
                Value::InParts => {
                    found.unsure.push(Unsure::IsInParts { variable });
                    continue;
                }
            };
            if !address.is_here {
                found.unsure.push(Unsure::IsElsewhere { variable });
                continue;
            }
            let Some(ports) = &ports else {
                found.unsure.push(Unsure::ComposeUnread { variable });
                continue;
            };
            let port = address.port;
            match service_at(ports, port) {
                Some(service) => takes(&mut found.bases, &address, service, variable),
                None => found.unsure.push(Unsure::IsNobodys { variable, port }),
            }
        }
        found
    }

    pub fn is_empty(&self) -> bool {
        self.bases.is_empty() && self.unsure.is_empty()
    }
}

pub struct Bases {
    root: PathBuf,
    docker: Option<Docker>,
    approved: Vec<Base>,
}

struct Known {
    addresses: BTreeMap<String, Address>,
}

impl Known {
    fn of(root: &Path) -> Self {
        let read = bases_in(root).into_iter();
        let addresses = read.filter_map(|(name, value)| match value {
            Value::Address(address) => Some((name, address)),
            Value::Built | Value::TwoAnswers | Value::InParts => None,
        });
        Self {
            addresses: addresses.collect(),
        }
    }

    fn user_of(&self, base: &Base) -> String {
        let Base::Server { variables, .. } = base else {
            return String::new();
        };
        let mut own = variables.iter().filter_map(|it| self.addresses.get(it));
        own.find_map(|address| address.user.clone())
            .unwrap_or_default()
    }
}

impl Bases {
    pub fn of(root: &Path, docker: Option<Docker>, approved: Vec<Base>) -> Self {
        Self {
            root: root.to_owned(),
            docker,
            approved,
        }
    }

    fn env_of(&self, copy: &Path, troubles: &mut Vec<Trouble>) -> Vec<(String, String)> {
        let known = Known::of(&self.root);
        let mut env = Vec::new();
        for base in &self.approved {
            match base {
                Base::File { path } => {
                    let (from, to) = (self.root.join(path), copy.join(path));
                    let (from, to) = (from.to_string_lossy(), to.to_string_lossy());
                    for (name, value) in that_name(&self.root, &from) {
                        env.push((name, value.replace(&*from, &to)));
                    }
                }
                Base::Server {
                    name, variables, ..
                } => {
                    for variable in variables {
                        let Some(address) = known.addresses.get(variable) else {
                            troubles.push(Trouble::IsAnother {
                                variable: variable.clone(),
                            });
                            continue;
                        };
                        if address.name != *name {
                            troubles.push(Trouble::IsAnother {
                                variable: variable.clone(),
                            });
                        }
                        let own = named_after(&address.name, copy);
                        env.push((variable.clone(), address.named(&own)));
                    }
                }
            }
        }
        env
    }

    pub fn known_to(&self, copy: &Path) -> Given {
        let mut given = Given::default();
        let Some(record) = Record::of(copy) else {
            return given;
        };
        given.env = self.env_of(copy, &mut given.troubles);
        given.tells(&record);
        given
    }

    pub fn gives(&self, copy: &Path, branch: Option<&str>) -> Given {
        let known = Record::of(copy);
        let mut given = Given::default();
        if self.approved.is_empty() {
            if let Some(known) = known {
                self.takes_back(copy, &known);
            }
            return given;
        }
        given.env = self.env_of(copy, &mut given.troubles);
        let is_the_same_work = known
            .as_ref()
            .is_some_and(|known| known.branch.as_deref() == branch);
        let has_made = |name: &str| known.as_ref().is_some_and(|known| known.has_made(name));
        let mut record = Record {
            root: self.root.clone(),
            branch: branch.map(str::to_owned),
            bases: Vec::new(),
        };
        for base in &self.approved {
            let name = own_name(base, copy);
            let is_ours = has_made(&name);
            let made = match base {
                Base::File { path } if is_ours && is_the_same_work && copy.join(path).exists() => {
                    Ok(())
                }
                Base::File { path } => self.copies_the_file(copy, path),
                Base::Server { .. } => self.asks_the_server(base, &name, is_ours, is_the_same_work),
            };
            record.bases.push(Own {
                base: base.clone(),
                is_made: made.is_ok() || is_ours,
                name,
            });
            given.troubles.extend(made.err());
        }
        if let Err(error) = record.writes(copy) {
            tracing::warn!(%error, "what a worktree was given is not written down");
        }
        given.tells(&record);
        given
    }

    fn copies_the_file(&self, copy: &Path, path: &str) -> Result<(), Trouble> {
        let copied = file::copies(&self.root.join(path), &copy.join(path));
        copied.map_err(|error| Trouble::Said {
            name: path.to_owned(),
            why: error.to_string(),
        })
    }

    fn asks_the_server(
        &self,
        base: &Base,
        own: &str,
        is_ours: bool,
        is_the_same_work: bool,
    ) -> Result<(), Trouble> {
        let Base::Server {
            engine,
            service,
            name,
            ..
        } = base
        else {
            return Ok(());
        };
        let docker = self
            .docker
            .as_ref()
            .ok_or(Trouble::Docker(Lack::NoProgram))?;
        let verb = match is_the_same_work {
            true => Verb::Keep,
            false => Verb::Make,
        };
        let who = Known::of(&self.root).user_of(base);
        let wish = Wish {
            verb,
            engine: *engine,
            service,
            base: name,
            own,
            who: &who,
            is_ours,
        };
        asks(docker, &self.root, &wish)
    }

    fn drops(&self, root: &Path, own: &Own) -> Result<(), Trouble> {
        let Base::Server {
            engine,
            service,
            name,
            ..
        } = &own.base
        else {
            return Ok(());
        };
        if !own.is_made {
            return Ok(());
        }
        let docker = self
            .docker
            .as_ref()
            .ok_or(Trouble::Docker(Lack::NoProgram))?;
        let wish = Wish {
            verb: Verb::Drop,
            engine: *engine,
            service,
            base: name,
            own: &own.name,
            who: "",
            is_ours: true,
        };
        asks(docker, root, &wish)
    }

    fn takes_back(&self, copy: &Path, record: &Record) {
        let dropped = record.bases.iter().map(|own| self.drops(&record.root, own));
        let dropped: Result<Vec<()>, Trouble> = dropped.collect();
        let done = match dropped {
            Ok(_) => Record::forgets(copy).map_err(|error| error.to_string()),
            Err(trouble) => Err(format!("{trouble:?}")),
        };
        if let Err(why) = done {
            tracing::info!(%why, "the base of a worktree is dropped another time");
        }
    }

    pub fn takes_back_from_the_gone(&self, folder: &Path) {
        for (copy, record) in Record::of_the_gone(folder) {
            if record.root == self.root {
                self.takes_back(&copy, &record);
            }
        }
    }
}

impl Given {
    fn tells(&mut self, record: &Record) {
        for own in record.bases.iter().filter(|own| own.is_made) {
            match &own.base {
                Base::File { path } => self.files.push(path.clone()),
                Base::Server { .. } => self.names.push(own.name.clone()),
            }
        }
    }
}
