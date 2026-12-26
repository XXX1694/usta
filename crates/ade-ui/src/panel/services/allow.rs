use ade_project::ApprovedServices;
use ade_services::{Act, Blueprint, Danger, Service};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, Window, div};

use super::{ServicesView, told};
use crate::ids;
use crate::surface::Card as _;
use crate::tokens::{Type, space};
use crate::widgets::mono;
use crate::words::Words as _;

pub(super) struct Asks {
    act: Act,
    file: Blueprint,
    before: Option<ApprovedServices>,
}

fn print_of(file: &Blueprint) -> ApprovedServices {
    let plans = file.plans.iter();
    ApprovedServices {
        print: file.print.clone(),
        services: plans
            .map(|plan| (plan.name.clone(), plan.print.clone()))
            .collect(),
    }
}

fn what_changed(file: &Blueprint, before: &ApprovedServices) -> Vec<String> {
    let news = file.plans.iter().filter_map(|plan| {
        let kept = before.services.get(&plan.name);
        match kept {
            None => Some(say::services::new_service(&plan.name)),
            Some(kept) if *kept != plan.print => Some(say::services::service_changed(&plan.name)),
            Some(_) => None,
        }
    });
    let gone = before.services.keys();
    let gone = gone.filter(|name| file.plan(name).is_none());
    news.chain(gone.map(say::services::service_is_gone))
        .collect()
}

fn danger(name: &str, danger: &Danger) -> (String, Option<String>) {
    match danger {
        Danger::ControlsDocker(socket) => {
            let socket = socket.display().to_string();
            (say::services::controls_docker(name), Some(socket))
        }
        Danger::HasFullRights => (say::services::has_full_rights(name), None),
        Danger::SeesOutside(folder) => {
            let told = say::services::sees_outside(name, folder.display());
            (told, None)
        }
        Danger::SeesWhatSees(other) => (say::services::sees_what_sees(name, other), None),
        Danger::UsesTheKeys => (say::services::uses_the_ssh_keys(name), None),
        Danger::SharesTheNetwork => (say::services::shares_the_network(name), None),
        Danger::RunsHere(program) => (say::services::runs_here(name, program), None),
    }
}

impl Asks {
    pub(super) fn of(act: Act, file: Blueprint, before: Option<ApprovedServices>) -> Self {
        Self { act, file, before }
    }

    fn title(&self, file: &str) -> String {
        match self.before {
            Some(_) => say::services::file_changed(file),
            None => say::services::allow_these().to_owned(),
        }
    }

    fn facts(&self) -> Vec<String> {
        match &self.before {
            Some(before) => what_changed(&self.file, before),
            None => {
                let names = self.file.plans.iter().map(|plan| plan.name.as_str());
                vec![names.collect::<Vec<_>>().join(", ")]
            }
        }
    }

    fn dangers(&self) -> Vec<(String, Option<String>)> {
        let plans = self.file.plans.iter();
        let dangers = plans.flat_map(|plan| {
            let dangers = plan.dangers.iter();
            dangers.map(|it| danger(&plan.name, it))
        });
        let is_silent = !self.file.are_env_files_known;
        let not_checked =
            is_silent.then(|| (say::services::env_files_are_not_known().to_owned(), None));
        dangers.chain(not_checked).collect()
    }
}

fn line(text: String) -> Div {
    div().type_body().child(SharedString::from(text))
}

fn danger_line((told, place): (String, Option<String>), cx: &App) -> Div {
    let quiet = cx.theme().muted_foreground;
    v_flex()
        .child(line(told).font_semibold())
        .children(place.map(|place| mono(place, cx).text_color(quiet)))
}

impl ServicesView {
    pub(super) fn is_new(&self, service: &Service) -> bool {
        let before = self.asks.as_ref().and_then(|asks| asks.before.as_ref());
        let is_known = |before: &ApprovedServices| before.services.contains_key(&service.name);
        !service.is_made && before.is_some_and(|before| !is_known(before))
    }

    pub(super) fn question(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let asks = self.asks.as_ref()?;
        let file = self.file(cx);
        let title = asks.title(&file);
        let spoken = SharedString::from(title.clone());
        let ink = cx.theme().foreground;
        let allow = Button::new(ids::SERVICES_ALLOW)
            .label(say::services::allow_and_start())
            .offered(ink, cx)
            .on_click(cx.listener(|this, _, window, cx| this.allow(window, cx)));
        let open = Button::new(ids::SERVICES_OPEN_FILE)
            .label(say::services::open_the_file())
            .word(ink, cx)
            .on_click(cx.listener(|this, _, _, cx| this.open_the_file(cx)));
        let dangers = asks.dangers().into_iter();
        let dangers: Vec<Div> = dangers.map(|it| danger_line(it, cx)).collect();
        let card = v_flex()
            .id(ids::SERVICES_QUESTION)
            .mx(space::S3)
            .mt(space::S3)
            .card(cx)
            .gap(space::S2)
            .aria_label(spoken)
            .child(line(title).font_semibold())
            .children(asks.facts().into_iter().map(line))
            .children(dangers)
            .child(
                h_flex()
                    .pt(space::S2)
                    .gap(space::S3)
                    .child(allow)
                    .child(open),
            )
            .test_support();
        Some(card.into_any_element())
    }

    pub(super) fn open_the_file(&self, cx: &mut Context<Self>) {
        let project = self.of;
        let cockpit = self.cockpit.read(cx);
        let file = project.and_then(|project| cockpit.compose_file_of(project));
        if let Some(file) = file.map(std::path::Path::to_owned) {
            cx.open_with_system(&file);
        }
    }

    pub fn allow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let approvals = self.cockpit.read(cx).kept_approvals();
        let (Some(project), Some(approvals)) = (self.of, approvals) else {
            return;
        };
        let Some(asks) = self.asks.take() else {
            return;
        };
        let seen = print_of(&asks.file);
        let writes = async move { approvals.approve_services(project, &seen) };
        let writes = cx.background_spawn(writes);
        self.allowing = Some(cx.spawn_in(window, async move |this, cx| {
            let written = writes.await;
            let _ = this.update_in(cx, |this, window, cx| match written {
                Ok(()) => this.act(asks.act, window, cx),
                Err(error) => {
                    this.trouble = Some(told::could_not_be_kept(&error));
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use ade_services::Plan;

    use super::*;

    fn plan(name: &str, print: &str, dangers: Vec<Danger>) -> Plan {
        Plan {
            name: name.to_owned(),
            print: print.to_owned(),
            ports: Vec::new(),
            needs: Vec::new(),
            dangers,
            is_on_demand: false,
        }
    }

    #[test]
    fn a_changed_file_says_what_is_new_other_and_gone() {
        let before = Blueprint {
            project: String::new(),
            are_env_files_known: true,
            print: "a".to_owned(),
            plans: vec![
                plan("db", "1", Vec::new()),
                plan("api", "2", Vec::new()),
                plan("mail", "3", Vec::new()),
            ],
        };
        let socket = Danger::ControlsDocker(PathBuf::from("/var/run/docker.sock"));
        let after = Blueprint {
            project: String::new(),
            are_env_files_known: true,
            print: "b".to_owned(),
            plans: vec![
                plan("db", "1", Vec::new()),
                plan("api", "9", Vec::new()),
                plan("worker", "4", vec![socket]),
            ],
        };
        let asks = Asks::of(Act::StartAll, after.clone(), Some(print_of(&before)));
        assert_eq!(
            asks.facts(),
            [
                "api is set up in another way",
                "New service worker",
                "mail is no longer there"
            ]
        );
        let socket = Some("/var/run/docker.sock".to_owned());
        let told = "worker gets control of all Docker on this Mac".to_owned();
        assert_eq!(asks.dangers(), [(told, socket)]);
        assert_eq!(
            asks.title("compose.yaml"),
            "compose.yaml changed since you allowed it"
        );
        let by_an_old_compose = Blueprint {
            are_env_files_known: false,
            ..before
        };
        let asks = Asks::of(Act::StartAll, by_an_old_compose, None);
        let told = "Not checked: which env files are read. This Docker Compose is too old to tell.";
        assert_eq!(asks.dangers(), [(told.to_owned(), None)]);
        let first = Asks::of(Act::StartAll, after, None);
        assert_eq!(first.facts(), ["db, api, worker"]);
        assert_eq!(first.title(""), "Allow Usta to start these services?");
    }
}
