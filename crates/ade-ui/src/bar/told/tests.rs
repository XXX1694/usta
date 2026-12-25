use ade_core::{DiffStat, SessionId};
use ade_words::{Tongue, said_in};

use super::row;
use crate::bar::cell::{Cell, Row, Sign, Turn, What};
use crate::bar::facts::{
    Agents, Branch, Chat, Checked, Checks, Context, Facts, Fares, Goes, InTheWay, Limit, Limits,
    Port, Pr, Queue, Reading, Server, Services, Spot,
};
use crate::release::Offered;

fn chat(branch: Option<Branch>, changes: Option<DiffStat>) -> Facts {
    Facts {
        chat: Some(Chat {
            branch,
            changes,
            ..Chat::untold(SessionId::new())
        }),
        ..Facts::default()
    }
}

fn cell_of(row: &Row, what: What) -> Option<Cell> {
    row.cells().find(|cell| cell.what == what).cloned()
}

fn said(facts: &Facts, what: What) -> [Option<Cell>; 2] {
    let in_a_tongue = |tongue| said_in(tongue, || cell_of(&row(facts, true), what));
    [Tongue::English, Tongue::Russian].map(in_a_tongue)
}

fn shown(facts: &Facts, what: What) -> [String; 2] {
    said(facts, what).map(|cell| cell.map(|cell| cell.shown()).unwrap_or_default())
}

fn on_a_branch(ahead: u32, behind: u32, stands: Server) -> Facts {
    let branch = Branch {
        name: "feature/uneven-splits".to_owned(),
        ahead,
        behind,
        stands,
    };
    chat(Some(branch), None)
}

#[test]
fn nothing_to_say_leaves_the_gear_and_the_version() {
    let facts = Facts {
        version: "0.7.0".to_owned(),
        ..Facts::default()
    };
    let row = row(&facts, true);
    let all: Vec<What> = row.cells().map(|cell| cell.what).collect();
    assert_eq!(all, [What::Settings, What::Version]);
    assert_eq!(row.left[0].spoken, "Settings");
    assert_eq!(row.right[0].shown(), "0.7.0");
    assert_eq!(row.right[0].spoken, "Usta 0.7.0");
}

#[test]
fn a_branch_says_what_was_not_sent_and_what_is_new_there() {
    let facts = on_a_branch(1, 2, Server::HasIt);
    assert_eq!(
        shown(&facts, What::Branch),
        ["feature/uneven-splits ↑1 ↓2"; 2]
    );
    let [english, russian] = said(&facts, What::Branch).map(Option::unwrap);
    assert!(english.runs[0].gives_way && !english.runs[1].gives_way);
    assert_eq!(english.tip[1], "1 commit not pushed, 2 new on the server");
    assert_eq!(russian.tip[1], "1 коммит не отправлен, 2 новых на сервере");
    assert_eq!(
        russian.spoken,
        "Ветка feature/uneven-splits, 1 коммит не отправлен, 2 новых на сервере"
    );
    for (stands, told) in [
        (Server::HasIt, Some("Same as on the server")),
        (Server::WithoutIt, Some("Not on the server yet")),
        (Server::Nowhere, None),
    ] {
        let facts = on_a_branch(0, 0, stands);
        let [english, _] = said(&facts, What::Branch).map(Option::unwrap);
        assert_eq!(english.shown(), "feature/uneven-splits");
        assert_eq!(english.tip.get(1).map(String::as_str), told);
    }
}

#[test]
fn edits_are_files_and_lines_and_a_clean_folder_says_nothing() {
    let stat = |files, added, removed| {
        let stat = DiffStat {
            added,
            removed,
            files,
        };
        chat(None, Some(stat))
    };
    let facts = stat(3, 61, 9);
    let told = shown(&facts, What::Changes);
    assert_eq!(told, ["3 files +61 −9", "3 файла +61 −9"]);
    let [english, russian] = said(&facts, What::Changes).map(Option::unwrap);
    assert_eq!(english.tip, ["Not committed: 3 files"]);
    assert_eq!(english.spoken, "Changes, 3 files, 61 added, 9 removed");
    assert_eq!(russian.spoken, "Правки, 3 файла, добавлено 61, удалено 9");
    let only_new = shown(&stat(1, 40, 0), What::Changes);
    assert_eq!(only_new, ["1 file +40", "1 файл +40"]);
    assert_eq!(said(&chat(None, None), What::Changes), [None, None]);
}

fn agents(working: usize, waiting: usize, waits_out_of_sight: bool) -> Facts {
    let named = |what: &str, many: usize| (1..=many).map(|at| format!("{what} {at}")).collect();
    Facts {
        agents: Agents {
            working: named("Work", working),
            waiting: named("Ask", waiting),
            waits_out_of_sight,
        },
        ..chat(None, None)
    }
}

#[test]
fn agents_say_who_works_and_who_waits() {
    let facts = agents(3, 1, true);
    let told = shown(&facts, What::Agents);
    assert_eq!(told, ["3 working 1 needs you", "3 работают 1 ждёт вас"]);
    let [_, russian] = said(&facts, What::Agents).map(Option::unwrap);
    assert_eq!(russian.spoken, "3 работают, 1 ждёт вас");
    assert_eq!(russian.tip[0], "Ask 1: ждёт вас");
    assert!(!russian.runs[0].is_bright && russian.runs[1].is_bright);
    assert_eq!(russian.runs[1].sign, Some(Sign::Waits));
    let (turn, shorter) = russian.shorter.unwrap();
    assert_eq!(
        (turn, shorter[0].text.as_str()),
        (Turn::WhoWorks, "1 ждёт вас")
    );

    let [own, _] = said(&agents(0, 1, false), What::Agents).map(Option::unwrap);
    assert_eq!(own.runs[0].sign, None, "the open chat shows its own amber");
    assert!(own.shorter.is_none());
    assert_eq!(said(&agents(0, 0, false), What::Agents), [None, None]);
}

#[test]
fn a_crowd_is_named_up_to_five() {
    let [english, russian] = said(&agents(9, 2, true), What::Agents).map(Option::unwrap);
    assert_eq!(english.tip.len(), 6);
    assert_eq!(english.tip[5], "and 6 more");
    assert_eq!(russian.tip[5], "и ещё 6");
}

#[test]
fn on_home_the_count_stands_where_the_chat_would() {
    let mut facts = agents(2, 0, false);
    let in_a_chat = row(&facts, true);
    assert!(in_a_chat.right.iter().any(|cell| cell.what == What::Agents));
    facts.chat = None;
    let at_home = row(&facts, true);
    assert_eq!(at_home.left[1].what, What::Agents);
    assert!(at_home.right.iter().all(|cell| cell.what != What::Agents));
}

fn limits(five_hours: Option<u8>, week: Option<u8>, resets: Option<&str>) -> Facts {
    let of = |percent: Option<u8>| {
        Some(Limit {
            percent: percent?,
            resets: resets.map(str::to_owned),
        })
    };
    Facts {
        limits: Limits {
            five_hours: of(five_hours),
            week: of(week),
        },
        ..Facts::default()
    }
}

#[test]
fn both_limits_stand_until_one_is_nearly_spent() {
    let calm = limits(Some(41), Some(12), Some("15:45"));
    let told = shown(&calm, What::Plan);
    assert_eq!(told, ["5h 41%, week 12%", "5\u{a0}ч 41%, неделя 12%"]);
    let [english, _] = said(&calm, What::Plan).map(Option::unwrap);
    assert!(!english.runs[0].is_bright);
    assert_eq!(english.shorter.unwrap().1[0].text, "5h 41%");
    assert_eq!(
        english.tip,
        [
            "41% of the 5-hour limit, resets 15:45",
            "12% of the weekly limit, resets 15:45"
        ]
    );
    let near = limits(Some(93), Some(12), Some("15:45"));
    let told = shown(&near, What::Plan);
    assert_eq!(told, ["5h 93%, until 15:45", "5\u{a0}ч 93%, до 15:45"]);
    let [english, _] = said(&near, What::Plan).map(Option::unwrap);
    assert!(english.runs[0].is_bright);
    let [spent, _] = said(&limits(Some(100), None, Some("02:10")), What::Plan).map(Option::unwrap);
    assert!(!spent.runs[0].is_bright, "only time helps");
}

#[test]
fn the_fuller_limit_is_the_one_that_stays() {
    let [english, russian] = said(&limits(Some(12), Some(18), None), What::Plan);
    let short = |cell: Option<Cell>| cell.unwrap().shorter.unwrap().1[0].text.clone();
    assert_eq!([short(english), short(russian)], ["Week 18%", "Неделя 18%"]);
    let alone = shown(&limits(None, Some(49), None), What::Plan);
    assert_eq!(
        alone,
        ["Week 49%", "Неделя 49%"],
        "nobody told of the other"
    );
    assert_eq!(said(&limits(None, None, None), What::Plan), [None, None]);
}

#[test]
fn a_new_version_is_a_bright_verb() {
    let facts = Facts {
        version: "0.7.0".to_owned(),
        offered: Some(Offered {
            text: "Update to 0.7.1".to_owned(),
            shorter: Some("Update".to_owned()),
            spoken: "Usta 0.7.1, New version".to_owned(),
            why: None,
        }),
        ..Facts::default()
    };
    let [cell, _] = said(&facts, What::Version).map(Option::unwrap);
    assert!(cell.runs[0].is_bright);
    assert_eq!(cell.runs[0].sign, Some(Sign::Feather));
    assert_eq!(cell.shorter.unwrap().0, Turn::LongWords);
}

fn in_the_chat(tell: impl FnOnce(&mut Chat)) -> Facts {
    let mut facts = chat(None, None);
    if let Some(chat) = &mut facts.chat {
        tell(chat);
    }
    facts
}

fn checked(stand: Checked, line: Option<&str>) -> Facts {
    let sentence = line.and_then(|line| line.split(". ").next());
    in_the_chat(|chat| {
        chat.checks = Some(Checks {
            stand,
            sentence: sentence.map(|told| told.trim_end_matches('.').to_owned()),
            line: line.map(str::to_owned),
        });
    })
}

#[test]
fn checks_are_quiet_until_one_falls() {
    for (stand, told) in [
        (Checked::Going, ["Checking", "Проверяет"]),
        (Checked::Passed, ["Checks passed", "Проверки прошли"]),
        (Checked::Unknown, ["Not checked", "Не проверено"]),
        (Checked::Failed(2), ["2 failed", "2 не прошли"]),
    ] {
        let facts = checked(stand, None);
        assert_eq!(shown(&facts, What::Checks), told);
        let [cell, _] = said(&facts, What::Checks).map(Option::unwrap);
        let fell = matches!(stand, Checked::Failed(_));
        assert_eq!(cell.runs[0].is_bright, fell, "{stand:?}");
        assert_eq!(cell.runs[0].sign.is_some(), fell);
        assert_eq!(cell.goes.is_none(), fell, "what fell never leaves");
    }
    let facts = checked(
        Checked::Passed,
        Some("Tests passed. Nothing changed since."),
    );
    let [cell, _] = said(&facts, What::Checks).map(Option::unwrap);
    assert_eq!(cell.shown(), "Tests passed");
    assert_eq!(cell.spoken, "Tests passed. Nothing changed since.");
}

#[test]
fn a_pr_that_goes_by_itself_leaves_and_a_broken_one_keeps_its_name() {
    let pr = |stands, line: &str| {
        in_the_chat(|chat| {
            chat.pr = Some(Pr {
                name: "PR 42".to_owned(),
                line: line.to_owned(),
                tip: line.to_owned(),
                stands,
            });
        })
    };
    let [calm, _] = said(&pr(Fares::Calm, "PR 42, checks: 3 of 7"), What::Pr).map(Option::unwrap);
    assert_eq!(calm.goes, Some(Turn::CalmPr));
    let [broken, _] =
        said(&pr(Fares::Broken, "PR 42: 1 check failed"), What::Pr).map(Option::unwrap);
    assert_eq!(broken.runs[0].sign, Some(Sign::Failed));
    let (turn, runs) = broken.shorter.unwrap();
    assert_eq!((turn, runs[0].text.as_str()), (Turn::WordsOfThePr, "PR 42"));
    assert_eq!(runs[0].sign, Some(Sign::Failed));
}

#[test]
fn the_context_is_bright_when_it_fills_up() {
    let of = |percent| {
        in_the_chat(|chat| {
            chat.context = Some(Context {
                percent,
                tokens: "86k of 200k tokens".to_owned(),
            });
        })
    };
    assert_eq!(
        shown(&of(43), What::Context),
        ["Context 43%", "Контекст 43%"]
    );
    let [calm, _] = said(&of(43), What::Context).map(Option::unwrap);
    assert!(!calm.runs[0].is_bright && calm.goes == Some(Turn::Context));
    let [full, _] = said(&of(70), What::Context).map(Option::unwrap);
    assert!(full.runs[0].is_bright && full.goes.is_none());
}

#[test]
fn the_queue_says_how_many_or_what_holds_it() {
    let of = |goes| Facts {
        queue: Some(Queue {
            tasks: 5,
            goes,
            told: "Paused.".to_owned(),
            next: Some("Trip export".to_owned()),
        }),
        ..limits(Some(100), None, Some("02:10"))
    };
    let going = of(Goes::On);
    let told = shown(&going, What::Queue);
    assert_eq!(told, ["5 in the queue", "5 в очереди"]);
    let [cell, _] = said(&going, What::Queue).map(Option::unwrap);
    assert_eq!(cell.tip, ["Next: Trip export"]);
    let paused = shown(&of(Goes::Paused), What::Queue);
    assert_eq!(paused, ["Queue paused", "Очередь на паузе"]);
    let held = of(Goes::Until("02:10".to_owned()));
    let told = shown(&held, What::Queue);
    assert_eq!(told, ["Queue waits until 02:10", "Очередь ждёт до 02:10"]);
    let limit = shown(&held, What::Plan);
    assert_eq!(limit, ["5h 100%", "5\u{a0}ч 100%"], "the time is said once");
}

#[test]
fn services_and_the_port_are_told_beside_the_machine() {
    let facts = Facts {
        services: Some(Services {
            up: 3,
            all: 4,
            down: vec!["storage".to_owned()],
            is_trouble: true,
        }),
        ..in_the_chat(|chat| {
            chat.port = Some(Port {
                number: 5173,
                place: "localhost:5173".to_owned(),
            });
        })
    };
    let told = shown(&facts, What::Services);
    assert_eq!(told, ["3 of 4 services", "3 из 4 служб"]);
    let [fell, _] = said(&facts, What::Services).map(Option::unwrap);
    assert!(fell.runs[0].is_bright && fell.goes.is_none());
    assert_eq!(fell.tip, ["Not running: storage"]);
    assert_eq!(shown(&facts, What::Port), [":5173"; 2]);
}

#[test]
fn an_open_file_says_its_errors_and_its_place() {
    let reading = |errors| Facts {
        reading: Some(Reading {
            server: Some("rust-analyzer".to_owned()),
            errors,
            first_error: None,
            place: Some(Spot {
                line: 42,
                column: 7,
            }),
            mode: None,
        }),
        ..Facts::default()
    };
    let told = shown(&reading(2), What::Server);
    assert_eq!(told, ["rust-analyzer, 2 errors", "rust-analyzer, 2 ошибки"]);
    assert_eq!(shown(&reading(0), What::Server), ["rust-analyzer"; 2]);
    assert_eq!(shown(&reading(0), What::Place), ["42:7"; 2]);
    let [_, russian] = said(&reading(0), What::Place).map(Option::unwrap);
    assert_eq!(russian.spoken, "Строка 42, столбец 7");
}

#[test]
fn no_connection_is_told_and_a_hidden_bar_keeps_only_faults_of_the_app() {
    let facts = Facts {
        in_the_way: Some(InTheWay::Offline),
        ..Facts::default()
    };
    let told = shown(&facts, What::Fault);
    assert_eq!(told, ["No connection to Claude", "Нет связи с Claude"]);
    assert_eq!(row(&facts, false), Row::default());
}
