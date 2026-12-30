use std::time::Duration;

use ade_release::Staged;
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Entity, Window};

use super::known::is_put_off;
use super::stage::Stage;
use super::update::update;
use crate::cockpit::Cockpit;
use crate::dialogs::{Proposal, Weight, propose};
use crate::quit::{self, Holding};
use crate::tokens::motion::FOLDED;

const LOOKS_EVERY: Duration = Duration::from_secs(1);
const CALM_LOOKS: usize = 3;

fn staged(cx: &mut App) -> Option<Staged> {
    match &update(cx).read(cx).stage {
        Stage::Leaving(_) => None,
        stage => stage.staged().cloned(),
    }
}

pub(super) fn restart(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let holding = Holding::by(cockpit, cx);
    match holding {
        _ if holding.is_nothing() => go(cockpit, cx),
        _ if holding.is_only_git() => wait_for(Holding::is_nothing, cockpit, window, cx),
        _ => ask_about(cockpit, window, cx),
    }
}

pub(super) fn ask_about(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let holding = Holding::by(cockpit, cx);
    if holding.is_nothing() {
        go(cockpit, cx);
        return;
    }
    let (title, note) = question(&holding);
    let proposal = Proposal {
        title: title.into(),
        answer: say::update::when_they_finish(),
        other: say::update::restart_now(),
        weight: Weight::Destructive,
    };
    let (patient, hasty) = (cockpit.clone(), cockpit.clone());
    propose(
        proposal,
        move |_| note.clone(),
        window,
        cx,
        move |window, cx| wait_for(Holding::is_ready_to_restart, &patient, window, cx),
        move |window, cx| match Holding::by(&hasty, cx).git {
            true => wait_for(|holding| !holding.git, &hasty, window, cx),
            false => go(&hasty, cx),
        },
    );
}

fn question(holding: &Holding) -> (String, String) {
    let stops = |count: usize| match count {
        1 => say::update::restart_stops_it(),
        _ => say::update::restart_stops_them(),
    };
    let when = say::update::when_usta_restarts();
    let Holding {
        agents,
        resting,
        terminals,
        is_unknown,
        scenarios,
        queued,
        unsaved,
        files,
        ..
    } = *holding;
    if agents + resting + terminals + scenarios == 0 && !is_unknown {
        return match (files, unsaved) {
            (0, 0) => (say::quit::queue_is_lost(queued, when), String::new()),
            (1.., _) => (
                say::quit::changes_in_files_are_lost(files, when),
                String::new(),
            ),
            _ => (
                say::quit::chat_lines_wait(unsaved),
                say::quit::lines_are_lost(unsaved, when),
            ),
        };
    }
    let (title, first) = if agents > 0 {
        (say::update::agents_are_working(agents), stops(agents))
    } else if resting > 0 {
        (say::update::agents_will_stop(resting), stops(resting))
    } else if terminals > 0 {
        (
            say::update::terminals_are_running(terminals),
            stops(terminals),
        )
    } else if is_unknown {
        let away = say::host::away().to_owned();
        (away, say::update::restart_stops_them())
    } else {
        let plays = say::update::a_scenario_plays().to_owned();
        (plays, say::update::restart_stops_it())
    };
    let more = [
        (agents > 0 && resting > 0).then(|| say::update::resting_stop_too(resting)),
        ((agents > 0 || resting > 0) && terminals > 0)
            .then(|| say::update::terminals_stop_too(terminals)),
        (files > 0).then(|| say::quit::changes_in_files_will_be_lost(files)),
        (unsaved > 0).then(|| say::quit::chat_lines_may_be_lost(unsaved)),
        (queued > 0).then(|| say::quit::queued_will_be_lost(queued)),
    ];
    let note = [Some(first.to_owned())].into_iter().chain(more);
    (title, note.flatten().collect::<Vec<_>>().join(" "))
}

fn wait_for(
    is_over: fn(&Holding) -> bool,
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(staged) = staged(cx) else { return };
    let cockpit = cockpit.clone();
    let waits = window.spawn(cx, async move |cx| {
        let mut calm = 0;
        while calm < CALM_LOOKS {
            cx.background_executor().timer(LOOKS_EVERY).await;
            let is_calm = cx.update(|window, cx| {
                is_over(&Holding::by(&cockpit, cx)) && !window.has_active_dialog(cx)
            });
            calm = match is_calm {
                Ok(true) => calm + 1,
                Ok(false) => 0,
                Err(_) => return,
            };
        }
        cx.update(|_, cx| cx.defer(move |cx| go(&cockpit, cx))).ok();
    });
    update(cx).update(cx, |update, cx| {
        update.stands(Stage::Waiting(staged), cx);
        update.waits = Some(waits);
    });
}

fn go(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let Some(staged) = staged(cx) else { return };
    let is_seen = cockpit.read(cx).sidebar_shown() && !is_put_off(cx);
    let has_begun = update(cx).update(cx, |update, cx| {
        if !is_seen {
            update.slot.set(None);
        }
        update.starts_the_new_one(staged, cx)
    });
    if !has_begun {
        return;
    }
    if cx.reduce_motion() {
        quit::leave_for_the_new_one(cx);
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(FOLDED).await;
        cx.update(quit::leave_for_the_new_one);
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(holding: Holding) -> (String, String) {
        question(&holding)
    }

    #[test]
    fn a_restart_names_whatever_it_would_cost() {
        let (title, note) = asked(Holding {
            agents: 2,
            terminals: 1,
            queued: 3,
            ..Holding::default()
        });
        assert_eq!(title, "2 agents are working");
        let wanted = "Restarting now stops them. 1 more terminal stops too. \
                      3 queued messages will be lost.";
        assert_eq!(note, wanted);
        let (title, note) = asked(Holding {
            resting: 1,
            ..Holding::default()
        });
        assert_eq!(title, "1 resting agent will stop");
        assert_eq!(note, "Restarting now stops it.");
        let (title, note) = asked(Holding {
            agents: 1,
            resting: 2,
            ..Holding::default()
        });
        assert_eq!(title, "1 agent is working");
        assert_eq!(note, "Restarting now stops it. 2 resting agents stop too.");
        let (title, note) = asked(Holding {
            queued: 1,
            ..Holding::default()
        });
        assert_eq!(title, "A queued message is lost when Usta restarts");
        assert_eq!(note, "");
        let (title, note) = asked(Holding {
            unsaved: 12,
            ..Holding::default()
        });
        assert_eq!(title, "12 lines of your chats are not saved yet");
        assert!(note.contains("when Usta restarts"), "{note}");
        let (title, note) = asked(Holding {
            is_unknown: true,
            files: 1,
            ..Holding::default()
        });
        assert_eq!(title, "Usta cannot reach its agents");
        let wanted = "Restarting now stops them. Unsaved changes in 1 file will be lost.";
        assert_eq!(note, wanted);
        let (title, _) = asked(Holding {
            files: 1,
            unsaved: 12,
            ..Holding::default()
        });
        let wanted = "Unsaved changes in 1 file are lost when Usta restarts";
        assert_eq!(title, wanted);
    }

    #[test]
    fn resting_agents_do_not_block_the_wait_after_work_ends() {
        let resting = Holding {
            resting: 2,
            ..Holding::default()
        };
        assert!(!resting.is_nothing());
        assert!(resting.is_ready_to_restart());
        let still_working = Holding {
            agents: 1,
            resting: 2,
            ..Holding::default()
        };
        assert!(!still_working.is_ready_to_restart());
    }
}
