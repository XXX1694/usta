use std::path::PathBuf;

use crate::condition::Condition;
use crate::container::Container;
use crate::place::{Place, Whose, is_named_after};
use crate::port::{Port, merge};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    pub usual: Vec<String>,
    pub on_demand: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Service {
    pub name: String,
    pub project: Option<String>,
    pub copy: Option<PathBuf>,
    pub condition: Condition,
    pub ports: Vec<Port>,
    pub print: Option<String>,
    pub is_made: bool,
    pub is_on_demand: bool,
}

impl Service {
    fn not_made(name: &str, is_on_demand: bool) -> Self {
        Self {
            name: name.to_owned(),
            project: None,
            copy: None,
            condition: Condition::Stopped,
            ports: Vec::new(),
            print: None,
            is_made: false,
            is_on_demand,
        }
    }

    pub fn page(&self) -> Option<&Port> {
        let is_up = self.condition.is_up();
        self.ports.iter().find(|port| is_up && port.is_a_page())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Other {
    pub name: String,
    pub project: Option<String>,
    pub folder: Option<PathBuf>,
    pub is_up: bool,
    pub ports: Vec<Port>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pub services: Vec<Service>,
    pub others: Vec<Other>,
    pub unread: Option<String>,
}

impl Seen {
    pub fn of(place: &Place, containers: Vec<Container>, named: Result<Names, String>) -> Self {
        let mut seen = Seen::default();
        let names = named.unwrap_or_else(|why| {
            seen.unread = Some(why);
            Names::default()
        });
        for container in containers {
            seen.takes(place, container, &names);
        }
        let on_demand = names.on_demand.iter().map(|name| (name, true));
        for (name, is_on_demand) in names
            .usual
            .iter()
            .map(|name| (name, false))
            .chain(on_demand)
        {
            let is_known = |known: &Service| known.name == *name && known.copy.is_none();
            if !seen.services.iter().any(is_known) {
                seen.services.push(Service::not_made(name, is_on_demand));
            }
        }
        let in_the_file = |service: &Service| {
            let mut names = names.usual.iter().chain(&names.on_demand);
            names
                .position(|name| *name == service.name)
                .unwrap_or(usize::MAX)
        };
        seen.services.sort_by_cached_key(|service| {
            let place = in_the_file(service);
            let copy = service.copy.clone();
            (service.condition.rank(), copy, place, service.name.clone())
        });
        seen.others
            .sort_by(|one, two| (&one.project, &one.name).cmp(&(&two.project, &two.name)));
        seen
    }

    fn takes(&mut self, place: &Place, container: Container, names: &Names) {
        let whose = container.dir.as_deref().and_then(|dir| place.whose(dir));
        let (Some(whose), Some(name)) = (whose, container.service.clone()) else {
            self.others.push(Other {
                name: container.service.unwrap_or(container.name),
                project: container.project,
                folder: container.dir,
                is_up: container.condition.is_up(),
                ports: container.ports,
            });
            return;
        };
        if container.runs_once {
            return;
        }
        let project = container.project.as_deref().unwrap_or_default();
        let copy = match whose {
            Whose::OfACopy(copy) if is_named_after(project, copy) => Some(copy.to_owned()),
            _ => None,
        };
        let known = self
            .services
            .iter_mut()
            .find(|known| known.name == name && known.project == container.project);
        if let Some(known) = known {
            for port in container.ports {
                merge(&mut known.ports, port);
            }
            if container.condition.rank() < known.condition.rank() {
                known.condition = container.condition;
            }
            return;
        }
        self.services.push(Service {
            is_on_demand: names.on_demand.contains(&name),
            name,
            project: container.project,
            copy,
            condition: container.condition,
            ports: container.ports,
            print: container.print,
            is_made: true,
        });
    }

    pub(crate) fn who_else_is_named(&self, project: &str) -> Option<Option<PathBuf>> {
        let is_there = |folder: &PathBuf| folder.is_dir();
        let mut others = self.others.iter();
        let other = others.find(|other| {
            let is_named_so = other.project.as_deref() == Some(project);
            is_named_so && other.folder.as_ref().is_none_or(is_there)
        })?;
        Some(other.folder.clone())
    }

    pub fn troubles(&self) -> usize {
        let services = self.services.iter();
        services
            .filter(|service| service.condition.is_trouble())
            .count()
    }
}
