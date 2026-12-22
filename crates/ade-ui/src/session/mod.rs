mod actions;
mod blank;
pub(crate) mod cards;
mod clear;
pub(crate) mod composer;
mod composer_state;
pub(crate) mod controls;
pub(crate) mod effort;
pub(crate) mod effort_face;
mod goal;
pub(crate) mod goal_card;
mod header;
mod input;
mod items;
mod keys;
pub(crate) mod queue;
mod run;
mod said;
pub(crate) mod slash;
pub(crate) mod slash_list;
mod tasks;
mod thinking;
pub(crate) mod usage;

use composer_state::{EffortState, GoalState, QueueState, SlashState};

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use ade_core::{
    AgentKind, AgentStatus, EventId, SessionId, TaskSession, Timeline, TimelineChange, TimelineItem,
};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::SliderEvent;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, ExternalPaths, FollowMode, ListAlignment, ListState, Pixels,
    Subscription, TestSupportExt, Window, div, list,
};

use crate::cockpit::{Change, Cockpit};
use crate::ids;
use crate::motion::{self, Reveal, Toggles};
use crate::theme::layout;
use crate::tokens::motion as timing;
use crate::tokens::space;
use crate::widgets::quiet;

pub struct SessionView {
    cockpit: Entity<Cockpit>,
    shown: Option<SessionId>,
    list: ListState,
    expanded: HashSet<EventId>,
    choices: HashMap<EventId, usize>,
    replied: HashSet<EventId>,
    trimmed: u64,
    fresh: HashMap<EventId, Instant>,
    working: Option<(SessionId, Instant)>,
    last_arrival: Option<Instant>,
    folds: Toggles<EventId>,
    tasks_open: Option<bool>,
    short: bool,
    composer: Entity<TextareaState>,
    placeholder_for: AgentKind,
    effort: EffortState,
    slash: SlashState,
    goal: GoalState,
    queue: QueueState,
    cards: cards::HeldCards,
    composer_width: Rc<Cell<Pixels>>,
    _subscriptions: [Subscription; 4],
}

impl SessionView {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder_for = AgentKind::Claude;
        let composer = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .placeholder(input::placeholder(placeholder_for, false))
                .submit_on_enter(true)
        });
        let effort_slider = cx.new(|_| effort::slider_state());
        let list = ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW);
        list.set_follow_mode(FollowMode::Tail);
        let subscriptions =
            [
                cx.observe(&cockpit, |this, _, cx| {
                    this.follow_selection(cx);
                    this.flush_queue(cx);
                }),
                cx.subscribe_in(&cockpit, window, |this, _, change: &Change, window, cx| {
                    match *change {
                        Change::Draft(_) => this.take_drafts(window, cx),
                        change => this.apply(change, cx),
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
                            this.slash.restart();
                            cx.notify();
                        }
                        _ => {}
                    },
                ),
                cx.subscribe(&effort_slider, |this, _, event: &SliderEvent, cx| {
                    this.effort_slid(event, cx);
                }),
            ];
        Self {
            cockpit,
            shown: None,
            list,
            expanded: HashSet::new(),
            choices: HashMap::new(),
            replied: HashSet::new(),
            trimmed: 0,
            fresh: HashMap::new(),
            working: None,
            last_arrival: None,
            folds: Toggles::default(),
            tasks_open: None,
            short: false,
            composer,
            placeholder_for,
            effort: EffortState::new(effort_slider, cx.focus_handle()),
            slash: SlashState::default(),
            goal: GoalState::default(),
            queue: QueueState::default(),
            cards: cards::HeldCards::default(),
            composer_width: Rc::new(Cell::new(crate::tokens::width::COMPOSER_ROOMY)),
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

    pub fn row_count(&self) -> usize {
        self.list.item_count()
    }

    pub fn composer(&self) -> &Entity<TextareaState> {
        &self.composer
    }

    fn timeline_extent(&self, cx: &App) -> (usize, u64) {
        self.shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .map_or((0, 0), |timeline| (timeline.len(), timeline.trimmed()))
    }

    fn follow_selection(&mut self, cx: &mut Context<Self>) {
        let selected = self.cockpit.read(cx).selected();
        if selected != self.shown {
            self.shown = selected;
            self.expanded.clear();
            self.choices.clear();
            self.replied.clear();
            self.goal.mode = false;
            self.effort.close();
            self.slash.closed = None;
            self.restart_list(cx);
        }
        cx.notify();
    }

    fn restart_list(&mut self, cx: &App) {
        let (length, trimmed) = self.timeline_extent(cx);
        self.trimmed = trimmed;
        self.list.reset(length);
        self.list.set_follow_mode(FollowMode::Tail);
        self.list.scroll_to_end();
    }

    fn sync_list(&mut self, cx: &App) {
        let (target, trimmed) = self.timeline_extent(cx);
        let pinned = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
            .map_or(0, Timeline::waiting_at_front);
        let dropped = usize::try_from(trimmed.saturating_sub(self.trimmed))
            .unwrap_or(usize::MAX)
            .min(self.list.item_count());
        self.trimmed = trimmed;
        if dropped > 0 {
            self.list.splice(0..dropped, 0);
            self.list
                .remeasure_items(0..pinned.min(self.list.item_count()));
        }
        let current = self.list.item_count();
        if target > current {
            self.list.splice(current..current, target - current);
        } else if target < current {
            self.list.reset(target);
        }
    }

    fn row_now(&self, at: usize, trimmed_before: u64) -> Option<usize> {
        let absolute = trimmed_before.checked_add(u64::try_from(at).ok()?)?;
        let row = usize::try_from(absolute.checked_sub(self.trimmed)?).ok()?;
        (row < self.list.item_count()).then_some(row)
    }

    fn apply(&mut self, change: Change, cx: &mut Context<Self>) {
        match change {
            Change::Timeline {
                session,
                change,
                trimmed_before,
            } if Some(session) == self.shown => {
                self.sync_list(cx);
                match change {
                    TimelineChange::Changed { at } => {
                        if let Some(row) = self.row_now(at, trimmed_before) {
                            self.list.remeasure_items(row..row + 1);
                        }
                    }
                    TimelineChange::Added { at } => self.arrived(at, trimmed_before, cx),
                }
            }
            Change::TimelineTrimmed(session) if Some(session) == self.shown => {
                self.sync_list(cx);
            }
            _ => {}
        }
    }

    fn item_at(&self, ix: usize, cx: &App) -> Option<(TimelineItem, Option<AgentKind>)> {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.state().session(self.shown?)?;
        let items = cockpit.state().timeline(session.id)?.items();
        let item = items.get(ix)?.clone();
        let after_prompt = ix
            .checked_sub(1)
            .and_then(|before| items.get(before))
            .is_none_or(TimelineItem::is_prompt);
        let lead = (after_prompt && !item.is_prompt()).then_some(session.agent);
        Some((item, lead))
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

    fn working_since(&mut self, session: &TaskSession, cx: &App) -> Option<Instant> {
        if session.agent_status != AgentStatus::Working {
            self.working = None;
            return None;
        }
        match self.working {
            Some((id, since)) if id == session.id => Some(since),
            _ => {
                let since = motion::now(cx);
                self.working = Some((session.id, since));
                Some(since)
            }
        }
    }

    fn render_item(
        &mut self,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some((item, lead)) = self.item_at(ix, cx) else {
            return div().into_any_element();
        };
        let key = item.key();
        let reveal = Reveal::new(
            &ids::timeline_detail(key),
            self.is_expanded(key),
            self.folds.since(key),
            window,
            cx,
        );
        self.hold(&item, window, cx);
        let body = items::item(self, ix, &item, lead, reveal, cx);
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
        self.sync_placeholder(session.agent, window, cx);
        let since = self.working_since(&session, cx);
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
            .child(self.header(&session, project.as_deref(), cx))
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
                    .child(list(self.list.clone(), cx.processor(Self::render_item)).size_full())
                    .test_support()
                    .vertical_scrollbar(&self.list)
                    .into_any_element()
            })
            .child(
                items::column(
                    v_flex()
                        .w_full()
                        .gap(space::S1)
                        .children(
                            (self.list.item_count() > 0)
                                .then(|| blank::resume_bar(&self.cockpit, &session, cx))
                                .flatten(),
                        )
                        .children(
                            (self.list.item_count() > 0)
                                .then(|| blank::silent_bar(&self.cockpit, &session, cx))
                                .flatten(),
                        )
                        .children(queue::queued_rows(self, session.id, cx))
                        .children(usage::status_line(
                            thinking::thinking_bar(&session, since, cx),
                            usage::usage_line(
                                &session,
                                block.is_none(),
                                composer::room(self.composer_width.get()),
                                cx,
                            ),
                        ))
                        .child(composer::composer(self, &session, window, cx)),
                )
                .flex_none()
                .pt(space::S2)
                .pb(space::S4),
            )
            .into_any_element()
    }
}
