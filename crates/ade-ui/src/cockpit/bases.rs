use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{Base, Lack, ProjectId};
use ade_host::bases::OwnBases;
use ade_project::Approvals;
use ade_services::{Found, Given, Trouble as WhyNot};
use ade_words::{self as say, figures};
use gpui_kit::{App, AppContext as _, Context, Task};

use super::{Cockpit, Trouble};
use crate::closed::Part;

#[derive(Default)]
pub(super) struct Shelf {
    found: HashMap<ProjectId, Arc<Found>>,
    looking: HashSet<ProjectId>,
    given: HashMap<PathBuf, Given>,
}

fn why_not(trouble: &WhyNot) -> String {
    match trouble {
        WhyNot::Docker(Lack::NoProgram) => say::bases::no_docker().to_owned(),
        WhyNot::Docker(_) => say::bases::docker_is_silent().to_owned(),
        WhyNot::ServiceSleeps { service } => say::bases::service_sleeps(service),
        WhyNot::Strange { name } | WhyNot::WasThere { path: name } => say::bases::strange(name),
        WhyNot::IsAnother { variable } => say::bases::is_another(variable),
        WhyNot::IsUnread { variable } => say::bases::is_unread(variable),
        WhyNot::ListIsUnread => say::bases::list_is_unread().to_owned(),
        WhyNot::IsTooBig { name, size, most } => {
            say::bases::is_too_big(name, figures::disk(*size), figures::disk(*most))
        }
        WhyNot::Said { name, why } => say::bases::was_not_made(name, why),
        WhyNot::NotWritten { name, why } => say::bases::was_not_made(name, why.to_string()),
    }
}

fn keeps_what_it_had(given: &Given) -> bool {
    let was_there = |trouble: &WhyNot| matches!(trouble, WhyNot::WasThere { .. });
    let has_one =
        !given.names.is_empty() || !given.files.is_empty() || given.troubles.iter().any(was_there);
    let changes_nothing = |trouble: &WhyNot| {
        matches!(
            trouble,
            WhyNot::ListIsUnread
                | WhyNot::Docker(_)
                | WhyNot::ServiceSleeps { .. }
                | WhyNot::WasThere { .. }
        )
    };
    has_one && given.troubles.iter().all(changes_nothing)
}

impl Cockpit {
    pub(super) fn own_bases(&self, project: ProjectId) -> Option<OwnBases> {
        if self.demo_ground.is_some() || !Part::OwnBase.is_open() {
            return None;
        }
        let approvals = Approvals::at(&self.home()?);
        let finds = self.finds_docker();
        Some(OwnBases::of(approvals, project, finds))
    }

    pub fn found_bases(&self, project: ProjectId) -> Option<&Arc<Found>> {
        self.shelf.found.get(&project)
    }

    pub fn base_of_the_copy(&self, copy: &Path) -> Option<&str> {
        let given = self.shelf.given.get(copy)?;
        given.names.first().map(String::as_str)
    }

    pub fn names_the_given_bases(&self, project: ProjectId, cx: &App) -> Task<Vec<String>> {
        let yard = self.yard(project);
        cx.background_spawn(async move {
            let named = yard.map(|yard| yard.names_the_given_bases());
            named.unwrap_or_default()
        })
    }

    pub fn looks_for_bases(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let root = self.state.project(project).map(|known| known.root.clone());
        let Some(root) = root.filter(|_| Part::OwnBase.is_open()) else {
            return;
        };
        if !self.shelf.looking.insert(project) {
            return;
        }
        let finds = self.finds_docker();
        let looks = cx.background_spawn(async move {
            let may_be_copied = |files: &[String]| {
                let ignored = ade_git::ignored_among(&root, files).unwrap_or_default();
                let mut own = files.to_vec();
                own.retain(|file| ignored.contains(file));
                own
            };
            Found::in_the_project(&root, finds().as_ref(), may_be_copied)
        });
        cx.spawn(async move |this, cx| {
            let found = looks.await;
            this.update(cx, |this, cx| {
                this.shelf.looking.remove(&project);
                this.shelf.found.insert(project, Arc::new(found));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn gives_every_copy_a_base(
        &mut self,
        project: ProjectId,
        bases: Vec<Base>,
        cx: &mut Context<Self>,
    ) {
        self.change_setup(
            project,
            move |place| place.approvals()?.approve_bases(place.project, &bases),
            cx,
        );
    }

    pub(super) fn is_given(&mut self, copy: &Path, given: Given, cx: &mut Context<Self>) {
        self.terminals.update(cx, |terminals, _| {
            terminals.lend_env(copy, given.env.clone());
        });
        if !given.troubles.is_empty() {
            let why: Vec<String> = given.troubles.iter().map(why_not).collect();
            let trouble = Trouble::new(
                format!("base-{}", copy.display()),
                match keeps_what_it_had(&given) {
                    true => say::bases::was_left_as_it_is(),
                    false => say::bases::no_own_base(),
                },
                say::bases::common_is_safe(why.join(" ")),
            );
            self.report(trouble, cx);
        }
        self.shelf.given.insert(copy.to_owned(), given);
        cx.notify();
    }

    pub(super) fn read_the_bases(&mut self, cx: &mut Context<Self>) {
        let sessions = self.state.sessions().iter();
        let own = sessions.filter(|session| session.slot.is_some());
        let copies = own.filter_map(|session| {
            let project = self.state.project(session.project_id?)?;
            let bases = self.own_bases(project.id)?;
            Some((bases, project.root.clone(), session.project_root.clone()))
        });
        let copies: Vec<_> = copies.collect();
        if copies.is_empty() {
            return;
        }
        let read = cx.background_spawn(async move {
            let known = copies.into_iter().map(|(bases, root, copy)| {
                let given = bases.known_to(&root, &copy);
                (copy, given)
            });
            let known = known.filter(|(_, given)| *given != Given::default());
            known.collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let known = read.await;
            this.update(cx, |this, cx| {
                for (copy, mut given) in known {
                    if !this.shelf.given.contains_key(&copy) {
                        let is_unread = |why: &WhyNot| {
                            matches!(why, WhyNot::IsUnread { .. } | WhyNot::ListIsUnread)
                        };
                        given.troubles.retain(is_unread);
                        this.is_given(&copy, given, cx);
                    }
                }
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    #[test]
    fn a_file_that_was_there_is_told_as_left_and_not_as_missing() {
        let of = |troubles| Given {
            troubles,
            ..Given::default()
        };
        let was_there = || WhyNot::WasThere {
            path: "dev.db".to_owned(),
        };
        assert!(keeps_what_it_had(&of(vec![was_there()])));
        assert!(!keeps_what_it_had(&of(vec![WhyNot::ListIsUnread])));
        let too_big = WhyNot::IsTooBig {
            name: "harbor".to_owned(),
            size: 2,
            most: 1,
        };
        assert!(!keeps_what_it_had(&of(vec![was_there(), too_big])));
    }

    #[test]
    fn whatever_kept_a_base_from_being_made_is_a_sentence() {
        let name = || "harbor_dev_copy_2".to_owned();
        for trouble in [
            WhyNot::Docker(Lack::NoProgram),
            WhyNot::Docker(Lack::NotRunning),
            WhyNot::ServiceSleeps {
                service: "db".to_owned(),
            },
            WhyNot::Strange { name: name() },
            WhyNot::WasThere {
                path: "dev.db".to_owned(),
            },
            WhyNot::NotWritten {
                name: name(),
                why: std::io::ErrorKind::StorageFull,
            },
            WhyNot::IsAnother {
                variable: "DATABASE_URL".to_owned(),
            },
            WhyNot::IsUnread {
                variable: "DATABASE_URL".to_owned(),
            },
            WhyNot::ListIsUnread,
            WhyNot::IsTooBig {
                name: name(),
                size: 700 * 1024 * 1024,
                most: 500 * 1024 * 1024,
            },
            WhyNot::Said {
                name: name(),
                why: "no space left".to_owned(),
            },
        ] {
            let told =
                [Tongue::English, Tongue::Russian].map(|it| said_in(it, || why_not(&trouble)));
            assert!(told.iter().all(|it| it.ends_with('.')), "{told:?}");
            assert_ne!(told[0], told[1]);
        }
    }
}
