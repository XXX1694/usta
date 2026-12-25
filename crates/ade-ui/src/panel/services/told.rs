use std::path::Path;

use ade_services::{Condition, Port, Service};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Hsla, div};

use crate::fill;
use crate::tokens::size;
use crate::widgets::{dot, inline_icon};

fn circle(line: Hsla) -> Div {
    div()
        .size(size::DOT)
        .flex_none()
        .rounded_full()
        .border_color(line)
}

pub(super) fn sign(condition: &Condition, cx: &App) -> AnyElement {
    let theme = cx.theme();
    match condition {
        Condition::Healthy | Condition::Running => dot(theme.success).into_any_element(),
        Condition::Starting => circle(theme.foreground).border_2().into_any_element(),
        Condition::Stopped => circle(fill::idle(cx)).border_1().into_any_element(),
        Condition::Failed(_) | Condition::Unhealthy | Condition::Restarting => {
            inline_icon(IconName::X)
                .text_color(theme.danger)
                .into_any_element()
        }
        Condition::Paused | Condition::Dead | Condition::Unknown(_) => inline_icon(IconName::Minus)
            .text_color(fill::idle(cx))
            .into_any_element(),
    }
}

pub(super) fn condition(condition: &Condition) -> String {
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

pub(super) fn port(port: &Port) -> String {
    match port.is_open_to_the_network {
        true => say::services::open_to_your_network(port.published),
        false => port.published.to_string(),
    }
}

pub(super) fn ports(ports: &[Port]) -> Option<String> {
    let told: Vec<String> = ports.iter().map(port).collect();
    (!told.is_empty()).then(|| told.join(", "))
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

pub(super) fn spoken(service: &Service) -> String {
    let ports = ports(&service.ports).map(say::services::spoken_port);
    let parts = [name(service), condition(&service.condition)];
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
        let fell = service(Condition::Failed(3), vec![door(false)]);
        assert_eq!(spoken(&fell), "api, failed, exit 3, port 8080");
        let open = service(Condition::Healthy, vec![door(true)]);
        let wanted = "api, healthy, port 8080, open to your network";
        assert_eq!(spoken(&open), wanted);
        let mut copy = service(Condition::Running, Vec::new());
        copy.copy = Some("/copies/percent-field".into());
        assert_eq!(spoken(&copy), "api in percent-field, running");
    }

    #[test]
    fn a_service_without_a_check_is_never_called_healthy() {
        for tongue in [Tongue::English, Tongue::Russian] {
            ade_words::said_in(tongue, || {
                let told = condition(&Condition::Running);
                assert_ne!(told, condition(&Condition::Healthy));
                assert_ne!(condition(&Condition::Unhealthy), told);
            });
        }
    }
}
