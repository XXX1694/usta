use ade_core::{DiffStat, SessionId};
use ade_words::{Tongue, said_in};
use gpui_kit::px;

use super::*;
use crate::bar::facts::{
    Agents, Branch, Chat, Checked, Checks, Context, Facts, Fares, Goes, InTheWay, Limit, Limits,
    Port, Pr, Queue, Reading, Server, Services, Spot,
};
use crate::bar::told;
use crate::release::Offered;

const LETTER: f32 = 7.1;
const SIGN: f32 = 20.;

fn wide(cell: &Cell) -> Wide {
    let runs = cell.runs.iter().map(|run| {
        let sign = if run.sign.is_some() { SIGN } else { 0. };
        let letters = run.text.chars().count() as f32 * LETTER;
        let least = if run.gives_way { 40. } else { letters };
        (px(sign + letters), px(sign + least))
    });
    let edges = px(16. + 8. * (cell.runs.len() - 1) as f32);
    let (whole, least) = runs.fold((edges, edges), |(whole, least), run| {
        (whole + run.0, least + run.1)
    });
    Wide { whole, least }
}

fn chat() -> Chat {
    Chat {
        branch: Some(Branch {
            name: "feature/uneven-splits".to_owned(),
            ahead: 1,
            behind: 2,
            stands: Server::HasIt,
        }),
        changes: Some(DiffStat {
            added: 99,
            removed: 10,
            files: 8,
        }),
        checks: Some(Checks {
            stand: Checked::Passed,
            sentence: Some("Тесты прошли".to_owned()),
            line: None,
        }),
        pr: Some(pr(Fares::Calm, "PR 42, проверки: 3 из 7")),
        context: Some(Context {
            percent: 43,
            tokens: String::new(),
        }),
        port: Some(Port {
            number: 5173,
            place: "localhost:5173".to_owned(),
        }),
        ..Chat::untold(SessionId::new())
    }
}

fn pr(stands: Fares, line: &str) -> Pr {
    Pr {
        name: "PR 42".to_owned(),
        line: line.to_owned(),
        tip: String::new(),
        stands,
        tells_checks: false,
    }
}

fn busy() -> Facts {
    let limit = |percent| {
        Some(Limit {
            percent,
            resets: None,
        })
    };
    Facts {
        is_at_home: false,
        is_in_settings: false,
        in_the_way: Some(InTheWay::Offline),
        chat: Some(chat()),
        reading: Some(Reading {
            server: Some("rust-analyzer".to_owned()),
            errors: 2,
            first_error: None,
            place: Some(Spot {
                line: 42,
                column: 7,
            }),
            mode: None,
        }),
        services: Some(Services {
            up: 3,
            all: 4,
            down: vec!["storage".to_owned()],
            is_trouble: false,
        }),
        queue: Some(Queue {
            tasks: 5,
            goes: Goes::On,
            told: String::new(),
            next: None,
        }),
        missed: 0,
        agents: Agents {
            working: vec!["Work".to_owned(); 3],
            waiting: vec!["Ask".to_owned()],
            waits_out_of_sight: true,
        },
        limits: Limits {
            five_hours: limit(41),
            week: limit(12),
            is_beside_a_guest: false,
        },
        version: "0.7.0".to_owned(),
        offered: Some(Offered {
            lead: None,
            text: "Обновить до 0.7.1".to_owned(),
            shorter: Some("Обновить".to_owned()),
            spoken: String::new(),
            why: None,
        }),
    }
}

fn broken() -> Facts {
    let mut facts = busy();
    if let Some(chat) = &mut facts.chat {
        chat.pr = Some(pr(Fares::Broken, "PR 42: не прошла 1\u{a0}проверка"));
        chat.checks = Some(Checks {
            stand: Checked::Failed(2),
            sentence: None,
            line: None,
        });
    }
    facts
}

fn placed(facts: &Facts, room: f32) -> Vec<Placed> {
    let row = said_in(Tongue::Russian, || told::row(facts, true));
    fit(row, px(room), wide)
}

fn at(room: f32) -> Vec<Placed> {
    placed(&busy(), room)
}

fn takes(placed: &[Placed]) -> Pixels {
    let widths = placed.iter().map(|placed| placed.width);
    widths.fold(EDGE * 2. + MIDDLE, |all, width| all + width)
}

fn said(placed: &[Placed]) -> Vec<(What, String)> {
    let cells = placed.iter().map(|placed| &placed.cell);
    cells.map(|cell| (cell.what, cell.shown())).collect()
}

fn what_goes(facts: &Facts) -> Vec<What> {
    let mut before = said(&placed(facts, 2400.));
    let mut gone = Vec::new();
    for room in (400..2400).rev() {
        let now = said(&placed(facts, room as f32));
        let left = before.iter().filter(|cell| !now.contains(cell));
        gone.extend(left.map(|(what, _)| *what));
        before = now;
    }
    gone
}

#[test]
fn cells_leave_in_the_order_of_their_weight() {
    assert_eq!(
        what_goes(&busy()),
        [
            What::Agents,
            What::Branch,
            What::Port,
            What::Plan,
            What::Version,
            What::Context,
            What::Services,
            What::Agents,
            What::Server,
            What::Place,
            What::Pr,
            What::Queue,
            What::Checks,
        ]
    );
}

#[test]
fn what_fell_stays_and_a_broken_pr_loses_only_its_words() {
    let facts = broken();
    let gone = what_goes(&facts);
    for room in 400..2400 {
        let now = said(&placed(&facts, room as f32));
        assert!(
            now.iter().any(|(what, _)| *what == What::Checks),
            "at {room}"
        );
    }
    assert_eq!(gone.last(), Some(&What::Pr));
    let narrow = said(&placed(&facts, 400.));
    let narrow: Vec<(What, &str)> = narrow.iter().map(|(what, said)| (*what, &**said)).collect();
    assert_eq!(
        narrow,
        [
            (What::Settings, ""),
            (What::Fault, "Нет связи с Claude"),
            (What::Branch, "uneven-splits ↑1 ↓2"),
            (What::Changes, "8 файлов +99 −10"),
            (What::Checks, "2 не прошли"),
            (What::Pr, "PR 42"),
            (What::Server, "2 ошибки"),
            (What::Agents, "1 ждёт вас"),
            (What::Plan, "Лимит 41%"),
            (What::Version, "Обновить"),
        ]
    );
}

#[test]
fn nothing_is_wider_than_the_window_at_any_width() {
    for facts in [busy(), broken()] {
        for room in 1100..=1440 {
            let room = room as f32;
            let placed = placed(&facts, room);
            assert!(takes(&placed) <= px(room + 0.01), "at {room}");
        }
    }
    let mut usual = busy();
    usual.in_the_way = None;
    usual.reading = None;
    let mut ready = usual.clone();
    if let Some(offered) = &mut ready.offered {
        offered.lead = Some("Usta 0.7.1 готова".to_owned());
        offered.text = "Перезапустить".to_owned();
        offered.shorter = Some("Перезапустить".to_owned());
    }
    for room in 880..=1440 {
        let room = room as f32;
        for facts in [&usual, &ready] {
            assert!(takes(&placed(facts, room)) <= px(room + 0.01), "at {room}");
        }
    }
}

#[test]
fn sessions_are_called_sessions_only_where_that_costs_nobody_a_letter() {
    let mut seen = [0, 0];
    for room in 880..2400 {
        let placed = at(room as f32);
        let agents = placed.iter().find(|it| it.cell.what == What::Agents);
        let is_at_length = agents.is_some_and(|it| it.cell.shown().contains("сессии"));
        seen[usize::from(is_at_length)] += 1;
        if is_at_length {
            let branch = placed.iter().find(|it| it.cell.what == What::Branch);
            let branch = branch.unwrap();
            assert_eq!(branch.cell.shown(), "feature/uneven-splits ↑1 ↓2");
            let whole = wide(&branch.cell).whole.min(BRANCH.end.px());
            assert_eq!(branch.width, whole, "at {room}");
            assert!(takes(&placed) <= px(room as f32 + 0.01), "at {room}");
        }
    }
    assert!(seen.iter().all(|times| *times > 0), "{seen:?}");
}

#[test]
fn a_branch_gives_its_room_last_and_keeps_its_arrows() {
    let branch = |room: f32| {
        let mut placed = at(room).into_iter();
        placed
            .find(|placed| placed.cell.what == What::Branch)
            .unwrap()
    };
    let whole = branch(2400.);
    assert_eq!(whole.width, wide(&whole.cell).whole.min(BRANCH.end.px()));
    let narrow = branch(440.);
    let Wide { least, .. } = wide(&narrow.cell);
    assert!(narrow.width >= least.max(BRANCH.start.px()));
    assert!(narrow.width < whole.width);
}

#[test]
fn a_long_branch_is_called_by_its_own_name() {
    let mut facts = busy();
    let long = "feature/a-very-long-name-of-a-branch";
    if let Some(branch) = facts.chat.as_mut().and_then(|chat| chat.branch.as_mut()) {
        branch.name = long.to_owned();
    }
    let mut placed = placed(&facts, 2400.).into_iter();
    let branch = placed.find(|placed| placed.cell.what == What::Branch);
    let branch = branch.unwrap();
    assert_eq!(branch.cell.shown(), "a-very-long-name-of-a-branch ↑1 ↓2");
    assert_eq!(branch.width, BRANCH.end.px());
    assert_eq!(branch.cell.tip[0], long);
}
