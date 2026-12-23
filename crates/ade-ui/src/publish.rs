use ade_core::SessionId;
use gpui_kit::component::input::InputState;
use gpui_kit::{App, AppContext as _, Entity, Window};

use crate::cockpit::{Cockpit, GitAction};
use crate::dialogs::{Naming, Question, Weight, ask, ask_for_name};

const EXAMPLE: &str = "https://github.com/you/project.git";
const WHOSE: &str = "Ada Lovelace";
const WHERE: &str = "ada@example.com";
const PUSH_NOTE: &str = "Everybody who may read the repository sees the commits then.";
const OPEN_PR_NOTE: &str = "The browser then opens a new pull request.";

fn blank(placeholder: &'static str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
}

pub(crate) fn add_server(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    before: Option<String>,
    window: &mut Window,
    cx: &mut App,
) {
    let cockpit = cockpit.clone();
    let naming = Naming {
        title: match before {
            Some(_) => "Address of the repository",
            None => "Address of an empty repository",
        },
        answer: match before {
            Some(_) => "Change and push",
            None => "Add and push",
        },
        field: cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(EXAMPLE)
                .default_value(before.unwrap_or_default())
        }),
    };
    ask_for_name(naming, window, cx, move |address, _, cx| {
        if address.trim().is_empty() {
            return;
        }
        let action = GitAction::SetServer(address.trim().to_owned());
        cockpit.update(cx, |cockpit, cx| cockpit.git_act(session, action, cx));
    });
}

pub(crate) fn introduce(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    then: Option<Box<GitAction>>,
    window: &mut Window,
    cx: &mut App,
) {
    let cockpit = cockpit.clone();
    let naming = Naming {
        title: "Your name in commits",
        field: blank(WHOSE, window, cx),
        answer: "Next",
    };
    ask_for_name(naming, window, cx, move |name, window, cx| {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        let (cockpit, then) = (cockpit.clone(), then.clone());
        let naming = Naming {
            title: "Your email in commits",
            field: blank(WHERE, window, cx),
            answer: "Save",
        };
        ask_for_name(naming, window, cx, move |email, _, cx| {
            if email.trim().is_empty() {
                return;
            }
            let action = GitAction::Introduce {
                name: name.clone(),
                email: email.trim().to_owned(),
                then: then.clone(),
            };
            cockpit.update(cx, |cockpit, cx| cockpit.git_act(session, action, cx));
        });
    });
}

pub(crate) fn confirm(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    branch: &str,
    action: GitAction,
    window: &mut Window,
    cx: &mut App,
) {
    let opens = action == GitAction::OpenPr;
    let question = Question {
        title: format!("Push {branch} to origin?").into(),
        note: if opens { OPEN_PR_NOTE } else { PUSH_NOTE }.into(),
        answer: if opens { "Push and open" } else { "Push" },
        weight: Weight::Usual,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        let action = action.clone();
        cockpit.update(cx, |cockpit, cx| cockpit.git_act(session, action, cx));
    });
}
