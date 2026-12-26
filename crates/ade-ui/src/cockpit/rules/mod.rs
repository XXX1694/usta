mod heard;
mod judge;
mod look;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::deeds::OFFERS_A_RULE;
use ade_core::{EventId, ProjectId, SessionId, TraceEvent, TracePayload};
use ade_mcp::rule::Offer;
use ade_project::knowledge::{Meets, NewRule, forget_rule, refuse_rule};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

pub use self::heard::own_words;
use self::heard::words_for_a_rule;
use self::judge::Judge;
use self::look::{Ground, as_it_is_kept};
use super::{Change, Cockpit};
use crate::closed::Part;
use crate::trash::Trash;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleStands {
    Looking,
    Open(Meets),
    Saving,
    Kept(PathBuf),
    Failed(String),
    Gone,
}

#[derive(Clone, Debug)]
pub struct RuleCard {
    pub session: SessionId,
    pub project: ProjectId,
    pub rule: NewRule,
    pub said: Vec<String>,
    pub is_offered: bool,
    pub stands: RuleStands,
    first_words: String,
    is_known: bool,
}

impl RuleCard {
    pub fn is_shown(&self) -> bool {
        self.is_known && self.stands != RuleStands::Gone
    }

    fn is_warned_of(&self, rule: &NewRule) -> bool {
        self.rule == *rule && matches!(self.stands, RuleStands::Open(Meets::Against(_)))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleFile {
    pub file: PathBuf,
    pub line: usize,
}

#[derive(Default)]
pub(super) struct Rules {
    cards: HashMap<EventId, RuleCard>,
    asked_for: Option<RuleFile>,
}

enum Wrote {
    Asks(Meets),
    Kept(PathBuf),
    Failed(String),
}

fn offer_in(event: &TraceEvent) -> Option<Offer> {
    match &event.payload {
        TracePayload::Tool { tool, input, .. } if tool == OFFERS_A_RULE => Offer::read(input).ok(),
        _ => None,
    }
}

impl Cockpit {
    pub fn rule_card(&self, key: EventId) -> Option<&RuleCard> {
        self.rules.cards.get(&key)
    }

    pub(super) fn lends_the_rulebook(&self) {
        let toolbox = self.devices.toolbox.as_ref().zip(self.store.clone());
        let Some((toolbox, store)) = toolbox.filter(|_| Part::Rules.is_open()) else {
            return;
        };
        let judge = Judge::new(store, self.home(), self.person.clone());
        toolbox.use_rulebook(Arc::new(judge));
    }

    fn ground_of_a_rule(&self, session: SessionId) -> Option<(ProjectId, Ground)> {
        let project = self.state.session(session)?.project_id?;
        let ground = Ground {
            root: self.state.project(project)?.root.clone(),
            project: project.to_string(),
            home: self.home(),
            person: self.person.clone(),
            demo: self.demo_ground.clone(),
        };
        Some((project, ground.in_the_demo()))
    }

    pub fn hears_an_offer(&mut self, event: &TraceEvent, cx: &mut Context<Self>) {
        if self.rules.cards.contains_key(&event.id) || !Part::Rules.is_open() {
            return;
        }
        let Some(offer) = offer_in(event) else {
            return;
        };
        if let Some(rule) = NewRule::of(&offer.rule, offer.files) {
            self.lays_a_card((event.session_id, event.id), rule, offer.said, cx);
        }
    }

    pub fn begins_a_rule(
        &mut self,
        session: SessionId,
        key: EventId,
        words: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let rule = NewRule::of(&words_for_a_rule(words), []).unwrap_or_default();
        Part::Rules.is_open() && self.lays_a_card((session, key), rule, Vec::new(), cx)
    }

    fn lays_a_card(
        &mut self,
        (session, key): (SessionId, EventId),
        rule: NewRule,
        said: Vec<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((project, ground)) = self.ground_of_a_rule(session) else {
            return false;
        };
        let is_offered = !said.is_empty();
        let card = RuleCard {
            session,
            project,
            rule: rule.clone(),
            said,
            is_offered,
            stands: RuleStands::Looking,
            first_words: rule.text.clone(),
            is_known: !is_offered,
        };
        self.rules.cards.insert(key, card);
        cx.emit(Change::RuleCard(key));
        let offer = is_offered.then_some(key);
        let looked = cx.background_spawn(async move {
            let stands = ground.stands(offer, &rule);
            let rule = as_it_is_kept(&stands, rule);
            (stands, rule)
        });
        cx.spawn(async move |this, cx| {
            let looked = looked.await;
            this.update(cx, |this, cx| this.has_looked_at_rules(key, looked, cx))
                .ok();
        })
        .detach();
        true
    }

    fn has_looked_at_rules(
        &mut self,
        key: EventId,
        (stands, rule): (RuleStands, NewRule),
        cx: &mut Context<Self>,
    ) {
        let Some(card) = self.rules.cards.get_mut(&key) else {
            return;
        };
        if card.stands != RuleStands::Looking {
            return;
        }
        card.is_known = true;
        (card.stands, card.rule) = (stands, rule);
        self.tells_of_the_rule(key, cx);
    }

    fn tells_of_the_rule(&self, key: EventId, cx: &mut Context<Self>) {
        cx.emit(Change::RuleCard(key));
        cx.notify();
    }

    fn rule_stands(&mut self, key: EventId, stands: RuleStands, cx: &mut Context<Self>) {
        if let Some(card) = self.rules.cards.get_mut(&key) {
            card.stands = stands;
        }
        self.tells_of_the_rule(key, cx);
    }

    pub fn saves_a_rule(&mut self, key: EventId, rule: NewRule, cx: &mut Context<Self>) {
        let Some(card) = self.rules.cards.get(&key) else {
            return;
        };
        let is_over = matches!(card.stands, RuleStands::Saving | RuleStands::Kept(_));
        let ground = self.ground_of_a_rule(card.session).filter(|_| !is_over);
        let Some((_, ground)) = ground else {
            return;
        };
        let is_warned = card.is_warned_of(&rule);
        let offer = card.is_offered.then_some(key);
        let written = {
            let rule = rule.clone();
            cx.background_spawn(async move { writes(&ground, offer, &rule, is_warned) })
        };
        if let Some(card) = self.rules.cards.get_mut(&key) {
            card.rule = rule;
        }
        self.rule_stands(key, RuleStands::Saving, cx);
        cx.spawn(async move |this, cx| {
            let stands = match written.await {
                Wrote::Asks(meets) => RuleStands::Open(meets),
                Wrote::Kept(file) => RuleStands::Kept(file),
                Wrote::Failed(why) => RuleStands::Failed(say::rule::not_kept(why)),
            };
            this.update(cx, |this, cx| this.rule_stands(key, stands, cx))
                .ok();
        })
        .detach();
    }

    pub fn closes_the_rule(&mut self, key: EventId, cx: &mut Context<Self>) {
        self.rule_stands(key, RuleStands::Gone, cx);
    }

    pub fn refuses_the_rule(&mut self, key: EventId, cx: &mut Context<Self>) {
        let Some(card) = self.rules.cards.get(&key) else {
            return;
        };
        let (project, text) = (card.project.to_string(), card.first_words.clone());
        if let Some(home) = self.home().filter(|_| card.is_offered) {
            cx.background_spawn(async move {
                if let Err(error) = refuse_rule(&home, &project, &text) {
                    tracing::warn!(%error, "a refused rule could not be remembered");
                }
            })
            .detach();
        }
        self.closes_the_rule(key, cx);
    }

    pub fn deletes_the_rule(&mut self, key: EventId, cx: &mut Context<Self>) {
        let card = self.rules.cards.get(&key);
        let Some(RuleStands::Kept(file)) = card.map(|card| card.stands.clone()) else {
            return;
        };
        let gone = card.and_then(|card| self.forgets_a_rule(card.project, file, cx));
        let Some(gone) = gone else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let stands = match gone.await {
                Ok(()) => RuleStands::Gone,
                Err(why) => RuleStands::Failed(say::rule::not_deleted(why)),
            };
            this.update(cx, |this, cx| this.rule_stands(key, stands, cx))
                .ok();
        })
        .detach();
    }

    pub fn forgets_a_rule(
        &self,
        project: ProjectId,
        file: PathBuf,
        cx: &Context<Self>,
    ) -> Option<gpui_kit::Task<Result<(), String>>> {
        let demo = self.demo_ground.as_ref().map(|demo| demo.root.clone());
        let root = demo.or_else(|| Some(self.state.project(project)?.root.clone()))?;
        let trash = Trash::of(cx);
        Some(cx.background_spawn(async move {
            let root = root.canonicalize().unwrap_or(root);
            let file = file.canonicalize().unwrap_or(file);
            let gone = forget_rule(&root, &file, |file| trash.take(file));
            gone.map_err(|error| error.to_string())
        }))
    }

    pub fn shows_a_rule(&mut self, project: ProjectId, rule: RuleFile, cx: &mut Context<Self>) {
        self.rules.asked_for = Some(rule);
        self.open_project(project, cx);
    }

    pub fn asks_for_a_rule(&self) -> bool {
        self.rules.asked_for.is_some()
    }

    pub fn take_the_rule(&mut self) -> Option<RuleFile> {
        self.rules.asked_for.take()
    }
}

fn writes(ground: &Ground, offer: Option<EventId>, rule: &NewRule, is_warned: bool) -> Wrote {
    let looked = ground.look(rule);
    let kept = match (looked.kept, looked.meets) {
        (Some(file), _) => Ok(file),
        (None, Meets::Nothing) => rule.keep(&ground.root),
        (None, Meets::Against(_)) if is_warned => rule.keep(&ground.root),
        (None, meets) => return Wrote::Asks(meets),
    };
    match kept {
        Ok(file) => {
            if let Some(offer) = offer {
                ground.remembers(offer, &file);
            }
            Wrote::Kept(file)
        }
        Err(error) => Wrote::Failed(error.to_string()),
    }
}
