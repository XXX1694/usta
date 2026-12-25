use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{Base, Lack, ProjectId};
use ade_host::bases::OwnBases;
use ade_project::Approvals;
use ade_services::{Found, Given, Trouble as WhyNot};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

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
        WhyNot::Strange { name } => say::bases::strange(name),
        WhyNot::IsAnother { variable } => say::bases::is_another(variable),
        WhyNot::Said { name, why } => say::bases::was_not_made(name, why),
    }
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
                say::bases::no_own_base(),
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
                        given.troubles.clear();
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
    fn whatever_kept_a_base_from_being_made_is_a_sentence() {
        let name = || "harbor_dev_copy_2".to_owned();
        for trouble in [
            WhyNot::Docker(Lack::NoProgram),
            WhyNot::Docker(Lack::NotRunning),
            WhyNot::ServiceSleeps {
                service: "db".to_owned(),
            },
            WhyNot::Strange { name: name() },
            WhyNot::IsAnother {
                variable: "DATABASE_URL".to_owned(),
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
