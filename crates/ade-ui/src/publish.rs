use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::input::InputState;
use gpui_kit::{App, AppContext as _, Entity, Window};

use crate::cockpit::{Cockpit, GitAction, GitView};
use crate::dialogs::{Naming, Question, Weight, ask, ask_for_name};
use ade_core::veil::without_credentials;

const SCHEME: &str = "://";
const EXAMPLE: &str = "https://github.com/you/project.git";
const WHOSE: &str = "Ada Lovelace";
const WHERE: &str = "ada@example.com";

fn with_its_key(before: Option<&str>, typed: &str) -> String {
    let Some((scheme, place)) = before.and_then(|before| before.split_once(SCHEME)) else {
        return typed.to_owned();
    };
    let host = place.split('/').next().unwrap_or_default();
    let Some((key, host)) = host.rsplit_once('@') else {
        return typed.to_owned();
    };
    let same_place = format!("{scheme}{SCHEME}{host}");
    match typed.strip_prefix(&same_place) {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => {
            format!("{scheme}{SCHEME}{key}@{host}{rest}")
        }
        _ => typed.to_owned(),
    }
}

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
    ask_for_a_server(before, window, cx, move |action, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.git_act(session, action, cx));
    });
}

pub(crate) fn ask_for_a_server(
    before: Option<String>,
    window: &mut Window,
    cx: &mut App,
    pushes: impl Fn(GitAction, &mut App) + 'static,
) {
    let shown = before.as_deref().map(without_credentials);
    let naming = Naming {
        title: match before {
            Some(_) => say::publish::address_of_repository(),
            None => say::publish::address_of_empty_repository(),
        },
        answer: match before {
            Some(_) => say::publish::change_and_push(),
            None => say::publish::add_and_push(),
        },
        field: cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(EXAMPLE)
                .default_value(shown.unwrap_or_default())
        }),
    };
    ask_for_name(naming, window, cx, move |address, _, cx| {
        if address.trim().is_empty() {
            return;
        }
        let address = with_its_key(before.as_deref(), address.trim());
        pushes(GitAction::SetServer(address), cx);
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
        title: say::publish::your_name_in_commits(),
        field: blank(WHOSE, window, cx),
        answer: say::publish::next(),
    };
    ask_for_name(naming, window, cx, move |name, window, cx| {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        let (cockpit, then) = (cockpit.clone(), then.clone());
        let naming = Naming {
            title: say::publish::your_email_in_commits(),
            field: blank(WHERE, window, cx),
            answer: say::common::save(),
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Sends {
    pub(crate) branch: String,
    pub(crate) is_to_github: bool,
    pub(crate) is_there: bool,
}

impl Sends {
    pub(crate) fn of(view: &GitView) -> Self {
        Self {
            branch: view.branch_label(),
            is_to_github: view.goes_to_github(),
            is_there: view.is_on_a_copy_of_its_own() && view.snapshot.ahead == 0,
        }
    }

    fn asks(&self, action: &GitAction) -> Question {
        let there = match self.is_to_github {
            true => say::publish::to_github(),
            false => say::publish::to_the_server(),
        };
        let (title, then, answer) = match (action, self.is_there) {
            (GitAction::OpenPr, true) => (
                say::publish::open_a_new_one_there(),
                None,
                say::publish::open_it(),
            ),
            (GitAction::OpenPr, false) => (
                there,
                Some(say::publish::browser_then_opens_new()),
                say::publish::push_and_open(),
            ),
            _ => (
                there,
                Some(say::publish::everybody_who_may_read()),
                say::publish::push(),
            ),
        };
        let branch = say::publish::the_branch(&self.branch);
        let note = [Some(branch.as_str()), then];
        Question {
            title: title.into(),
            note: note
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ")
                .into(),
            answer,
            weight: Weight::Usual,
        }
    }
}

pub(crate) fn confirm(
    sends: &Sends,
    action: GitAction,
    window: &mut Window,
    cx: &mut App,
    pushes: impl Fn(GitAction, &mut App) + 'static,
) {
    ask(sends.asks(&action), window, cx, move |_, cx| {
        pushes(action.clone(), cx)
    });
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    fn asked(is_to_github: bool, is_there: bool, action: &GitAction) -> [String; 3] {
        let sends = Sends {
            branch: "task/add-matcha".to_owned(),
            is_to_github,
            is_there,
        };
        let asks = said_in(Tongue::Russian, || sends.asks(action));
        [asks.title, asks.note, asks.answer.into()].map(|said| said.to_string())
    }

    #[test]
    fn a_question_names_the_place_and_never_sends_twice() {
        let [title, note, answer] = asked(true, false, &GitAction::Push);
        assert_eq!(title, "Отправить на GitHub?");
        assert!(note.starts_with("Ветка task/add-matcha."), "{note}");
        assert_eq!(answer, "Отправить");
        let [title, ..] = asked(false, false, &GitAction::Push);
        assert_eq!(title, "Отправить на сервер?");
        let there = asked(true, true, &GitAction::OpenPr);
        let page = [
            "Открыть новый PR в браузере?",
            "Ветка task/add-matcha.",
            "Открыть",
        ];
        assert_eq!(there, page, "everything was sent a moment ago");
    }

    #[test]
    fn a_key_in_an_address_is_not_shown_and_not_lost() {
        let before = "https://glpat-x1@gitlab.com/dev/shp.git";
        let shown = without_credentials(before);
        assert_eq!(shown, "https://gitlab.com/dev/shp.git");
        assert_eq!(
            with_its_key(Some(before), "https://gitlab.com/dev/shop.git"),
            "https://glpat-x1@gitlab.com/dev/shop.git"
        );
        for typed in [
            "https://gitlab.com.evil.example/dev/shop.git",
            "https://github.com/dev/shop.git",
            "http://gitlab.com/dev/shop.git",
            "https://other@gitlab.com/dev/shop.git",
            "git@gitlab.com:dev/shop.git",
        ] {
            assert_eq!(with_its_key(Some(before), typed), typed);
            assert_eq!(with_its_key(None, typed), typed);
        }
    }
}
