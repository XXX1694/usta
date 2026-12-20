mod blank;
mod cards;
mod composer;
mod input;
mod items;
mod run;
mod said;
mod tasks;

use std::collections::{HashMap, HashSet};

use ade_core::{
    AgentKind, EventId, Project, SessionId, TaskSession, TimelineChange, TimelineItem, UserReply,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, FollowMode, ListAlignment, ListState, SharedString,
    Subscription, TestSupportExt, Window, div, list,
};

use crate::cockpit::{Change, Cockpit};
use crate::ids;
use crate::status::agent_name;
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::widgets::{agent_mark, diff_stat, gate_chip, quiet, status_chip};

pub struct SessionView {
    cockpit: Entity<Cockpit>,
    shown: Option<SessionId>,
    list: ListState,
    expanded: HashSet<EventId>,
    choices: HashMap<EventId, usize>,
    replied: HashSet<EventId>,
    trimmed: u64,
    tasks_open: bool,
    composer: Entity<TextareaState>,
    placeholder_for: AgentKind,
    _subscriptions: [Subscription; 3],
}

impl SessionView {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder_for = AgentKind::Claude;
        let composer = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .placeholder(input::placeholder(placeholder_for))
                .submit_on_enter(true)
        });
        let list = ListState::new(0, ListAlignment::Top, layout::LIST_OVERDRAW);
        list.set_follow_mode(FollowMode::Tail);
        let subscriptions =
            [
                cx.observe(&cockpit, |this, _, cx| this.follow_selection(cx)),
                cx.subscribe_in(&cockpit, window, |this, _, change: &Change, window, cx| {
                    match *change {
                        Change::Draft(_) => this.take_drafts(window, cx),
                        change => this.apply(change, cx),
                    }
                }),
                cx.subscribe_in(
                    &composer,
                    window,
                    |this, _, event: &InputEvent, window, cx| {
                        if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
                            this.send(window, cx);
                        }
                    },
                ),
            ];
        Self {
            cockpit,
            shown: None,
            list,
            expanded: HashSet::new(),
            choices: HashMap::new(),
            replied: HashSet::new(),
            trimmed: 0,
            tasks_open: true,
            composer,
            placeholder_for,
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

    pub fn tasks_open(&self) -> bool {
        self.tasks_open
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
        let dropped = usize::try_from(trimmed.saturating_sub(self.trimmed))
            .unwrap_or(usize::MAX)
            .min(self.list.item_count());
        self.trimmed = trimmed;
        if dropped > 0 {
            self.list.splice(0..dropped, 0);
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
                if let TimelineChange::Changed { at } = change
                    && let Some(row) = self.row_now(at, trimmed_before)
                {
                    self.list.remeasure_items(row..row + 1);
                }
            }
            Change::TimelineTrimmed(session) if Some(session) == self.shown => {
                self.sync_list(cx);
            }
            _ => {}
        }
    }

    fn toggle(&mut self, key: EventId, ix: usize, cx: &mut Context<Self>) {
        if !self.expanded.remove(&key) {
            self.expanded.insert(key);
        }
        self.list.remeasure_items(ix..ix + 1);
        cx.notify();
    }

    fn choose(&mut self, question: EventId, option: usize, cx: &mut Context<Self>) {
        self.choices.insert(question, option);
        cx.notify();
    }

    fn toggle_tasks(&mut self, cx: &mut Context<Self>) {
        self.tasks_open = !self.tasks_open;
        cx.notify();
    }

    fn reply(&mut self, card: EventId, reply: UserReply, cx: &mut Context<Self>) {
        if self.replied.contains(&card) {
            return;
        }
        if self.cockpit.read(cx).reply(reply) {
            self.replied.insert(card);
            cx.notify();
        }
    }

    fn item_at(&self, ix: usize, cx: &App) -> Option<(TimelineItem, Option<&'static str>)> {
        let cockpit = self.cockpit.read(cx);
        let session = cockpit.state().session(self.shown?)?;
        let items = cockpit.state().timeline(session.id)?.items();
        let item = items.get(ix)?.clone();
        let after_prompt = ix
            .checked_sub(1)
            .and_then(|before| items.get(before))
            .is_none_or(TimelineItem::is_prompt);
        let lead = (after_prompt && !item.is_prompt()).then(|| agent_name(session.agent));
        Some((item, lead))
    }

    fn render_item(&mut self, ix: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.item_at(ix, cx) {
            Some((item, lead)) => items::item(self, ix, &item, lead, cx),
            None => div().into_any_element(),
        }
    }

    fn header(&self, session: &TaskSession, project: Option<&Project>, cx: &App) -> Div {
        let theme = cx.theme();
        let view = self.cockpit.read(cx);
        let id = session.id;
        let pinned = view.is_pinned(id);
        let collapsed = view.panel_collapsed();
        let pin = self.cockpit.clone();
        let panel = self.cockpit.clone();
        let place = [
            project.map(|project| project.name.clone()),
            session.branch.clone(),
            session.slot.map(|slot| format!("worktree {slot}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        h_flex()
            .flex_none()
            .h(size::BAR)
            .pl(space::S6)
            .pr(space::S3)
            .gap(space::S3)
            .border_b_1()
            .border_color(theme.border)
            .child(agent_mark(
                session.agent,
                session.agent_status,
                true,
                ids::pulse("header", id),
                cx,
            ))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_medium()
                    .child(SharedString::from(session.title.clone())),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(place)),
            )
            .child(div().flex_1())
            .when(session.diff.files > 0, |header| {
                header.child(diff_stat(
                    session.diff.added,
                    session.diff.removed,
                    true,
                    cx,
                ))
            })
            .children(
                gate_chip(session.gate_status, cx)
                    .map(|chip| chip.id(ids::SESSION_CHECKS).test_support()),
            )
            .child(status_chip(session.agent_status, cx))
            .child(
                h_flex()
                    .flex_none()
                    .gap(space::S0_5)
                    .children(project.map(|_| run::run_button(&self.cockpit, id, cx)))
                    .child(
                        Button::new(ids::SESSION_PIN)
                            .ghost()
                            .small()
                            .icon(if pinned {
                                IconName::PinOff
                            } else {
                                IconName::Pin
                            })
                            .tooltip(if pinned { "Unpin" } else { "Pin" })
                            .on_click(move |_, _, cx| {
                                pin.update(cx, |cockpit, cx| cockpit.toggle_pin(id, cx));
                            }),
                    )
                    .child(
                        Button::new(ids::SESSION_PANEL_TOGGLE)
                            .ghost()
                            .small()
                            .icon(if collapsed {
                                IconName::PanelRightOpen
                            } else {
                                IconName::PanelRightClose
                            })
                            .tooltip(if collapsed {
                                "Show panel"
                            } else {
                                "Hide panel"
                            })
                            .on_click(move |_, _, cx| {
                                panel.update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
                            }),
                    ),
            )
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
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .child(self.header(&session, project.as_deref(), cx))
            .children(tasks::checklist(&session, self.tasks_open, cx).map(items::column))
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
                        .children(composer::usage_line(&session, cx))
                        .child(composer::composer(self, &session, cx)),
                )
                .flex_none()
                .pt(space::S2)
                .pb(space::S4),
            )
            .into_any_element()
    }
}
