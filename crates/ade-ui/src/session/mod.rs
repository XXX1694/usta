mod actions;
mod arrivals;
pub(crate) mod beside;
mod blank;
mod board_line;
pub(crate) mod cards;
mod clear;
mod clock;
pub(crate) mod composer;
mod composer_keys;
mod composer_state;
pub(crate) mod controls;
pub(crate) mod crew;
mod drafts;
mod edge;
pub(crate) mod effort;
pub(crate) mod effort_face;
mod entry;
mod feed;
mod figure;
mod goal;
pub(crate) mod goal_card;
mod header;
mod hold;
mod input;
mod items;
mod jump;
mod keys;
mod leaving;
pub(crate) mod notice;
mod prompt;
pub(crate) mod queue;
pub(crate) mod reader;
mod recall;
mod rows;
mod run;
mod said;
mod setting;
pub(crate) mod sheet;
pub(crate) mod slash;
pub(crate) mod slash_list;
mod status_line;
mod stop;
pub(crate) mod subagent;
mod tasks;
mod thinking;
mod unsent;
pub(crate) mod usage;
mod walk;

use composer_state::{EffortState, GoalState, SlashState};
use items::{Place, Shape};
pub(crate) use jump::jump_button;
use queue::QueueState;
use reader::Reading;
pub(crate) use said::{first_sentences, first_words, said};

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use ade_core::{AgentKind, AgentStatus, EventId, SessionId, TimelineItem};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::SliderEvent;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, ExternalPaths, FollowMode, ListAlignment, ListState, Pixels,
    Subscription, TestSupportExt, Window, div, list,
};

use crate::board::Moved;
use crate::cockpit::{Change, Cockpit};
use crate::column_head;
use crate::focus::Walk;
use crate::ids;
use crate::motion::{Edge, Reveal, Toggles};
use crate::theme::layout;
use crate::tokens::{sheet as paper, size, space};
use crate::widgets::quiet;
use crew::{Crews, Part};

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
    working: HashMap<SessionId, Instant>,
    finished: HashMap<SessionId, thinking::Finished>,
    folds: Toggles<EventId>,
    crews: Crews,
    leaving: Option<leaving::Leaving>,
    tasks_open: Option<bool>,
    tasks_since: Option<Instant>,
    composer: Entity<TextareaState>,
    placeholder: String,
    effort: EffortState,
    slash: SlashState,
    goal: GoalState,
    queue: QueueState,
    cards: cards::HeldCards,
    cards_in_sight: bool,
    spent: Option<cards::Spent>,
    walk: Walk<walk::Spot>,
    walking: bool,
    drafts: drafts::Drafts,
    recall: Option<recall::Recall>,
    composer_width: Rc<Cell<Pixels>>,
    room: Rc<Cell<Pixels>>,
    feed: Rc<Cell<Pixels>>,
    arrivals: arrivals::Arrivals,
    clock: clock::Clock,
    hold: hold::Hold,
    texts: edge::Texts,
    figures: figure::Figures,
    notice: notice::NoticeState,
    blank: blank::Blank,
    keeping: unsent::Keeping,
    _subscriptions: [Subscription; 9],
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
        let desk = cockpit.read(cx).desk().clone();
        let list = ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW);
        list.set_follow_mode(FollowMode::Tail);
        let subscriptions =
            [
                cx.observe_in(&cockpit, window, |this, _, window, cx| {
                    this.follow_selection(window, cx);
                    this.follow_the_agent(window, cx);
                    this.flush_queue(cx);
                }),
                cx.subscribe_in(&cockpit, window, |this, _, change: &Change, window, cx| {
                    match *change {
                        Change::Draft(_) => this.take_drafts(window, cx),
                        Change::HistoryRenewed => this.keep_all_unsent(cx),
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
                        } if !this.is_a_spent_enter(cx) => this.send(*secondary, window, cx),
                        InputEvent::Change => {
                            this.recall = None;
                            this.spent = None;
                            this.slash.restart();
                            if let Some(shown) = this.shown {
                                this.keep_unsent(shown, cx);
                            }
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
                cx.subscribe(&desk, |_, _, _: &Moved, cx| cx.notify()),
                cx.on_app_quit(Self::save_unsent),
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
            working: HashMap::new(),
            finished: HashMap::new(),
            folds: Toggles::default(),
            crews: Crews::default(),
            leaving: None,
            tasks_open: None,
            tasks_since: None,
            composer,
            placeholder,
            effort: EffortState::new(effort_slider, cx.focus_handle()),
            slash: SlashState::default(),
            goal: GoalState::default(),
            queue: QueueState::default(),
            cards: cards::HeldCards::default(),
            cards_in_sight: false,
            spent: None,
            walk: Walk::new(cx),
            walking: false,
            drafts: drafts::Drafts::default(),
            recall: None,
            composer_width: Rc::new(Cell::new(crate::tokens::width::COMPOSER_ROOMY)),
            room: Rc::new(Cell::new(paper::ANNOTATED)),
            feed: Rc::new(Cell::new(layout::WINDOW_HEIGHT)),
            arrivals: arrivals::Arrivals::default(),
            clock: clock::Clock::default(),
            hold: hold::Hold::default(),
            texts: edge::Texts::default(),
            figures: figure::Figures::default(),
            notice: notice::NoticeState::default(),
            blank: blank::Blank::default(),
            keeping: unsent::Keeping::default(),
            _subscriptions: subscriptions,
        }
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
        let leads_before = ix.checked_sub(1).and_then(|at| self.crew_lead(at, cx));
        let place = Place {
            before: match leads_before {
                Some(_) => Some(Shape::Block),
                None => before.map(Shape::of),
            },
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
        self.wake_until_ready(key, window, cx);
        self.count_along(&item, cx);
        if let TimelineItem::Prompt(event) = &item {
            self.keep_paste(event);
        }
        if let Some(Part::Leads(crew)) = self.crew_at(ix, cx) {
            for member in crew.iter().map(|member| member.key()) {
                if self.is_expanded(member) {
                    self.readings
                        .entry(member)
                        .or_insert_with(|| Reading::new(cx));
                    self.page_room = cards::room(true, window);
                }
            }
        }
        let is_twice = self.is_told_below(&item, cx) || self.is_told_by_its_call(ix, &item, cx);
        let follows = matches!(self.crew_at(ix, cx), Some(Part::Follows));
        if self.is_silent(&item, cx) || is_twice || follows {
            let left = self.left_after(key, window, cx);
            let nothing = left.unwrap_or_else(|| div().into_any_element());
            return self.held(ix, &item, nothing, cx).into_any_element();
        }
        self.keep_text(&item, cx);
        self.keep_figure(&item, cx);
        let body = items::item(self, ix, &item, place, window, cx);
        let body = self.placed(&item, place, body, window, cx);
        let body = match self.left_after(key, window, cx) {
            Some(left) => v_flex().w_full().child(body).child(left).into_any_element(),
            None => body,
        };
        self.held(ix, &item, body, cx).into_any_element()
    }
}

impl Render for SessionView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.cockpit.read(cx);
        let Some(session) = view.selected_session().cloned() else {
            return quiet("No session open", cx).into_any_element();
        };
        let project = view.state().project_of(&session).cloned();
        if self.folds.moving(cx) || self.crews_move(cx) {
            self.list.pause_following_tail();
        }
        self.texts.turn();
        self.step_into_feed(window, cx);
        self.sync_placeholder(session.agent, window, cx);
        let since = self.working_since(&session, cx);
        let block = self.cockpit.read(cx).send_block(cx);
        self.forget_goal_if_gone(
            &session,
            block != Some(crate::cockpit::SendBlock::NotRunning),
        );
        let folded = block == Some(crate::cockpit::SendBlock::CardOpen);
        let foot = self.foot_under(&session, folded, window, cx);
        self.stand_on(foot);
        self.note_the_turn(session.agent_status);
        self.hide_what_is_told_below(cx);
        self.begin_frame();
        let sheet = self.sheet();
        v_flex()
            .relative()
            .size_full()
            .child(sheet::measured(
                self.room.clone(),
                |at| at.size.width,
                cx.entity(),
            ))
            .on_drop(cx.listener(|view, dropped: &ExternalPaths, window, cx| {
                view.drop_files(dropped, window, cx);
            }))
            .child(self.header(&session, project.as_deref(), window, cx))
            .children(tasks::checklist(
                &session,
                (
                    self.tasks_open(),
                    Edge::shown(self.tasks_open(), self.tasks_since, window, cx),
                ),
                sheet,
                cx,
            ))
            .children(goal_card::card(self, &session, block.is_none(), sheet, cx))
            .child(if self.list.item_count() == 0 {
                blank::blank(self, &session, window, cx)
            } else {
                div()
                    .id(ids::SESSION_TIMELINE)
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(self.feed_keys(cx))
                    .child(self.measured_feed())
                    .child(list(self.list.clone(), cx.processor(Self::render_item)).size_full())
                    .child(sheet::measured(
                        self.feed.clone(),
                        |at| at.size.height,
                        cx.entity(),
                    ))
                    .child(edge::clean_start(sheet, cx))
                    .when(self.scrolled_under(&session), |feed| {
                        feed.child(column_head::edge(cx).top_0())
                    })
                    .when(!self.list.is_following_tail(), |feed| {
                        feed.child(column_head::edge(cx).bottom_0())
                    })
                    .test_support()
                    .vertical_scrollbar(&self.list)
                    .child(jump::watched(self, cx))
                    .into_any_element()
            })
            .child(
                v_flex()
                    .relative()
                    .w_full()
                    .flex_none()
                    .gap(space::S1)
                    .pb(space::S4)
                    .bg(cx.theme().background)
                    .child(self.measured_foot())
                    .children(
                        queue::queued_rows(self, session.id, cx)
                            .map(|queue| sheet.row(None, queue)),
                    )
                    .children(
                        (!folded || !self.list.is_following_tail())
                            .then(|| self.status(&session, since, window, cx)),
                    )
                    .child(sheet.row(None, composer::composer(self, &session, window, cx))),
            )
            .into_any_element()
    }
}
