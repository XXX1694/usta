use ade_words as say;

use super::git::asks;
use ade_core::SessionId;
use ade_project::{Ended, why_it_ended};
use gpui_kit::assets::IconName;

use super::signing::about_signing;
use super::{Fault, Mend};

pub(super) const NODE: &str = "https://nodejs.org/en/download";
const FROM_NODE: [&str; 3] = ["npm", "npx", "node"];

pub(crate) fn about_an_app_that_never_ran(session: SessionId, command: &str) -> Fault {
    Fault::new(
        "app-never-ran",
        IconName::Play,
        say::fault::usta_can_start_this,
        say::fault::usta_keeps_this_command,
    )
    .mended_by(Mend::KeepAndRun(session, command.to_owned()))
    .by_command(command)
    .quiet()
}

pub(crate) fn about_an_app_at_rest(session: SessionId, command: &str) -> Fault {
    Fault::new(
        "app-at-rest",
        IconName::Play,
        say::fault::app_is_not_running,
        say::fault::start_it_and_its,
    )
    .mended_by(Mend::RunApp(session))
    .by_command(command)
    .quiet()
}

pub(crate) fn about_a_copy_at_rest(session: SessionId, command: &str, port: u16) -> Fault {
    Fault::new(
        "copy-at-rest",
        IconName::Play,
        say::fault::not_running,
        move || say::fault::a_page_of_its_own(port),
    )
    .mended_by(Mend::RunApp(session))
    .by_command(command)
    .quiet()
}

pub(crate) fn about_an_ended_app(
    session: SessionId,
    printed: &str,
    way_to_install: Option<String>,
) -> Fault {
    let again = Mend::RunApp(session);
    let fault = match why_it_ended(printed) {
        Ended::PortTaken(port) => {
            let words = asks::whose_port(port);
            Fault::new(
                "port-taken",
                IconName::EthernetPort,
                move || match port {
                    Some(port) => say::fault::port_taken(port),
                    None => say::fault::its_port_is_taken().to_owned(),
                },
                say::fault::often_it_is_older,
            )
            .mended_by(Mend::Ask(session, words))
            .or_by(again)
        }
        Ended::NoPackages => {
            let fault = Fault::new(
                "packages-missing",
                IconName::PackageOpen,
                say::fault::packages_of_this_project,
                say::fault::they_are_downloaded_once,
            )
            .or_by(again);
            match way_to_install {
                Some(command) => fault
                    .by_command(&command)
                    .mended_by(Mend::InstallPackages(session, command)),
                None => fault.mended_by(Mend::Ask(session, asks::INSTALL.to_owned())),
            }
        }
        Ended::NoTool(tool) if FROM_NODE.contains(&tool.as_str()) => Fault::new(
            "node-missing",
            IconName::Download,
            say::fault::node_js_is_not,
            say::fault::this_project_runs_on,
        )
        .mended_by(Mend::OpenPage(NODE.to_owned()))
        .or_by(again),
        Ended::NoTool(tool) => {
            let words = asks::to_bring(&tool);
            Fault::new(
                "tool-missing",
                IconName::Download,
                move || say::fault::tool_not_on_this_mac(&tool),
                say::fault::this_project_runs_on_it,
            )
            .mended_by(Mend::Ask(session, words))
            .or_by(again)
        }
        Ended::NotFound(tool) => {
            let words = asks::to_look_for(&tool);
            Fault::new(
                "command-missing",
                IconName::SearchX,
                move || say::fault::tool_not_found(&tool),
                say::fault::it_may_come_with,
            )
            .mended_by(Mend::Ask(session, words))
            .or_by(again)
        }
        Ended::NotSigned(why) => about_signing(session, why),
        Ended::Unknown => Fault::new(
            "app-ended",
            IconName::PowerOff,
            say::fault::app_of_this_project,
            say::fault::details_have_its_last,
        )
        .mended_by(again)
        .or_by(Mend::Ask(session, asks::REPAIR.to_owned())),
    };
    fault.said(printed).shows_the_work()
}

#[cfg(test)]
mod tests {
    use super::super::rules;
    use super::*;

    fn ended(printed: &str) -> Fault {
        about_an_ended_app(SessionId::new(), printed, Some("npm install".to_owned()))
    }

    #[test]
    fn a_server_that_ended_says_why_in_plain_words() {
        let long = "pnpm --filter @shop/storefront-web run dev --host 0.0.0.0 --port 5173 --open";
        let faults = [
            ended("Error: listen EADDRINUSE: address already in use :::3000"),
            ended("sh: vite: command not found"),
            ended("zsh:1: command not found: npm"),
            ended("zsh:1: command not found: flutter"),
            ended("sh: our-server: command not found"),
            ended("boom"),
            about_an_app_that_never_ran(SessionId::new(), long),
            about_an_app_at_rest(SessionId::new(), long),
            about_a_copy_at_rest(SessionId::new(), long, 42_010),
        ];
        rules::hold_for(&faults);
        assert!(faults.iter().all(|fault| fault.answer().is_some()));
        assert_eq!(
            faults[0].headline(),
            "Port 3000 is taken by another program"
        );
        assert_eq!(faults[1].answer(), Some("Install them"));
        assert_eq!(faults[2].headline(), "Node.js is not on this Mac");
        assert_eq!(faults[3].headline(), "flutter is not on this Mac");
        assert_eq!(faults[4].headline(), "our-server was not found");
        assert_eq!(faults[5].details(), Some("boom"));
        assert_eq!(faults[1].command(), Some("npm install"));
        for whole in &faults[6..] {
            assert_eq!(whole.command(), Some(long), "a command is never cut");
        }
    }

    #[test]
    fn without_a_known_way_to_install_the_agent_is_asked() {
        let fault = about_an_ended_app(SessionId::new(), "sh: vite: command not found", None);
        assert_eq!(fault.answer(), Some("Ask the agent"));
    }
}
