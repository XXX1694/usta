mod actions;
mod blank;
pub(crate) mod cards;
mod clear;
pub(crate) mod composer;
mod composer_keys;
mod composer_state;
pub(crate) mod controls;
mod drafts;
pub(crate) mod effort;
pub(crate) mod effort_face;
mod feed;
mod goal;
pub(crate) mod goal_card;
mod header;
mod input;
mod items;
mod jump;
mod keys;
mod prompt;
pub(crate) mod queue;
pub(crate) mod reader;
mod recall;
mod rows;
mod run;
mod said;
pub(crate) mod slash;
pub(crate) mod slash_list;
mod stop;
pub(crate) mod subagent;
mod tasks;
mod thinking;
pub(crate) mod usage;
mod walk;

use composer_state::{EffortState, GoalState, SlashState};
use items::{Place, Shape};
pub(crate) use jump::{jump_button, lifted};
use queue::QueueState;
use reader::Reading;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_core::{AgentKind, AgentStatus, EventId, SessionId, TaskSession, TimelineItem};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::SliderEvent;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, ExternalPaths, FollowMode, ListAlignment, ListState,
    Pixels, Subscription, Task, TestSupportExt, Window, div, list,
};

use crate::cockpit::{Change, Cockpit};
use crate::column_head;
use crate::focus::Walk;
use crate::ids;
use crate::motion::{self, Reveal, Toggles};
use crate::theme::layout;
use crate::tokens::motion as timing;
use crate::tokens::{size, space};
use crate::widgets::quiet;

pub struct SessionView {
    cockpit: Entity<Cockpit>,
    shown: Option<SessionId>,
    list: ListState,
    expanded: HashSet<EventId>,
    choices: HashMap<EventId, usize>,
    replied: HashSet<EventId>,
    readings: HashMap<EventId, Reading>,
    pastes: HashMap<EventId, prompt::Paste>,
    page_room: Pixels,
    trimmed: u64,
    fresh: HashMap<EventId, Instant>,
    working: HashMap<SessionId, Instant>,
    last_arrival: Option<Instant>,
    folds: Toggles<EventId>,
    tasks_open: Option<bool>,
    short: bool,
    composer: Entity<TextareaState>,
    placeholder: String,
    effort: EffortState,
    slash: SlashState,
    goal: GoalState,
    queue: QueueState,
    cards: cards::HeldCards,
    walk: Walk<EventId>,
    walking: bool,
    drafts: drafts::Drafts,
    recall: Option<recall::Recall>,
    composer_width: Rc<Cell<Pixels>>,
    clock: Option<Task<()>>,
    _subscriptions: [Subscription; 7],
}

impl SessionView {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = input::placeholder(AgentKind::Claude, false, false);
        let composer = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .placeholder(placeholder.clone())
                .submit_on_enter(true)
        });
        let effort_slider = cx.new(|_| effort::slider_state());
        let terminals = cockpit.read(cx).terminals().clone();
        let list = ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW);
        list.set_follow_mode(FollowMode::Tail);
        let subscriptions =
            [
                cx.observe_in(&cockpit, window, |this, _, window, cx| {
                    this.follow_selection(window, cx);
                    this.flush_queue(cx);
                }),
                cx.subscribe_in(&cockpit, window, |this, _, change: &Change, window, cx| {
                    match *change {
                        Change::Draft(_) => this.take_drafts(window, cx),
                        change => this.apply(change, window, cx),
                    }
                }),
                cx.subscribe_in(
                    &composer,
                    window,
                    |this, _, event: &InputEvent, window, cx| match event {
                        InputEvent::PressEnter {
                            shift: false,
                            secondary,
                        } => this.send(*secondary, window, cx),
                        InputEvent::Change => {
                            this.recall = None;
                            this.slash.restart();
                            cx.notify();
                        }
                        _ => {}
                    },
                ),
                cx.subscribe(&effort_slider, |this, _, event: &SliderEvent, cx| {
                    this.effort_slid(event, cx);
                }),
                cx.observe(&composer, |_, _, cx| cx.notify()),
                cx.observe(&effort_slider, |_, _, cx| cx.notify()),
                cx.observe(&terminals, |_, _, cx| cx.notify()),
            ];
        Self {
            cockpit,
            shown: None,
            list,
            expanded: HashSet::new(),
            choices: HashMap::new(),
            replied: HashSet::new(),
            readings: HashMap::new(),
            pastes: HashMap::new(),
            page_room: size::PLAN,
            trimmed: 0,
            fresh: HashMap::new(),
            working: HashMap::new(),
            last_arrival: None,
            folds: Toggles::default(),
            tasks_open: None,
            short: false,
            composer,
            placeholder,
            effort: EffortState::new(effort_slider, cx.focus_handle()),
            slash: SlashState::default(),
            goal: GoalState::default(),
            queue: QueueState::default(),
            cards: cards::HeldCards::default(),
            walk: Walk::new(cx),
            walking: false,
            drafts: drafts::Drafts::default(),
            recall: None,
            composer_width: Rc::new(Cell::new(crate::tokens::width::COMPOSER_ROOMY)),
            clock: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn is_expanded(&self, key: EventId) -> bool {
        self.expanded.contains(&key)
    }

    pub fn choice(&self, question: EventId) -> Option<usize> {
        self.choices.get(&question).copied()
    }

    pub fn has_replied(&self, card: EventId) -> bool {
        self.replied.contains(&card)
    }

    pub fn waiting_cards(&self) -> usize {
        self.cards.len()
    }

    pub fn row_count(&self) -> usize {
        self.list.item_count()
    }

    pub fn placeholder(&self) -> &str {
        &self.placeholder
    }

    pub fn composer(&self) -> &Entity<TextareaState> {
        &self.composer
    }

    fn item_at(&self, ix: usize, cx: &App) -> Option<(TimelineItem, Place)> {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.state().session(self.shown?)?;
        let items = cockpit.state().timeline(session.id)?.items();
        let item = items.get(ix)?.clone();
        let before = ix.checked_sub(1).and_then(|before| items.get(before));
        let opens = before.is_none_or(TimelineItem::is_prompt) && !item.is_prompt();
        let place = Place {
            before: before.map(Shape::of),
            after: items.get(ix + 1).map(Shape::of),
            lead: opens.then_some(session.agent),
        };
        Some((item, place))
    }

    fn shown_status(&self, cx: &App) -> AgentStatus {
        self.shown
            .and_then(|id| self.cockpit.read(cx).state().session(id))
            .map_or(AgentStatus::Idle, |session| session.agent_status)
    }

    fn reveal(&self, key: EventId, window: &Window, cx: &App) -> Reveal {
        Reveal::new(
            &ids::timeline_detail(key),
            self.is_expanded(key),
            self.folds.since(key),
            window,
            cx,
        )
    }

    fn arrived(&mut self, at: usize, trimmed_before: u64, cx: &App) {
        let now = motion::now(cx);
        let calm = self
            .last_arrival
            .is_none_or(|last| now.saturating_duration_since(last) >= timing::CALM);
        self.last_arrival = Some(now);
        if !calm {
            return;
        }
        self.fresh
            .retain(|_, since| now.saturating_duration_since(*since) < timing::FRESH);
        if let Some((item, _)) = self
            .row_now(at, trimmed_before)
            .and_then(|row| self.item_at(row, cx))
        {
            self.fresh.insert(item.key(), now);
        }
    }

    fn is_fresh(&self, key: EventId, cx: &App) -> bool {
        let now = motion::now(cx);
        self.fresh
            .get(&key)
            .is_some_and(|since| now.saturating_duration_since(*since) < timing::FRESH)
    }

    pub fn worked_for(&self, session: SessionId, cx: &App) -> Option<Duration> {
        let since = self.working.get(&session)?;
        Some(motion::now(cx).saturating_duration_since(*since))
    }

    pub fn clock_from(&mut self, session: SessionId, worked: Duration, cx: &mut Context<Self>) {
        if let Some(since) = motion::now(cx).checked_sub(worked) {
            self.working.insert(session, since);
            cx.notify();
        }
    }

    fn working_since(&mut self, session: &TaskSession, cx: &App) -> Option<Instant> {
        if session.agent_status != AgentStatus::Working {
            self.working.remove(&session.id);
            return None;
        }
        Some(
            *self
                .working
                .entry(session.id)
                .or_insert_with(|| motion::now(cx)),
        )
    }

    fn status(&self, session: &TaskSession, since: Option<Instant>, cx: &App) -> Div {
        let quiet = self.list.item_count() == 0;
        let line = thinking::thinking_bar(session, since, cx)
            .or_else(|| blank::resume_bar(&self.cockpit, session, cx).filter(|_| !quiet))
            .or_else(|| blank::silent_bar(&self.cockpit, session, cx).filter(|_| !quiet));
        h_flex().w_full().min_h(size::ROW).children(line)
    }

    fn render_item(
        &mut self,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some((item, place)) = self.item_at(ix, cx) else {
            return div().into_any_element();
        };
        let key = item.key();
        self.hold(&item, window, cx);
        if let TimelineItem::Prompt(event) = &item {
            self.keep_paste(event);
        }
        if item.is_subagent() && self.is_expanded(key) {
            self.readings.entry(key).or_insert_with(|| Reading::new(cx));
            self.page_room = cards::room(true, window);
        }
        let body = items::item(self, ix, &item, place, window, cx);
        if self.is_fresh(key, cx) {
            motion::entering(body, ids::entered(key), cx)
        } else {
            body
        }
    }
}

impl Render for SessionView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.cockpit.read(cx);
        let Some(session) = view.selected_session().cloned() else {
            return quiet("Pick a session from the sidebar.", cx).into_any_element();
        };
        let project = view.state().project_of(&session).cloned();
        if self.folds.moving(cx) {
            self.list.pause_following_tail();
        }
        self.step_into_feed(window, cx);
        self.sync_placeholder(session.agent, window, cx);
        let since = self.working_since(&session, cx);
        self.keep_the_clock(since.is_some(), cx);
        self.short = window.viewport_size().height < layout::SHORT_WINDOW;
        let block = self.cockpit.read(cx).send_block(cx);
        self.forget_goal_if_gone(
            &session,
            block != Some(crate::cockpit::SendBlock::NotRunning),
        );
        v_flex()
            .size_full()
            .on_drop(cx.listener(|view, dropped: &ExternalPaths, window, cx| {
                view.drop_files(dropped, window, cx);
            }))
            .child(self.header(&session, project.as_deref(), window, cx))
            .children(tasks::checklist(&session, self.tasks_open(), window, cx).map(items::column))
            .children(goal_card::card(self, &session, block.is_none(), cx).map(items::column))
            .child(if self.list.item_count() == 0 {
                blank::blank(&self.cockpit, &session, cx)
            } else {
                div()
                    .id(ids::SESSION_TIMELINE)
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(self.feed_keys(cx))
                    .child(list(self.list.clone(), cx.processor(Self::render_item)).size_full())
                    .child(column_head::fade(cx))
                    .child(jump::fade_out(cx))
                    .test_support()
                    .vertical_scrollbar(&self.list)
                    .children(jump::watched(self, cx))
                    .into_any_element()
            })
            .child(
                items::column(
                    v_flex()
                        .w_full()
                        .gap(space::S1)
                        .children(queue::queued_rows(self, session.id, cx))
                        .child(self.status(&session, since, cx))
                        .child(composer::composer(self, &session, window, cx)),
                )
                .flex_none()
                .pb(space::S4),
            )
            .into_any_element()
    }
}
