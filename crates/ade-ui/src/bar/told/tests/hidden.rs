use gpui_kit::assets::IconName;

use super::{cell_of, row};
use crate::bar::cell::{Row, What};
use crate::bar::facts::{Branch, Chat, Facts, Goes, InTheWay, Queue, Server};
use crate::fault::Fault;

fn queue(tasks: usize) -> Queue {
    Queue {
        tasks,
        goes: Goes::On,
        told: String::new(),
        next: None,
    }
}

fn of_the_app() -> InTheWay {
    let fault = Fault::new(
        "broken",
        IconName::TriangleAlert,
        "Something broke",
        "Try again",
    );
    InTheWay::App(Box::new(fault))
}

#[test]
fn a_hidden_bar_must_be_told_for_the_queue_missed_updates_and_a_fault_of_the_app() {
    assert!(!Facts::default().must_be_told());
    assert!(
        !Facts {
            in_the_way: Some(InTheWay::Offline),
            ..Facts::default()
        }
        .must_be_told(),
        "offline alone does not bring a hidden bar"
    );
    assert!(
        Facts {
            missed: 1,
            ..Facts::default()
        }
        .must_be_told()
    );
    assert!(
        Facts {
            queue: Some(queue(2)),
            ..Facts::default()
        }
        .must_be_told()
    );
    assert!(
        Facts {
            in_the_way: Some(of_the_app()),
            ..Facts::default()
        }
        .must_be_told()
    );
}

#[test]
fn a_hidden_bar_keeps_the_queue_and_missed_updates_and_leaves_the_rest() {
    let facts = Facts {
        queue: Some(queue(2)),
        missed: 3,
        version: "0.7.0".to_owned(),
        chat: Some(Chat {
            branch: Some(Branch {
                name: "feature/uneven-splits".to_owned(),
                ahead: 1,
                behind: 0,
                stands: Server::HasIt,
            }),
            ..Chat::untold(ade_core::SessionId::new())
        }),
        ..Facts::default()
    };
    let hidden = row(&facts, false);
    let all: Vec<What> = hidden.cells().map(|cell| cell.what).collect();
    assert_eq!(all, [What::Queue, What::Missed]);
    assert_eq!(
        cell_of(&hidden, What::Queue).unwrap().shown(),
        "2 in the queue"
    );
    assert_eq!(
        cell_of(&hidden, What::Missed).unwrap().shown(),
        "3 updates missed"
    );
    let whole = row(&facts, true);
    assert!(whole.cells().any(|cell| cell.what == What::Branch));
    assert!(whole.cells().any(|cell| cell.what == What::Version));
    assert_ne!(whole, Row::default());
}

#[test]
fn a_hidden_bar_keeps_a_fault_of_the_app_and_not_offline_alone() {
    let app = Facts {
        in_the_way: Some(of_the_app()),
        ..Facts::default()
    };
    let hidden = row(&app, false);
    assert_eq!(
        hidden.cells().map(|cell| cell.what).collect::<Vec<_>>(),
        [What::Fault]
    );
    let offline = Facts {
        in_the_way: Some(InTheWay::Offline),
        ..Facts::default()
    };
    assert_eq!(row(&offline, false), Row::default());
}
