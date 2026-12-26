use std::path::Path;

use ade_core::time;
use ade_project::ProjectError;
use ade_services::{Act, Condition, Port, Service};
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, div};

use super::acts::{Trouble, Why};
use super::trouble::first_line;
use super::{Key, ServicesView};
use crate::fill;
use crate::tokens::size;
use crate::trouble::when::until;
use crate::widgets::{dot, inline_icon};

const KILLED: i64 = 137;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Shown {
    Is(Condition),
    Stopping,
    NotStarted,
    New,
}

impl ServicesView {
    pub(super) fn shown(&self, service: &Service) -> Shown {
        let was_stopped = self.stopped_by_hand.contains(&Key::of(service));
        let is_ours = service.copy.is_none();
        let is_in_trouble = is_ours && self.trouble_of(Some(&service.name)).is_some();
        match self.covers(service) {
            Some(Act::Stop(_) | Act::StopAll) => return Shown::Stopping,
            Some(_) => return Shown::Is(Condition::Starting),
            None => {}
        }
        match &service.condition {
            Condition::Failed(KILLED) if was_stopped => Shown::Is(Condition::Stopped),
            known if is_in_trouble && !known.is_up() => Shown::NotStarted,
            _ if self.is_new(service) => Shown::New,
            known => Shown::Is(known.clone()),
        }
    }
}

fn circle(line: Hsla) -> Div {
    div()
        .size(size::DOT)
        .flex_none()
        .rounded_full()
        .border_color(line)
}

pub(super) fn sign(shown: &Shown, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let cross = || inline_icon(IconName::X).text_color(theme.danger);
    let condition = match shown {
        Shown::Is(condition) => condition,
        Shown::Stopping => &Condition::Starting,
        Shown::NotStarted => return cross().into_any_element(),
        Shown::New => &Condition::Stopped,
    };
    match condition {
        Condition::Healthy | Condition::Running => dot(theme.success).into_any_element(),
        Condition::Starting => circle(theme.foreground).border_2().into_any_element(),
        Condition::Stopped => circle(fill::idle(cx)).border_1().into_any_element(),
        Condition::Failed(_) | Condition::Unhealthy | Condition::Restarting => {
            cross().into_any_element()
        }
        Condition::Paused | Condition::Dead | Condition::Unknown(_) => inline_icon(IconName::Minus)
            .text_color(fill::idle(cx))
            .into_any_element(),
    }
}

pub(super) fn state(shown: &Shown) -> String {
    match shown {
        Shown::Is(known) => condition(known),
        Shown::Stopping => say::services::stopping().to_owned(),
        Shown::NotStarted => say::services::not_started().to_owned(),
        Shown::New => say::services::new().to_owned(),
    }
}

fn condition(condition: &Condition) -> String {
    let said = match condition {
        Condition::Healthy => say::services::healthy(),
        Condition::Running => say::services::running(),
        Condition::Starting => say::services::starting(),
        Condition::Unhealthy => say::services::unhealthy(),
        Condition::Restarting => say::services::restarting(),
        Condition::Stopped => say::services::stopped(),
        Condition::Failed(code) => return say::services::failed(code),
        Condition::Paused => say::services::paused(),
        Condition::Dead => say::services::dead(),
        Condition::Unknown(state) => state.as_str(),
    };
    said.to_owned()
}

pub(super) fn clock(at: DateTime<Utc>) -> String {
    until(at, time::now(), &Local)
}

fn port(port: &Port) -> String {
    port.published.to_string()
}

pub(super) fn is_on_your_network(service: &Service) -> bool {
    let mut ports = service.ports.iter();
    service.condition.is_up() && ports.any(|port| port.is_open_to_the_network)
}

fn whole_port(port: &Port) -> String {
    match port.is_open_to_the_network {
        true => say::services::open_to_your_network(port.published),
        false => port.published.to_string(),
    }
}

pub(super) fn ports(ports: &[Port]) -> Option<String> {
    let told = ports.iter().map(|port| match port.is_open_to_the_network {
        true => say::services::on_your_network(port.published),
        false => port.published.to_string(),
    });
    let told: Vec<String> = told.collect();
    (!told.is_empty()).then(|| told.join(", "))
}

fn told_ports(service: &Service, says: fn(&Port) -> String) -> Option<String> {
    let told = service
        .ports
        .iter()
        .map(|port| match service.condition.is_up() {
            true => says(port),
            false => port.published.to_string(),
        });
    let told: Vec<String> = told.collect();
    (!told.is_empty()).then(|| told.join(", "))
}

pub(super) fn ports_of(service: &Service) -> Option<String> {
    told_ports(service, port)
}

pub(super) fn file_name(file: &Path) -> String {
    let name = file.file_name().unwrap_or(file.as_os_str());
    name.to_string_lossy().into_owned()
}

pub(super) fn name(service: &Service) -> String {
    match &service.copy {
        Some(copy) => say::services::of_a_copy(&service.name, file_name(copy)),
        None => service.name.clone(),
    }
}

pub(super) fn could_not_be_kept(error: &ProjectError) -> Trouble {
    Trouble {
        of: None,
        why: Why::Said(error.to_string()),
    }
}

pub(super) fn spoken_trouble(trouble: &Trouble) -> String {
    first_line(trouble)
}

pub(super) fn spoken(service: &Service, shown: &Shown) -> String {
    let ports = told_ports(service, whole_port).map(say::services::spoken_port);
    let parts = [name(service), state(shown)];
    parts
        .into_iter()
        .chain(ports)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use ade_words::Tongue;

    use super::*;

    fn service(condition: Condition, ports: Vec<Port>) -> Service {
        Service {
            name: "api".to_owned(),
            project: Some("harbor".to_owned()),
            copy: None,
            condition,
            ports,
            print: None,
            is_made: true,
            is_on_demand: false,
        }
    }

    fn door(is_open_to_the_network: bool) -> Port {
        Port {
            published: 8080,
            target: 80,
            is_open_to_the_network,
        }
    }

    #[test]
    fn a_service_is_spoken_whole() {
        let said = |service: &Service| {
            let shown = Shown::Is(service.condition.clone());
            spoken(service, &shown)
        };
        let fell = service(Condition::Failed(3), vec![door(false)]);
        assert_eq!(said(&fell), "api, failed, exit 3, port 8080");
        let not_started = spoken(&fell, &Shown::NotStarted);
        assert_eq!(not_started, "api, not started, port 8080");
        let open = service(Condition::Healthy, vec![door(true)]);
        let wanted = "api, healthy, port 8080, open to your network";
        assert_eq!(said(&open), wanted);
        let mut copy = service(Condition::Running, Vec::new());
        copy.copy = Some("/copies/percent-field".into());
        assert_eq!(said(&copy), "api in percent-field, running");
    }

    #[test]
    fn a_service_without_a_check_is_never_called_healthy() {
        for tongue in Tongue::ALL {
            ade_words::said_in(tongue, || {
                let told = condition(&Condition::Running);
                assert_ne!(told, condition(&Condition::Healthy));
                assert_ne!(condition(&Condition::Unhealthy), told);
            });
        }
    }
}
