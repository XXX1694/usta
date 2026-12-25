use std::time::Duration;

use ade_core::{Lack, Program, ProgramError, Remedy};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};

const LONG: Duration = Duration::from_secs(60);

fn heard(tool: &str, says: Says) -> Lack {
    let room = TempDir::new().unwrap();
    let pretend = Pretend::within(room.path());
    let tool = pretend.tool(tool).on(&[], says).ready();
    let asked = Program::at(tool).unattended().asked(&["pr", "view"], LONG);
    asked.expect_err("it does not work")
}

#[test]
fn gh_without_a_sign_in_asks_for_one() {
    let told = "To get started with GitHub CLI, please run:  gh auth login";
    let lack = heard("gh", Says::failed(4, told));
    assert_eq!(lack, Lack::NoSignIn);
    assert_eq!(lack.remedy(), Some(Remedy::SignIn));
    assert!(!lack.may_pass());
    let other = heard("docker", Says::failed(4, "no such service"));
    assert_eq!(other, Lack::Said("no such service".to_owned()));
}

#[test]
fn a_sign_in_that_ran_out_asks_for_a_new_one() {
    let told = "HTTP 401: Bad credentials (https://api.github.com/graphql)";
    let lack = heard("gh", Says::failed(1, told));
    assert_eq!(lack, Lack::SignInExpired);
    assert_eq!(lack.remedy(), Some(Remedy::SignInAgain));
}

#[test]
fn no_network_keeps_what_is_known_and_offers_nothing_to_press() {
    for told in [
        "Post \"https://api.github.com/graphql\": dial tcp 127.0.0.1:9: connect: connection refused",
        "error connecting to api.github.com\ncheck your internet connection",
        "Get \"https://api.github.com/user\": proxyconnect tcp: i/o timeout",
        "dial tcp: lookup api.github.com: no such host",
    ] {
        let lack = heard("gh", Says::failed(1, told));
        assert_eq!(lack, Lack::Offline, "{told}");
        assert_eq!(lack.remedy(), None);
        assert!(lack.may_pass());
    }
}

#[test]
fn both_phrases_of_a_docker_that_does_not_run_are_known() {
    for told in [
        "failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is \
         correct and if the daemon is running: dial unix /var/run/docker.sock: connect: no such file",
        "Cannot connect to the Docker daemon at tcp://127.0.0.1:2375. Is the docker daemon running?",
    ] {
        let lack = heard("docker", Says::failed(1, told));
        assert_eq!(lack, Lack::NotRunning, "{told}");
        assert_eq!(lack.remedy(), Some(Remedy::Start));
    }
}

#[test]
fn a_program_that_is_not_there_and_one_that_hangs_are_two_things() {
    let gone = Program::at("/nowhere/gh").asked(&["pr"], LONG);
    assert_eq!(gone, Err(Lack::NoProgram));
    let room = TempDir::new().unwrap();
    let pretend = Pretend::within(room.path());
    let slow = pretend.tool("gh").on(&[], Says::hangs()).ready();
    let slow = Program::at(slow).asked(&["pr"], Duration::from_millis(500));
    assert_eq!(slow, Err(Lack::TimedOut));
    let given_up = Lack::from(ProgramError::GivenUp("gh pr".to_owned()));
    assert_eq!(given_up, Lack::Said("gh pr was given up".to_owned()));
}

#[test]
fn other_words_come_short_and_without_keys() {
    let key = format!("ghp_{}", "a1B2".repeat(9));
    let told = format!("token {key} was refused\u{1b}[0m {}", "x".repeat(900));
    let Lack::Said(said) = heard("gh", Says::failed(1, &told)) else {
        panic!("nobody knows these words");
    };
    assert!(!said.contains(&key), "{said}");
    assert!(!said.contains('\u{1b}'));
    assert_eq!(said.chars().count(), 300);
    let silent = heard("gh", Says::failed(1, ""));
    assert_eq!(silent, Lack::Said("no output".to_owned()));
}
