use std::sync::Arc;

use ade_core::week::{Opened, Week, WeekAsk};
use ade_core::{
    AgentStatus, BusEvent, BusRecv, GateStatus, Scene, Spent, Store, StoreError, TaskSession, time,
};
use chrono::{Local, TimeDelta};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity};

use crate::cockpit::{Cockpit, HomeKey};

const TOKENS_IN_A_DOLLAR: f64 = 7_300.;
const WHICH: &str = "USTA_STAGE_WEEK";
const ASKS: &str = "asks";
const AT_HOME_FOR: TimeDelta = TimeDelta::days(30);
const OPENED_IN_EARLIER_WEEKS: [(Opened, [u32; 3]); 8] = [
    (Opened::Palette, [31, 24, 28]),
    (Opened::Changes, [21, 17, 19]),
    (Opened::Editor, [14, 9, 11]),
    (Opened::Preview, [6, 4, 7]),
    (Opened::Queue, [3, 2, 0]),
    (Opened::Board, [2, 1, 0]),
    (Opened::Voice, [2, 0, 1]),
    (Opened::Phone, [1, 0, 0]),
];

fn priced(session: &TaskSession) -> TaskSession {
    let mut session = session.clone();
    let context = session.context.as_ref();
    let tokens = context.map_or(0, |context| context.used_tokens);
    session.spent = Some(Spent {
        dollars: tokens as f64 / TOKENS_IN_A_DOLLAR,
        ..Spent::default()
    });
    session
}

fn opened_before(store: &Store) -> Result<(), StoreError> {
    let this = Week::of(time::now(), &Local);
    for (opened, in_weeks) in OPENED_IN_EARLIER_WEEKS {
        for (back, times) in (1..).zip(in_weeks) {
            let week = this.earlier(back);
            for _ in 0..times {
                store.keeps_of_the_week(&WeekAsk::Opened { week, opened })?;
            }
        }
    }
    Ok(())
}

fn asks() -> bool {
    std::env::var(WHICH).is_ok_and(|which| which == ASKS)
}

fn everybody_rests(cockpit: &mut Cockpit, cx: &mut Context<Cockpit>) {
    let sessions = cockpit.state().sessions().iter();
    let busy = sessions
        .filter(|session| matches!(HomeKey::of(session), HomeKey::Working | HomeKey::NeedsYou));
    let rested = busy.map(|session| {
        let mut rests = TaskSession::clone(session);
        rests.agent_status = AgentStatus::ReadyForReview;
        if rests.gate_status == GateStatus::Failed {
            rests.gate_status = GateStatus::NotRun;
        }
        rests.touch();
        BusRecv::Event(BusEvent::Session(rests.into()))
    });
    let rested = rested.collect();
    cockpit.receive(rested, cx);
}

pub fn remembers(scene: Scene, cockpit: &Entity<Cockpit>, cx: &mut App) {
    let kept = cx.background_spawn(async move {
        let events = scene.set().events.into_iter().map(|event| match event {
            BusEvent::Session(session) => BusEvent::Session(priced(&session).into()),
            event => event,
        });
        let store = Store::open_in_memory()?;
        store.record(&events.collect::<Vec<_>>())?;
        opened_before(&store)?;
        if asks() {
            let at = time::now() - AT_HOME_FOR;
            store.keeps_of_the_week(&WeekAsk::Began { at })?;
        }
        anyhow::Ok(store)
    });
    let cockpit = cockpit.clone();
    cx.spawn(async move |cx| match kept.await {
        Ok(store) => cockpit.update(cx, |cockpit, cx| {
            cockpit.use_store(Arc::new(store), cx);
            if asks() {
                everybody_rests(cockpit, cx);
            }
        }),
        Err(error) => tracing::warn!(%error, "the scene has no memory"),
    })
    .detach();
}
