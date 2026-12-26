use std::path::Path;

use ade_core::Base;

use super::address::Address;
use super::written::{Value, bases_in};
use super::{Unsure, file};
use crate::docker::Docker;
use crate::place::compose_file;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub bases: Vec<Base>,
    pub unsure: Vec<Unsure>,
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

    pub fn is_whole(&self) -> bool {
        let is_open = |unsure: &Unsure| matches!(unsure, Unsure::ComposeUnread { .. });
        !self.unsure.iter().any(is_open)
    }

    pub fn is_empty(&self) -> bool {
        self.bases.is_empty() && self.unsure.is_empty()
    }
}
