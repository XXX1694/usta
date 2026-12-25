mod scenes;
mod strangers;

use std::time::{Duration, Instant};

use ade_core::guard::{self, Guard, Kind};
use ade_core::wish::{self, Act, Consequence, Weight, Wish};
use ade_words::{Tongue, here};

use crate::own_process::ran_in_its_own_process;

const COMMANDS: &str = include_str!("commands.tsv");
const OWN: &str = "work";

fn spelled(row: &str) -> String {
    let mut signs = row.chars().peekable();
    let mut text = String::new();
    while let Some(sign) = signs.next() {
        match (sign, signs.peek()) {
            ('\\', Some('n')) => {
                signs.next();
                text.push('\n');
            }
            ('\\', Some('\\')) => {
                signs.next();
                text.push('\\');
            }
            _ => text.push(sign),
        }
    }
    text
}

fn guarded(command: &str) -> Wish {
    let guard = guard::asks(command, Some(OWN)).unwrap_or_else(|| panic!("{command}"));
    wish::of(command).guarded(guard)
}

fn wants(command: &str, tongue: Tongue) -> String {
    let _here = here(tongue);
    let wish = guarded(command);
    let follows: Vec<&str> = wish
        .consequences()
        .into_iter()
        .map(Consequence::said)
        .collect();
    format!("{}. {}", wish.wants(), follows.join(" "))
}

#[test]
fn every_command_of_the_table_is_asked_about_or_left_alone() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for row in COMMANDS.lines() {
        let (wanted, command) = row.split_once('\t').unwrap();
        let command = spelled(command);
        let found = guard::asks(&command, Some(OWN));
        let told = match found.as_ref().map(|guard| guard.kind) {
            Some(Kind::Final) => "final",
            Some(Kind::Server) => "server",
            Some(Kind::Foreign) => "foreign",
            None => "quiet",
        };
        if told != wanted {
            wrong.push(format!("{command:?}\n  {told}, wanted {wanted}: {found:?}"));
        }
        count += 1;
    }
    assert!(count > 180, "{count}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_card_says_what_will_happen_and_where() {
    for (command, en, ru) in [
        (
            "cd app && gh pr merge 5",
            "Wants to merge a pull request. This cannot be undone.",
            "Хочет слить PR. Вернуть будет нельзя.",
        ),
        (
            "sh -c 'gh release create v1'",
            "Wants to publish a release. People may see this at once.",
            "Хочет опубликовать выпуск. Это сразу могут увидеть люди.",
        ),
        (
            "ssh ops@harbor-web 'sudo systemctl restart harbor.service'",
            "Wants to restart harbor on harbor-web. This changes a server, not this Mac.",
            "Хочет перезапустить harbor на harbor-web. Это изменит сервер, а не этот Mac.",
        ),
        (
            "ssh harbor-web <<'EOF'\nreboot\nEOF",
            "Wants to run a command on harbor-web. This changes a server, not this Mac.",
            "Хочет выполнить команду на harbor-web. Это изменит сервер, а не этот Mac.",
        ),
        (
            "rsync -az dist/ ops@harbor-web:/srv",
            "Wants to copy files to harbor-web. This changes a server, not this Mac.",
            "Хочет скопировать файлы на harbor-web. Это изменит сервер, а не этот Mac.",
        ),
        (
            "npx vercel --prod",
            "Wants to deploy to production. People may see this at once.",
            "Хочет выкатить на production. Это сразу могут увидеть люди.",
        ),
        (
            "RAILS_ENV=production rails db:migrate",
            "Wants to change the structure of a database. This changes a server, not this Mac.",
            "Хочет изменить структуру базы данных. Это изменит сервер, а не этот Mac.",
        ),
    ] {
        assert_eq!(wants(command, Tongue::English), en, "{command}");
        assert_eq!(wants(command, Tongue::Russian), ru, "{command}");
    }
}

#[test]
fn the_more_dangerous_of_two_leads_and_nothing_of_it_is_allowed_for_good() {
    let wish = guarded("ssh h reboot && gh pr merge 5");
    assert_eq!(wish.guard(), Some(Kind::Final));
    assert_eq!(wish.acts().first(), Some(&Act::MergePullRequest));
    for command in [
        "ssh h",
        "ssh h reboot",
        "manage.py migrate --settings=a.production",
    ] {
        let wish = guarded(command);
        assert_eq!(wish.weight(), Weight::Final, "{command}");
        assert!(!wish.may_be_allowed_for_good(), "{command}");
        let kept = serde_json::to_string(&wish).unwrap();
        assert_eq!(serde_json::from_str::<Wish>(&kept).unwrap(), wish);
    }
    let alone = wish::of("gh pr merge 5");
    assert_eq!(alone.guard(), None);
    assert!(!serde_json::to_string(&alone).unwrap().contains("guard"));
}

#[test]
fn a_forced_push_is_left_alone_only_on_the_branch_of_the_session() {
    let act = |command: &str, own: Option<&str>| guard::asks(command, own).map(|guard| guard.act);
    for command in [
        "git push -f",
        "git push --force origin work",
        "git push origin +HEAD:refs/heads/work",
        "git push --force-with-lease=work origin HEAD",
    ] {
        assert_eq!(act(command, Some("work")), None, "{command}");
        assert_eq!(act(command, None), Some(Act::OverwriteBranch), "{command}");
    }
    let everything = act("git push --force --all origin", Some("work"));
    assert_eq!(everything, Some(Act::OverwriteBranch));
}

#[test]
fn the_longest_command_is_judged_at_once() {
    let deep = "sh -c ".repeat(5_000);
    let long = "echo a; ".repeat(30_000);
    for command in [
        deep,
        long,
        "$(".repeat(20_000),
        "ssh h 'cat a; ".repeat(4_000),
    ] {
        let begun = Instant::now();
        let _ = guard::asks(&command, None);
        assert!(begun.elapsed() < Duration::from_secs(5));
    }
}

#[test]
fn the_guard_is_on_until_the_person_turns_it_off() {
    if ran_in_its_own_process() {
        return;
    }
    assert!(guard::is_on());
    guard::turn(false);
    assert!(!guard::is_on());
}

#[test]
fn a_guard_stands_before_the_other_deeds_of_the_command() {
    let guard = Guard {
        kind: Kind::Final,
        act: Act::DeleteContainers,
    };
    let _here = here(Tongue::English);
    let wish = wish::of("npm test && docker rm -f web").guarded(guard);
    assert_eq!(
        wish.wants(),
        "Wants to delete a container and run the tests"
    );
}
