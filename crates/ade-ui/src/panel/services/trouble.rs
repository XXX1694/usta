use std::path::Path;

use ade_services::Holder;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Hsla, SharedString, TestSupportExt, div};

use super::acts::{Trouble, Why};
use super::{ServicesView, told};
use crate::cockpit::PanelTab;
use crate::format::home_path;
use crate::ids;
use crate::tokens::{Type, press, size, space};
use crate::widgets::mono;
use crate::words::Words as _;

fn port_line(port: u16, holder: Option<&Holder>) -> String {
    match holder {
        Some(Holder::Service {
            name,
            project: Some(project),
        }) => say::services::port_used_by_a_service(port, name, project),
        Some(Holder::Program { name, process }) => {
            say::services::port_used_by_a_program(port, name, process)
        }
        Some(Holder::Service { project: None, .. }) | None => say::services::port_is_used(port),
    }
}

fn way_out(holder: Option<&Holder>, file: &str) -> String {
    match holder {
        Some(Holder::Program { .. }) => say::services::quit_that_program(file),
        Some(Holder::Service { .. }) | None => say::services::stop_it_there(file),
    }
}

fn name_line(project: &str, folder: Option<&Path>) -> String {
    match folder {
        Some(folder) => say::services::name_is_taken(project, home_path(folder)),
        None => say::services::name_is_taken_somewhere(project),
    }
}

fn fact(first: String, next: String, quiet: Hsla) -> Div {
    let (first, next) = (SharedString::from(first), SharedString::from(next));
    v_flex()
        .child(div().type_body().font_semibold().child(first))
        .child(div().type_body().text_color(quiet).child(next))
}

impl ServicesView {
    pub(super) fn trouble_of(&self, service: Option<&str>) -> Option<&Trouble> {
        let trouble = self.trouble.as_ref()?;
        (trouble.of.as_deref() == service).then_some(trouble)
    }

    pub(super) fn why(&self, service: Option<&str>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let trouble = self.trouble_of(service)?;
        let quiet = cx.theme().muted_foreground;
        let lines = match &trouble.why {
            Why::PortIsTaken(port, holder) => {
                let file = self.file(cx);
                let holder = holder.as_ref();
                fact(port_line(*port, holder), way_out(holder, &file), quiet)
            }
            Why::NameIsTaken(project, folder) => {
                let first = name_line(project, folder.as_deref());
                fact(first, say::services::name_it_apart(self.file(cx)), quiet)
            }
            Why::Said(why) => {
                let open = Button::new(ids::SERVICES_TERMINAL)
                    .label(say::services::open_terminal())
                    .word(cx.theme().foreground, cx)
                    .ml(-press::PAD)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.cockpit.update(cx, |cockpit, cx| {
                            cockpit.show_the_services_terminal(cx);
                            cockpit.show_panel(PanelTab::Terminal, cx);
                        });
                    }));
                let why = mono(why.clone(), cx).text_color(quiet);
                v_flex().child(why).when(self.has_a_terminal(cx), |lines| {
                    lines.child(h_flex().child(open))
                })
            }
        };
        let lane = size::ICON.px() + space::S3 * 2.;
        let told = lines
            .id(ids::SERVICE_TROUBLE)
            .pl(lane)
            .pr(space::S3)
            .pb(space::S2)
            .aria_label(told::spoken_trouble(trouble))
            .test_support();
        Some(told.into_any_element())
    }

    fn has_a_terminal(&self, cx: &Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        cockpit
            .panel_session()
            .is_some_and(|session| cockpit.has_a_services_terminal(session, cx))
    }
}

pub(super) fn first_line(trouble: &Trouble) -> String {
    match &trouble.why {
        Why::PortIsTaken(port, holder) => port_line(*port, holder.as_ref()),
        Why::NameIsTaken(project, folder) => name_line(project, folder.as_deref()),
        Why::Said(why) => why.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_holds_the_port_is_named() {
        let service = Holder::Service {
            name: "db".to_owned(),
            project: Some("ledger-api".to_owned()),
        };
        let node = Holder::Program {
            name: "node".to_owned(),
            process: 4312,
        };
        assert_eq!(
            port_line(5433, Some(&service)),
            "Port 5433 is used by db of ledger-api."
        );
        assert_eq!(
            port_line(5433, Some(&node)),
            "Port 5433 is used by node, PID 4312."
        );
        assert_eq!(port_line(5433, None), "Port 5433 is already used.");
        let file = "compose.yaml";
        assert_ne!(way_out(Some(&service), file), way_out(Some(&node), file));
    }
}
