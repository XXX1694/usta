use std::sync::{Arc, PoisonError, RwLock};

use ade_bridge::Asked;
use ade_core::deeds::OFFERS_A_RULE;
use ade_core::{SessionId, Stage, ToolStatus, TraceEvent, TraceKind, TracePayload};

use super::Toolbox;
use crate::reply::Reply;
use crate::rule::{Offer, SUGGEST_RULE};

const AGENT: &str = "usta";
const NOBODY_ASKS: &str = "Rules cannot be offered here. Go on with the work.";
const SHOWN: &str = "The user sees the rule and has not answered yet. It is no rule until the user \
saves it: wait for the answer and do not act on it as on a rule. What the user told you before \
still holds, so go on with the work. Do not write the rule to a file and do not ask about it.";

pub trait Rulebook: Send + Sync + 'static {
    fn takes(&self, session: SessionId, offer: &Offer) -> Result<(), String>;
}

#[derive(Default)]
pub(super) struct Rules(RwLock<Option<Arc<dyn Rulebook>>>);

impl Rules {
    fn book(&self) -> Option<Arc<dyn Rulebook>> {
        let book = self.0.read().unwrap_or_else(PoisonError::into_inner);
        book.clone()
    }
}

impl Toolbox {
    pub fn use_rulebook(&self, book: Arc<dyn Rulebook>) {
        let rules = &self.shared.rules.0;
        *rules.write().unwrap_or_else(PoisonError::into_inner) = Some(book);
    }
}

pub(super) fn answer(toolbox: &Toolbox, asked: &Asked) -> Option<Reply> {
    if asked.tool != SUGGEST_RULE {
        return None;
    }
    let offer = match Offer::read(&asked.arguments) {
        Ok(offer) => offer,
        Err(why) => return Some(Reply::refused(why)),
    };
    let Some(book) = toolbox.shared.rules.book() else {
        return Some(Reply::refused(NOBODY_ASKS));
    };
    if let Err(why) = book.takes(asked.session, &offer) {
        return Some(Reply::refused(why));
    }
    let told = TracePayload::Tool {
        tool: OFFERS_A_RULE.to_owned(),
        input: offer.written(),
        output: None,
        status: ToolStatus::Completed,
    };
    let event = TraceEvent::new(
        asked.session,
        Stage::Direct,
        AGENT,
        TraceKind::ToolCall,
        offer.rule,
    );
    let bus = &toolbox.shared.bus;
    bus.publish_trace(event.with_payload(told).finished());
    Some(Reply::ok(SHOWN))
}
