mod menu;

use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{AgentStatus, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::Div;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, ElementId, Entity, SharedString, Stateful, Subscription,
    TestSupportExt, Window, div,
};

use crate::brands::stack_mark;
use crate::cockpit::{CenterView, Cockpit, GroupKey, sidebar_groups};
use crate::embers::embers;
use crate::format::age;
use crate::motion::{Reveal, Toggles, hover_fill};
use crate::status::gate_word;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::{
    ROW_GROUP, agent_mark, diff_stat, dot, gate_dot, glyph, inline_icon, row_icon,
};
use crate::{fill, ids, new_session, projects};

pub struct Sidebar {
    cockpit: Entity<Cockpit>,
    search: Entity<InputState>,
    collapsed: HashSet<GroupKey>,
    folds: Toggles<GroupKey>,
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
            folds: Toggles::default(),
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
        self.folds.mark(key, cx);
        cx.notify();
    }

    fn nav_row(
        id: &'static str,
        icon: IconName,
        label: &'static str,
        selected: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let (shown, track) = hover_fill(&ElementId::from(id), fill::hover(cx), window, cx);
        let theme = cx.theme();
        h_flex()
            .id(id)
            .group(ROW_GROUP)
            .h(size::ROW)
            .px(space::S2)
            .gap(space::S2)
            .rounded(radius::MD)
            .cursor_pointer()
            .bg(if selected { fill::selected(cx) } else { shown })
            .text_color(if selected {
                theme.foreground
            } else {
                theme.sidebar_foreground
            })
            .on_hover(track)
            .child(glyph(icon, size::ICON, selected, cx))
            .child(label)
    }

    fn group_header(
        &self,
        key: GroupKey,
        title: &str,
        empty: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let chevron = if self.is_collapsed(key) {
            IconName::ChevronRight
        } else {
            IconName::ChevronDown
        };
        let mark = match key {
            GroupKey::Pinned => glyph(IconName::Pin, size::ICON_SM, false, cx).into_any_element(),
            GroupKey::Working => {
                embers(size::ICON_SM, cx.theme().muted_foreground, None, 0).into_any_element()
            }
            GroupKey::Project(project) => {
                let state = self.cockpit.read(cx).state();
                let stack = state
                    .project(project)
                    .and_then(|project| project.stack.as_deref());
                stack_mark(stack, size::ICON, cx)
            }
            GroupKey::Other => glyph(IconName::Folder, size::ICON_SM, false, cx).into_any_element(),
        };
        let title = h_flex()
            .id(ids::sidebar_group(key))
            .flex_1()
            .min_w_0()
            .h_full()
            .gap(space::S2)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, cx)))
            .group(ROW_GROUP)
            .child(mark)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(title.to_owned())),
            )
            .when(!empty, |header| header.child(inline_icon(chevron)))
            .test_support();
        h_flex()
            .h(size::ROW)
            .mt(space::S3)
            .pl(space::S2)
            .pr(space::S1)
            .gap(space::S1)
            .type_meta()
            .font_medium()
            .text_color(cx.theme().muted_foreground)
            .child(title)
            .children(match key {
                GroupKey::Project(project) => Some(self.project_menu(project, cx)),
                _ => None,
            })
            .into_any_element()
    }

    fn session_row(
        &self,
        session: &Arc<TaskSession>,
        selected: bool,
        now: DateTime<Utc>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = session.id;
        let active = fill::selected(cx);
        let hover = fill::hover(cx);
        let (shown, track) = hover_fill(&ids::sidebar_session(id), hover, window, cx);
        let theme = cx.theme();
        let cockpit = self.cockpit.clone();
        let leading = agent_mark(
            session.agent,
            session.agent_status,
            selected,
            ids::pulse("sidebar", id),
            cx,
        );
        h_flex()
            .id(ids::sidebar_session(id))
            .group(ROW_GROUP)
            .h(size::ROW)
            .px(space::S2)
            .gap(space::S2)
            .rounded(radius::MD)
            .cursor_pointer()
            .bg(if selected { active } else { shown })
            .on_hover(track)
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
                row.child(said_dot(
                    ids::sidebar_waiting(id),
                    dot(theme.warning),
                    "Needs you",
                ))
            })
            .children(gate_dot(session.gate_status, cx).map(|dot| {
                let word = format!("Checks {}", gate_word(session.gate_status));
                said_dot(ids::sidebar_checks(id), dot, word)
            }))
            .child(if session.diff.files > 0 {
                diff_stat(session.diff.added, session.diff.removed, false, cx)
            } else {
                div()
                    .flex_none()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(age(session.updated_at, now)))
            })
            .test_support()
            .into_any_element()
    }
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search.read(cx).value();
        let now = time::now();
        let view = self.cockpit.read(cx);
        let at_home = view.view() == CenterView::Home;
        let selected = view.selected().filter(|_| !at_home);
        let groups: Vec<(GroupKey, String, Vec<Arc<TaskSession>>)> =
            sidebar_groups(view.state(), view.pinned(), &query)
                .into_iter()
                .map(|group| {
                    (
                        group.key,
                        group.title,
                        group.sessions.into_iter().cloned().collect(),
                    )
                })
                .collect();
        let mut rows = Vec::new();
        for (key, title, sessions) in groups {
            rows.push(self.group_header(key, &title, sessions.is_empty(), cx));
            let reveal = Reveal::new(
                &ids::sidebar_group(key),
                !self.is_collapsed(key),
                self.folds.since(key),
                window,
                cx,
            );
            if reveal.shown() && !sessions.is_empty() {
                let mut body = Vec::with_capacity(sessions.len());
                for session in &sessions {
                    body.push(self.session_row(
                        session,
                        selected == Some(session.id),
                        now,
                        window,
                        cx,
                    ));
                }
                let natural = size::ROW * body.len() as f32;
                rows.push(reveal.clip(v_flex().w_full().children(body), natural));
            }
        }
        let in_settings = self.cockpit.read(cx).view() == CenterView::Settings;
        let home_row = Self::nav_row(
            ids::SIDEBAR_HOME,
            IconName::House,
            "Home",
            at_home,
            window,
            cx,
        );
        let new_row = Self::nav_row(
            ids::SIDEBAR_NEW_SESSION,
            IconName::SquarePen,
            "New session",
            false,
            window,
            cx,
        );
        let add_row = Self::nav_row(
            ids::SIDEBAR_ADD_PROJECT,
            IconName::FolderPlus,
            "Add project",
            false,
            window,
            cx,
        );
        let settings_row = Self::nav_row(
            ids::SIDEBAR_SETTINGS,
            IconName::Settings,
            "Settings",
            in_settings,
            window,
            cx,
        );
        let theme = cx.theme();
        let home = self.cockpit.clone();
        let launcher = self.cockpit.clone();
        let adder = self.cockpit.clone();
        rows.push(
            add_row
                .mt(space::S3)
                .text_color(theme.muted_foreground)
                .on_click(move |_, window, cx| {
                    projects::pick(&adder, window, cx, |_, _, _| {});
                })
                .test_support()
                .into_any_element(),
        );
        let opener = self.cockpit.clone();
        rows.push(
            settings_row
                .when(!in_settings, |row| row.text_color(theme.muted_foreground))
                .on_click(move |_, _, cx| {
                    opener.update(cx, |cockpit, cx| cockpit.show_settings(cx));
                })
                .test_support()
                .into_any_element(),
        );
        v_flex()
            .size_full()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .child(
                v_flex()
                    .flex_none()
                    .px(space::S2)
                    .pt(space::S2)
                    .gap(space::S0_5)
                    .child(
                        home_row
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
                                        div().pr(space::S1).child(
                                            row_icon(IconName::Search)
                                                .text_color(theme.muted_foreground),
                                        ),
                                    ),
                            )
                            .test_support(),
                    )
                    .child(
                        new_row
                            .on_click(move |_, window, cx| {
                                new_session::open(&launcher, None, window, cx);
                            })
                            .test_support(),
                    ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    v_flex()
                        .id(ids::SIDEBAR_GROUPS)
                        .size_full()
                        .px(space::S2)
                        .pb(space::S3)
                        .children(rows)
                        .overflow_y_scrollbar(),
                ),
            )
    }
}

fn said_dot(id: ElementId, dot: Div, word: impl Into<SharedString>) -> impl IntoElement {
    let word = word.into();
    div()
        .id(id)
        .flex_none()
        .child(dot)
        .tooltip(move |window, cx| Tooltip::new(word.clone()).build(window, cx))
        .test_support()
}
