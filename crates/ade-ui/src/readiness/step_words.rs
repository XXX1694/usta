use ade_bridge::readiness::Step;
use ade_words as say;

pub(super) fn title(step: Step) -> &'static str {
    match step {
        Step::Install => say::readiness::install_claude_code(),
        Step::Update => say::readiness::update_claude_code(),
        Step::SignIn | Step::SignInToConsole => say::readiness::sign_in_to_claude(),
    }
}

pub(super) fn to_do(step: Step) -> &'static str {
    match step {
        Step::Install | Step::Update => title(step),
        Step::SignIn | Step::SignInToConsole => say::readiness::go_on_in_your(),
    }
}

pub(super) fn under_way(step: Step) -> &'static str {
    match step {
        Step::Install | Step::Update => say::readiness::it_shows_no_progress(),
        Step::SignIn | Step::SignInToConsole => say::readiness::sign_in_to_claude_there(),
    }
}

pub(super) fn checking(step: Step) -> &'static str {
    match step {
        Step::Install => say::readiness::checking_that_it_starts_dots(),
        Step::Update => say::readiness::checking_new_version_dots(),
        Step::SignIn | Step::SignInToConsole => {
            say::readiness::checking_that_you_are_signed_in_dots()
        }
    }
}

pub(super) fn unfinished(step: Step) -> &'static str {
    match step {
        Step::Install => say::readiness::claude_code_is_not(),
        Step::Update => say::readiness::claude_code_was_not(),
        Step::SignIn | Step::SignInToConsole => say::readiness::you_are_not_signed(),
    }
}
