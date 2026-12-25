use std::sync::Arc;

use ade_core::{BusEvent, Scene, Spent, Store, TaskSession};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity};

use crate::cockpit::Cockpit;

const TOKENS_IN_A_DOLLAR: f64 = 7_300.;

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

pub fn remembers(scene: Scene, cockpit: &Entity<Cockpit>, cx: &mut App) {
    let kept = cx.background_spawn(async move {
        let events = scene.set().events.into_iter().map(|event| match event {
            BusEvent::Session(session) => BusEvent::Session(priced(&session).into()),
            event => event,
        });
        let store = Store::open_in_memory()?;
        store.record(&events.collect::<Vec<_>>())?;
        anyhow::Ok(store)
    });
    let cockpit = cockpit.clone();
    cx.spawn(async move |cx| match kept.await {
        Ok(store) => cockpit.update(cx, |cockpit, cx| cockpit.use_store(Arc::new(store), cx)),
        Err(error) => tracing::warn!(%error, "the scene has no memory"),
    })
    .detach();
}
