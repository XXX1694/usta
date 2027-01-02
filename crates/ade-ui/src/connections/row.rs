use ade_core::{Lack, Remedy};
use ade_services::{Known, McpServer, Standing};
use ade_words as say;

use super::card::{Tone, sign};
use super::{Connections, Reach, Tool};
use crate::fault::Errand;
use crate::forge::WayIn;
use ade_core::ProjectId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Connect(Known),
    SignIn(String),
    SignInTo(Tool),
    Look,
    Run(Errand),
    CheckAgain,
    OpenTerminal,
    HowToInstall(&'static str),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Told {
    pub(super) name: String,
    pub(super) aside: Option<String>,
    pub(super) unseen: Option<&'static str>,
    pub(super) state: Option<&'static str>,
    pub(super) tone: Tone,
    pub(super) way: Option<Way>,
    pub(super) detail: Option<String>,
}

impl Way {
    pub(super) fn label(&self) -> &'static str {
        match self {
            Way::Connect(_) => say::connections::connect(),
            Way::SignIn(_) | Way::SignInTo(_) => say::connections::sign_in(),
            Way::Look => say::connections::check(),
            Way::Run(errand) => errand.label(),
            Way::CheckAgain => say::connections::check_again(),
            Way::OpenTerminal => say::services::open_terminal(),
            Way::HowToInstall(_) => say::connections::how_to_install(),
        }
    }
}

fn tone_of(way: Option<&Way>) -> Tone {
    match way {
        Some(Way::SignInTo(_) | Way::SignIn(_)) => Tone::Waits,
        _ => Tone::Well,
    }
}

fn on_the_road(tool: Tool, way_in: WayIn) -> Option<(String, Way)> {
    let absent = || say::connections::is_not_on_this_mac(tool.program());
    Some(match way_in {
        WayIn::SignIn | WayIn::SignInAgain => (
            say::connections::sign_in_needed().to_owned(),
            Way::SignInTo(tool),
        ),
        WayIn::Install => (absent(), Way::Run(Errand::InstallForge(tool.kind()?))),
        WayIn::Download => (absent(), Way::HowToInstall(tool.is_installed_from())),
    })
}

pub(super) fn of_a_tool(tool: Tool, connections: &Connections, way_in: Option<WayIn>) -> Told {
    let told = |aside: Option<String>, state, way: Option<Way>| Told {
        name: tool.name().to_owned(),
        aside,
        state,
        tone: tone_of(way.as_ref()),
        way,
        ..Told::default()
    };
    let quiet = |said: &str| Some(said.to_owned());
    if connections.is_looking() {
        return told(quiet(say::connections::checking()), None, None);
    }
    let reach = connections.reach(tool);
    let is_stuck = matches!(reach, None | Some(Reach::Lacks(_)));
    let known = way_in.filter(|_| is_stuck);
    if let Some((aside, way)) = known.and_then(|way_in| on_the_road(tool, way_in)) {
        return told(Some(aside), None, Some(way));
    }
    match reach {
        None => Told {
            unseen: Some(say::connections::not_checked()),
            ..told(
                None,
                None,
                connections.can_look_around().then_some(Way::Look),
            )
        },
        Some(Reach::Connected(account)) => {
            let account = Some(account.clone()).filter(|account| !account.is_empty());
            told(account, Some(say::connections::connected()), None)
        }
        Some(Reach::Runs) => told(None, Some(say::connections::runs()), None),
        Some(Reach::Lacks(lack)) => {
            let (aside, way) = lacks(tool, lack);
            let told = told(Some(aside), None, way);
            match lack {
                Lack::NoProgram | Lack::NotRunning | Lack::TimedOut | Lack::Offline => told,
                _ if told.tone == Tone::Waits => told,
                _ => Told {
                    tone: Tone::Wrong,
                    ..told
                },
            }
        }
    }
}

fn lacks(tool: Tool, lack: &Lack) -> (String, Option<Way>) {
    let said = match lack {
        Lack::NoProgram => say::connections::is_not_on_this_mac(tool.program()),
        Lack::NotRunning => say::connections::is_not_running().to_owned(),
        Lack::NoSignIn | Lack::SignInExpired => say::connections::sign_in_needed().to_owned(),
        Lack::TimedOut => say::connections::took_too_long().to_owned(),
        Lack::Offline => say::connections::no_network().to_owned(),
        _ => say::connections::does_not_answer().to_owned(),
    };
    let way = match lack.remedy() {
        Some(Remedy::Install) => Some(Way::HowToInstall(tool.is_installed_from())),
        Some(Remedy::SignIn | Remedy::SignInAgain) if tool != Tool::Docker => {
            Some(Way::SignInTo(tool))
        }
        _ => Some(Way::CheckAgain),
    };
    (said, way)
}

pub(super) fn stands(server: &McpServer) -> (&'static str, Option<Way>) {
    match server.standing {
        Standing::Connected => (say::connections::connected(), None),
        Standing::NeedsSignIn => (
            say::connections::sign_in_needed(),
            Some(Way::SignIn(server.name.clone())),
        ),
        Standing::DoesNotAnswer => (say::connections::does_not_answer(), Some(Way::CheckAgain)),
        Standing::WaitsForApproval => (
            say::connections::waits_for_your_approval(),
            Some(Way::OpenTerminal),
        ),
        Standing::IsNotTrusted => (
            say::connections::folder_is_not_trusted(),
            Some(Way::OpenTerminal),
        ),
        Standing::IsOff => (say::connections::is_off(), None),
        Standing::IsBlocked => (say::connections::blocked_by_your_organization(), None),
        Standing::HasNoAddress => (say::connections::no_address(), None),
    }
}

pub(super) fn of_a_server(server: &McpServer) -> Told {
    let (word, way) = stands(server);
    let is_well = server.standing == Standing::Connected;
    let place = Some(server.place.clone()).filter(|place| !place.is_empty());
    Told {
        name: match server.known {
            Some(known) => known.name().to_owned(),
            None => server.name.clone(),
        },
        aside: (!is_well).then(|| word.to_owned()).or(place),
        unseen: None,
        state: is_well.then_some(word),
        tone: sign(server.standing).1,
        way,
        detail: server.detail.clone(),
    }
}

pub(super) fn of_a_known(
    known: Known,
    project: Option<ProjectId>,
    connections: &Connections,
) -> Told {
    let told = |aside: &'static str, way| Told {
        name: known.name().to_owned(),
        aside: Some(aside.to_owned()),
        way,
        ..Told::default()
    };
    let checked = project.and_then(|project| connections.checked(project));
    if project.is_some_and(|project| connections.is_checking(project)) {
        return told(say::connections::checking(), None);
    }
    let Some(servers) = checked.and_then(|checked| checked.servers.as_ref().ok()) else {
        let way = project.map(|_| Way::Connect(known));
        return Told {
            name: known.name().to_owned(),
            unseen: Some(say::connections::not_checked()),
            way,
            ..Told::default()
        };
    };
    match servers.of_the(known) {
        Some(server) => of_a_server(server),
        None => told(say::connections::not_connected(), Some(Way::Connect(known))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(standing: Standing) -> McpServer {
        McpServer {
            name: "claude.ai Linear".to_owned(),
            place: "mcp.linear.app".to_owned(),
            known: Some(Known::Linear),
            standing,
            transport: None,
            detail: None,
        }
    }

    #[test]
    fn each_state_has_its_word_and_its_way() {
        let connected = of_a_server(&server(Standing::Connected));
        assert_eq!(connected.name, "Linear");
        assert_eq!(connected.aside.as_deref(), Some("mcp.linear.app"));
        assert_eq!((connected.state, connected.way), (Some("Connected"), None));
        let sign_in = of_a_server(&server(Standing::NeedsSignIn));
        assert_eq!(sign_in.aside.as_deref(), Some("Sign in needed"));
        let way = Some(Way::SignIn("claude.ai Linear".to_owned()));
        assert_eq!(sign_in.way, way, "it is signed in by its own name");
        assert_eq!(connected.tone, Tone::Well);
        assert_eq!(sign_in.tone, Tone::Waits);
        assert_eq!(of_a_server(&server(Standing::IsOff)).way, None);
    }

    #[test]
    fn what_a_program_lacks_leads_to_one_step() {
        let (said, way) = lacks(Tool::GitLab, &Lack::NoProgram);
        assert_eq!(said, "glab is not on this Mac");
        assert!(matches!(way, Some(Way::HowToInstall(_))));
        let (_, way) = lacks(Tool::GitHub, &Lack::NoSignIn);
        assert_eq!(way, Some(Way::SignInTo(Tool::GitHub)));
        let (_, way) = lacks(Tool::Docker, &Lack::NotRunning);
        assert_eq!(way, Some(Way::CheckAgain));
    }

    #[test]
    fn before_a_check_nothing_is_claimed() {
        let mut connections = Connections::default();
        let github = of_a_tool(Tool::GitHub, &connections, None);
        assert_eq!((github.aside, github.unseen), (None, Some("not checked")));
        assert_eq!(github.way, None, "no button that does nothing");
        connections.may_look_around();
        let github = of_a_tool(Tool::GitHub, &connections, None);
        assert_eq!(github.way, Some(Way::Look), "the row leads somewhere");
        let github = of_a_tool(Tool::GitHub, &connections, Some(WayIn::SignIn));
        assert_eq!(github.aside.as_deref(), Some("Sign in needed"));
        assert_eq!(github.way, Some(Way::SignInTo(Tool::GitHub)));
        assert_eq!(github.tone, Tone::Waits, "a tool waits as loud as a server");
        let project = Some(ProjectId::new());
        let linear = of_a_known(Known::Linear, project, &connections);
        assert_eq!(linear.way, Some(Way::Connect(Known::Linear)));
    }
}
