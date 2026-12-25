use ade_core::{DiffStat, SessionId};
use ade_words::{Tongue, said_in};
use gpui_kit::px;

use super::*;
use crate::bar::facts::{Agents, Branch, Chat, Facts, Limit, Limits, Server};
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

fn busy() -> Facts {
    let limit = |percent| {
        Some(Limit {
            percent,
            resets: None,
        })
    };
    Facts {
        chat: Some(Chat {
            id: SessionId::new(),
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
        }),
        agents: Agents {
            working: vec!["Work".to_owned(); 3],
            waiting: vec!["Ask".to_owned()],
            waits_out_of_sight: true,
        },
        limits: Limits {
            five_hours: limit(41),
            week: limit(12),
        },
        version: "0.7.0".to_owned(),
        offered: Some(Offered {
            text: "Обновить до 0.7.1".to_owned(),
            shorter: Some("Обновить".to_owned()),
            spoken: String::new(),
            why: None,
        }),
    }
}

fn at(room: f32) -> Vec<Placed> {
    let row = said_in(Tongue::Russian, || told::row(&busy()));
    fit(row, px(room), wide)
}

fn told_at(room: f32) -> Vec<String> {
    let placed = at(room).into_iter();
    placed.map(|placed| placed.cell.shown()).collect()
}

fn takes(placed: &[Placed]) -> Pixels {
    let widths = placed.iter().map(|placed| placed.width);
    widths.fold(EDGE * 2. + MIDDLE, |all, width| all + width)
}

#[test]
fn a_roomy_window_says_everything_whole() {
    assert_eq!(
        told_at(1440.),
        [
            "",
            "feature/uneven-splits ↑1 ↓2",
            "8 файлов +99 −10",
            "3 работают 1 ждёт вас",
            "5\u{a0}ч 41%, неделя 12%",
            "Обновить до 0.7.1",
        ]
    );
}

#[test]
fn a_narrow_window_loses_the_least_important_first() {
    let told = told_at(760.);
    assert!(told.contains(&"5\u{a0}ч 41%".to_owned()), "{told:?}");
    assert!(told.contains(&"3 работают 1 ждёт вас".to_owned()));
    let told = told_at(620.);
    assert!(told.contains(&"Обновить".to_owned()), "{told:?}");
    assert!(told.contains(&"1 ждёт вас".to_owned()), "{told:?}");
}

#[test]
fn nothing_is_wider_than_the_window_at_any_width() {
    let mut before = usize::MAX;
    for room in (880..=1440).rev() {
        let room = room as f32;
        let placed = at(room);
        assert!(takes(&placed) <= px(room + 0.01), "at {room}");
        let said: usize = placed
            .iter()
            .filter(|placed| placed.cell.what != What::Branch)
            .map(|placed| placed.cell.shown().chars().count())
            .sum();
        assert!(said <= before, "a word came back at {room}");
        before = said;
        for what in [
            What::Settings,
            What::Branch,
            What::Changes,
            What::Agents,
            What::Plan,
            What::Version,
        ] {
            assert!(placed.iter().any(|it| it.cell.what == what), "{what:?}");
        }
    }
}

#[test]
fn a_branch_gives_its_room_last_and_keeps_its_arrows() {
    let branch = |room: f32| {
        let mut placed = at(room).into_iter();
        placed
            .find(|placed| placed.cell.what == What::Branch)
            .unwrap()
    };
    let whole = branch(1440.);
    assert_eq!(whole.width, wide(&whole.cell).whole.min(BRANCH.end.px()));
    let narrow = branch(440.);
    let Wide { least, .. } = wide(&narrow.cell);
    assert!(narrow.width >= least.max(BRANCH.start.px()));
    assert!(narrow.width < whole.width);
}
