mod actions;
pub(crate) mod along;
mod apart;
mod arrivals;
pub(crate) mod back;
pub(crate) mod beside;
mod blank;
mod board_line;
mod broke;
mod by_usta;
pub(crate) mod cards;
mod changing;
mod chapter;
mod choices;
mod clear;
mod clock;
pub(crate) mod composer;
mod composer_keys;
mod composer_state;
pub(crate) mod controls;
pub(crate) mod crew;
mod decided;
mod drafts;
mod edge;
pub(crate) mod effort;
pub(crate) mod effort_face;
mod entry;
mod feed;
mod figure;
mod found;
mod goal;
pub(crate) mod goal_card;
mod guests;
mod header;
mod hold;
mod input;
mod item;
mod items;
mod jump;
mod keys;
mod leads;
mod leaving;
mod life;
mod message_acts;
pub(crate) mod notice;
mod pages;
mod pair;
mod passing;
mod paths;
mod prompt;
pub(crate) mod queue;
pub(crate) mod reader;
mod recall;
mod rows;
mod rule;
mod run;
mod said;
mod setting;
mod settling;
pub(crate) mod sheet;
pub(crate) mod shelf;
mod side_talk;
pub(crate) mod slash;
pub(crate) mod slash_list;
mod standing;
mod status_line;
mod stop;
pub(crate) mod subagent;
mod tasks;
mod thinking;
mod unsent;
mod walk;
mod win;
mod workline;

use ade_words as say;
pub(crate) use chapter::opens_a_chapter;
use composer_state::{EffortState, GoalState, SlashState};
pub(crate) use items::body_of;
pub(crate) use jump::jump_button;
use queue::QueueState;
use reader::Reading;
pub(crate) use said::{first_sentences, first_words, said};

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use ade_core::{AgentKind, EventId, SessionId};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::slider::SliderEvent;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, FocusHandle, FollowMode, ListAlignment, ListState, Pixels, Subscription,
    WeakEntity, Window, div,
};

use crate::board::Moved;
use crate::cockpit::{Change, Cockpit, ToTheChat};
use crate::drawing;
use crate::focus::Walk;
use crate::look::Look;
use crate::motion::{Edge, Toggles};
use crate::status::{agent_name, name_of};
use crate::steady::Steady;
use crate::text_size;
use crate::theme::layout;
use crate::tokens::{answer, sheet as paper, size, space, workline as line};
use crate::triage::Triage;
use crate::variants::strip::after_the_choice;
use crate::widgets::quiet;
use crate::workline::WorkLine;
use crew::Crews;

pub struct SessionView {
    cockpit: Entity<Cockpit>,
    shown: Option<SessionId>,
    list: ListState,
    steady: Steady<EventId>,
    expanded: HashSet<EventId>,
    choices: HashMap<EventId, usize>,
    replied: HashSet<EventId>,
    readings: HashMap<EventId, Reading>,
    pastes: HashMap<EventId, prompt::Paste>,
    page_room: Pixels,
    trimmed: u64,
    sought: Option<pages::Sought>,
    found: found::Found,
    working: HashMap<SessionId, Instant>,
    finished: HashMap<SessionId, thinking::Finished>,
    folds: Toggles<EventId>,
    crews: Crews,
    leaving: Vec<leaving::Leaving>,
    last_seen: Option<cards::LastSeen>,
    settling: Option<settling::Settling>,
    leans_in: bool,
    reads_on: Rc<Cell<bool>>,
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
    places: Walk<usize>,
    walking: bool,
    way_back: FocusHandle,
    drafts: drafts::Drafts,
    changes: changing::Changes,
    pencil: FocusHandle,
    rules: rule::Rules,
    tells_the_way_up: Option<SessionId>,
    shelf: shelf::Shelf,
    recall: Option<recall::Recall>,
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
    pair: pair::Paired,
    life: life::Life,
    pointed: Option<EventId>,
    triage: Option<WeakEntity<Triage>>,
    side_sheet: side_talk::SideSheet,
    line: Entity<WorkLine>,
    _subscriptions: [Subscription; 11],
}

impl SessionView {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = input::placeholder(agent_name(AgentKind::Claude), false, false);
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
        let reads_on = Self::notes_who_reads_on(&list);
        let steady = Steady::over(&list, drawing::is_laid);
        text_size::keeps_its_rows_whole(&list, cx);
        cx.observe_global::<Look>(|this, _| this.pastes.clear())
            .detach();
        let subscriptions =
            [
                cx.observe_in(&cockpit, window, |this, _, window, cx| {
                    if this.is_behind() {
                        return;
                    }
                    this.follow_selection(window, cx);
                    this.follow_the_agent(window, cx);
                    this.asks_when_it_broke(cx);
                    this.flush_queue(cx);
                }),
                cx.subscribe_in(&cockpit, window, |this, _, change: &Change, window, cx| {
                    match *change {
                        Change::Draft(_) | Change::HistoryRenewed if this.is_behind() => {}
                        Change::Draft(_) => this.take_drafts(window, cx),
                        Change::HistoryRenewed => this.keep_all_unsent(cx),
                        change => this.apply(change, window, cx),
                    }
                }),
                cx.subscribe_in(
                    &cockpit,
                    window,
                    |this, _, given: &ToTheChat, window, cx| {
                        if !this.is_behind() {
                            this.takes_a_place(given.0.as_deref(), window, cx);
                        }
                    },
                ),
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
                            this.tells_the_way_up = None;
                            this.slash.restart();
                            if let Some(shown) = this.shown {
                                this.shelf.take_the_promise_back(shown);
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
                cx.observe_window_activation(window, |_, _, cx| cx.notify()),
                cx.observe(&effort_slider, |_, _, cx| cx.notify()),
                cx.observe(&terminals, |_, _, cx| cx.notify()),
                cx.subscribe(&desk, |_, _, _: &Moved, cx| cx.notify()),
                cx.on_app_quit(Self::save_unsent),
            ];
        paths::stands(cockpit.downgrade(), cx);
        let line = cx.entity();
        let line = cx.new(|cx| WorkLine::new(cockpit.clone(), &line, cx));
        cx.subscribe(&line, |this, _, goes, cx| {
            this.goes_along_the_line(*goes, cx)
        })
        .detach();
        Self {
            cockpit,
            shown: None,
            list,
            steady,
            expanded: HashSet::new(),
            choices: HashMap::new(),
            replied: HashSet::new(),
            readings: HashMap::new(),
            pastes: HashMap::new(),
            page_room: size::PLAN.px(),
            trimmed: 0,
            sought: None,
            found: found::Found::default(),
            working: HashMap::new(),
            finished: HashMap::new(),
            folds: Toggles::default(),
            crews: Crews::default(),
            leaving: Vec::new(),
            last_seen: None,
            settling: None,
            leans_in: false,
            reads_on,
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
            places: Walk::new(cx),
            walking: false,
            way_back: cx.focus_handle(),
            drafts: drafts::Drafts::default(),
            changes: changing::Changes::default(),
            pencil: cx.focus_handle().tab_stop(true),
            rules: rule::Rules::new(cx),
            tells_the_way_up: None,
            shelf: shelf::Shelf::default(),
            recall: None,
            room: Rc::new(Cell::new(paper::ANNOTATED.px())),
            feed: Rc::new(Cell::new(layout::WINDOW_HEIGHT)),
            arrivals: arrivals::Arrivals::default(),
            clock: clock::Clock::default(),
            hold: hold::Hold::default(),
            texts: edge::Texts::default(),
            figures: figure::Figures::default(),
            notice: notice::NoticeState::default(),
            blank: blank::Blank::default(),
            keeping: unsent::Keeping::default(),
            pair: pair::Paired::default(),
            life: life::Life::default(),
            pointed: None,
            triage: None,
            side_sheet: side_talk::SideSheet::default(),
            line,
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
}

impl Render for SessionView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.is_behind() {
            return self.stands_behind(window, cx);
        }
        let view = self.cockpit.read(cx);
        let Some(session) = view.selected_session().cloned() else {
            return quiet(say::session::no_session_open(), cx).into_any_element();
        };
        let project = view.state().project_of(&session).cloned();
        self.stand_while_rows_open(window, cx);
        self.stand_while_it_settles();
        self.texts.turn();
        self.step_into_feed(window, cx);
        self.sync_placeholder(name_of(&session), window, cx);
        let since = self.working_since(&session, cx);
        let block = self.cockpit.read(cx).send_block(cx);
        self.forget_goal_if_gone(
            &session,
            block != Some(crate::cockpit::SendBlock::NotRunning),
        );
        let folded = block == Some(crate::cockpit::SendBlock::CardOpen);
        self.leans_in &= folded;
        let is_tall = window.viewport_size().height >= answer::TALL_WINDOW;
        let has_a_line = !folded || is_tall || !self.follows_the_end();
        let foot = self.foot_under(&session, folded, window, cx);
        self.stand_on(foot);
        self.note_the_turn(session.agent_status);
        self.hide_what_is_told_below(cx);
        self.begin_frame();
        let sheet = self.sheet();
        let is_aside = self.cockpit.read(cx).shows_the_chat_aside();
        let head = (!is_aside).then(|| self.head(&session, project.as_deref(), window, cx));
        let side_sheet = self.side_sheet(&session, sheet, window, cx);
        let is_lined = self.has_a_line(session.id, cx);
        let first = self.first_message(session.id, window, cx);
        let is_blank = first.is_none() && self.list.item_count() == 0;
        let has_words = !is_blank && self.may_have_a_line(&session, cx);
        let tasks = (self.tasks_open(), self.tasks_since);
        let tasks = (!is_lined).then(|| (tasks.0, Edge::shown(tasks.0, tasks.1, window, cx)));
        v_flex()
            .relative()
            .size_full()
            .child(sheet::measured(
                self.room.clone(),
                |at| at.size.width,
                cx.entity(),
            ))
            .children(head.map(IntoElement::into_any_element))
            .children(has_words.then(|| div().flex_none().w_full().h(line::UNDER)))
            .children(self.strip_of_the_triage(sheet, window, cx))
            .children(self.keys_of_the_line(cx))
            .children(tasks.and_then(|tasks| tasks::checklist(&session, tasks, sheet, cx)))
            .children(goal_card::card(self, &session, block.is_none(), sheet, cx))
            .child(match first {
                Some(first) => first,
                None if is_blank => blank::blank(self, &session, window, cx),
                None => self.timeline(&session, sheet, window, cx),
            })
            .child(
                v_flex()
                    .relative()
                    .w_full()
                    .flex_none()
                    .gap(space::S1)
                    .pb(space::S2)
                    .bg(cx.theme().background)
                    .child(self.measured_foot())
                    .children(
                        queue::queued_rows(self, session.id, cx)
                            .map(|queue| sheet.row(None, queue)),
                    )
                    .children(has_a_line.then(|| self.status(&session, since, window, cx)))
                    .children(
                        after_the_choice(&self.cockpit, session.id, cx)
                            .map(|strip| sheet.row(None, strip)),
                    )
                    .child(sheet.row(None, composer::composer(self, &session, window, cx)))
                    .children(side_sheet),
            )
            .into_any_element()
    }
}
