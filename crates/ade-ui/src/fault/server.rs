use ade_core::SessionId;
use ade_project::{Ended, why_it_ended};
use gpui_kit::assets::IconName;

use super::{Fault, Mend};

pub(super) const NODE: &str = "https://nodejs.org/en/download";
const FROM_NODE: [&str; 3] = ["npm", "npx", "node"];

pub(crate) fn about_an_app_that_never_ran(session: SessionId, command: &str) -> Fault {
    Fault::new(
        "app-never-ran",
        IconName::Play,
        "Usta can start this project",
        "Usta keeps this command and runs it again whenever you press Run.",
    )
    .mended_by(Mend::KeepAndRun(session, command.to_owned()))
    .by_command(command)
    .quiet()
}

pub(crate) fn about_an_app_at_rest(session: SessionId, command: &str) -> Fault {
    Fault::new(
        "app-at-rest",
        IconName::Play,
        "The app is not running",
        "Start it, and its page shows here.",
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
            let door = port.map_or("Its port".to_owned(), |port| format!("Port {port}"));
            let words = format!(
                "{door} is taken, so the app of this project does not start. Find out which program listens there and tell me. Stop it only after I say so."
            );
            Fault::new(
                "port-taken",
                IconName::EthernetPort,
                format!("{door} is taken by another program"),
                "Often it is an older run of the same app. The agent can find out what it is.",
            )
            .mended_by(Mend::Ask(session, words))
            .or_by(again)
        }
        Ended::NoPackages => {
            let fault = Fault::new(
                "packages-missing",
                IconName::PackageOpen,
                "The packages of this project are missing",
                "They are downloaded once, before the first start. Then run the app again.",
            )
            .or_by(again);
            match way_to_install {
                Some(command) => fault
                    .by_command(&command)
                    .mended_by(Mend::InstallPackages(session, command)),
                None => fault.mended_by(Mend::Ask(session, INSTALL.to_owned())),
            }
        }
        Ended::NoTool(tool) if FROM_NODE.contains(&tool.as_str()) => Fault::new(
            "node-missing",
            IconName::Download,
            "Node.js is not on this Mac",
            "This project runs on it. It is free, and brings npm along.",
        )
        .mended_by(Mend::OpenPage(NODE.to_owned()))
        .or_by(again),
        Ended::NoTool(tool) => {
            let words = format!(
                "The app of this project needs {tool}, and it is not on this Mac. Tell me the usual way to install it and wait for my yes before you do it."
            );
            Fault::new(
                "tool-missing",
                IconName::Download,
                format!("{tool} is not on this Mac"),
                "This project runs on it. The agent knows how to get it, and asks you first.",
            )
            .mended_by(Mend::Ask(session, words))
            .or_by(again)
        }
        Ended::NotFound(tool) => {
            let words = format!(
                "The app of this project stops because {tool} was not found. Find out if it comes with the packages of the project or is a program of its own, and tell me. Wait for my yes before you install anything."
            );
            Fault::new(
                "command-missing",
                IconName::SearchX,
                format!("{tool} was not found"),
                "It may come with the packages of this project. The agent can find out.",
            )
            .mended_by(Mend::Ask(session, words))
            .or_by(again)
        }
        Ended::Unknown => Fault::new(
            "app-ended",
            IconName::PowerOff,
            "The app of this project has stopped",
            "Details have its last words. The agent can read them and repair it.",
        )
        .mended_by(again)
        .or_by(Mend::Ask(session, REPAIR.to_owned())),
    };
    fault.said(printed).shows_the_work()
}

const INSTALL: &str =
    "The app of this project does not start because its packages are not installed. Install them.";
const REPAIR: &str = "The app of this project stops right after it starts. Start it, read what it prints, repair the cause and tell me what it was.";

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
