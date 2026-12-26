use ade_core::{BusEvent, BusRecv, BusSubscription};
use gpui_kit::{Context, Task};
use tokio::sync::mpsc::UnboundedReceiver;

use super::{Stage, road, side_talk};
use crate::bridge;
use crate::cockpit::ForTheStage;

const COMMAND: char = '/';

pub(super) fn the_bus(replies: BusSubscription, cx: &mut Context<Stage>) -> Task<()> {
    bridge::pump(replies, cx, |stage, batch, cx| {
        for message in batch {
            let reply = match message {
                BusRecv::Event(BusEvent::Reply(reply)) => reply,
                BusRecv::Event(BusEvent::GoBack(wanted)) => {
                    stage.goes_back(&wanted, cx);
                    continue;
                }
                _ => continue,
            };
            let events = stage.player.hear(&reply);
            let card_closed = events
                .iter()
                .any(|event| matches!(event, BusEvent::Trace(_)));
            stage.tell(events, cx);
            if card_closed {
                stage.go_on(reply.session_id(), cx);
            }
        }
    })
}

pub(super) fn the_person(
    mut prompts: UnboundedReceiver<ForTheStage>,
    cx: &mut Context<Stage>,
) -> Task<()> {
    cx.spawn(async move |this, cx| {
        while let Some(heard) = prompts.recv().await {
            let heard = this.update(cx, |stage, cx| match heard {
                ForTheStage::Commit(session, message) if stage.is_on_the_road(session) => {
                    stage.commits_on_the_road(session, &message, cx);
                }
                ForTheStage::Commit(session, message) => stage.commits(session, &message, cx),
                ForTheStage::Push(session) => stage.goes_to(road::Place::Pushed, session, cx),
                ForTheStage::Prompt(id, text) if side_talk::asks(&text) => Stage::whispers(id, cx),
                ForTheStage::Prompt(_, text) if text.starts_with(COMMAND) => {}
                ForTheStage::Prompt(session, text) => {
                    let events = stage.player.prompt(session, &text);
                    stage.tell(events, cx);
                    stage.go_on(session, cx);
                }
            });
            if heard.is_err() {
                return;
            }
        }
    })
}
