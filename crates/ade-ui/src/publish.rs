use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::input::InputState;
use gpui_kit::{App, AppContext as _, Entity, Window};

use crate::cockpit::{Cockpit, GitAction};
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

pub(crate) fn confirm(
    branch: &str,
    action: GitAction,
    window: &mut Window,
    cx: &mut App,
    pushes: impl Fn(GitAction, &mut App) + 'static,
) {
    let opens = action == GitAction::OpenPr;
    let question = Question {
        title: say::publish::push_to_origin(branch).into(),
        note: if opens {
            say::publish::browser_then_opens_new()
        } else {
            say::publish::everybody_who_may_read()
        }
        .into(),
        answer: if opens {
            say::publish::push_and_open()
        } else {
            say::publish::push()
        },
        weight: Weight::Usual,
    };
    ask(question, window, cx, move |_, cx| {
        pushes(action.clone(), cx)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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
