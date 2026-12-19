use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{AgentStatus, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::Div;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, SharedString, Stateful, Subscription, TestSupportExt, Window, div,
};

use crate::cockpit::{CenterView, Cockpit, GroupKey, SidebarGroup, sidebar_groups};
use crate::format::age;
use crate::ids;
use crate::theme::layout;
use crate::widgets::{diff_stat, dot, inline_icon, pulsing_dot, row_icon};

const NEW_SESSION_HINT: &str = "Starting a session arrives with the session terminal";
const DIMMED: f32 = 0.5;

pub struct Sidebar {
    cockpit: Entity<Cockpit>,
    search: Entity<InputState>,
    collapsed: HashSet<GroupKey>,
    _subscriptions: [Subscription; 2],
}

impl Sidebar {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let subscriptions = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];
        Self {
            cockpit,
            search,
            collapsed: HashSet::new(),
            _subscriptions: subscriptions,
        }
    }

    pub fn is_collapsed(&self, key: GroupKey) -> bool {
        self.collapsed.contains(&key)
    }

    fn toggle(&mut self, key: GroupKey, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
        cx.notify();
    }

    fn nav_row(id: &'static str, icon: IconName, label: &'static str) -> Stateful<Div> {
        h_flex()
            .id(id)
            .h_8()
            .px_2()
            .gap_2()
            .rounded_md()
            .child(row_icon(icon))
            .child(label)
    }

    fn group_header(&self, group: &SidebarGroup<'_>, cx: &Context<Self>) -> AnyElement {
        let key = group.key;
        let chevron = if self.is_collapsed(key) {
            IconName::ChevronRight
        } else {
            IconName::ChevronDown
        };
        h_flex()
            .id(ids::sidebar_group(key))
            .h_7()
            .mt_3()
            .px_2()
            .gap_1()
            .text_sm()
            .font_medium()
            .text_color(cx.theme().muted_foreground)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, cx)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(group.title.clone())),
            )
            .when(!group.sessions.is_empty(), |header| {
                header.child(Icon::new(chevron).xsmall())
            })
            .test_support()
            .into_any_element()
    }

    fn session_row(
        &self,
        session: &Arc<TaskSession>,
        selected: bool,
        now: DateTime<Utc>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let id = session.id;
        let active = theme.sidebar_accent;
        let cockpit = self.cockpit.clone();
        let leading = if session.agent_status == AgentStatus::Working {
            div()
                .size(layout::ICON_ROW)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .child(pulsing_dot(ids::pulse("sidebar", id), theme.foreground))
                .into_any_element()
        } else {
            row_icon(IconName::MessageSquare)
                .text_color(theme.muted_foreground)
                .into_any_element()
        };
        h_flex()
            .id(ids::sidebar_session(id))
            .h_8()
            .px_2()
            .gap_2()
            .rounded_md()
            .cursor_pointer()
            .when(selected, |row| row.bg(active))
            .hover(move |style| style.bg(active))
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.open_session(id, cx))
            })
            .child(leading)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(session.title.clone())),
            )
            .when(session.agent_status == AgentStatus::NeedsYou, |row| {
                row.child(dot(theme.warning))
            })
            .child(if session.diff.files > 0 {
                diff_stat(session.diff.added, session.diff.removed, false, cx)
            } else {
                div()
                    .flex_none()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(age(session.updated_at, now)))
            })
            .test_support()
            .into_any_element()
    }
}

impl Render for Sidebar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let view = self.cockpit.read(cx);
        let query = self.search.read(cx).value();
        let now = time::now();
        let at_home = view.view() == CenterView::Home;
        let selected = view.selected().filter(|_| !at_home);
        let mut rows = Vec::new();
        for group in sidebar_groups(view.state(), view.pinned(), &query) {
            rows.push(self.group_header(&group, cx));
            if !self.is_collapsed(group.key) {
                rows.extend(group.sessions.iter().map(|session| {
                    self.session_row(session, selected == Some(session.id), now, cx)
                }));
            }
        }
        let home = self.cockpit.clone();
        let active = theme.sidebar_accent;
        v_flex()
            .size_full()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .child(
                v_flex()
                    .flex_none()
                    .px_2()
                    .pt_2()
                    .gap_0p5()
                    .child(
                        Self::nav_row(ids::SIDEBAR_HOME, IconName::House, "Home")
                            .cursor_pointer()
                            .when(at_home, |row| row.bg(active))
                            .hover(move |style| style.bg(active))
                            .on_click(move |_, _, cx| {
                                home.update(cx, |cockpit, cx| cockpit.show_home(cx));
                            })
                            .test_support(),
                    )
                    .child(
                        div()
                            .id(ids::SIDEBAR_SEARCH)
                            .child(
                                Input::new(&self.search)
                                    .small()
                                    .appearance(false)
                                    .cleanable(true)
                                    .prefix(
                                        inline_icon(IconName::Search)
                                            .text_color(theme.muted_foreground),
                                    ),
                            )
                            .test_support(),
                    )
                    .child(
                        Self::nav_row(ids::SIDEBAR_NEW_SESSION, IconName::SquarePen, "New session")
                            .opacity(DIMMED)
                            .tooltip(|window, cx| Tooltip::new(NEW_SESSION_HINT).build(window, cx))
                            .test_support(),
                    ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    v_flex()
                        .id(ids::SIDEBAR_GROUPS)
                        .size_full()
                        .px_2()
                        .pb_3()
                        .children(rows)
                        .overflow_y_scrollbar(),
                ),
            )
    }
}
