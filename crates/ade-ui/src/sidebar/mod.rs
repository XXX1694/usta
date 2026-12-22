mod earlier;
mod foot;
mod group;
mod keys;
mod menu;
mod nav;
mod row;

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{Project, ProjectId, SessionId, TaskSession, time};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, Focusable as _, Pixels, ScrollHandle, Subscription, Task,
    TestSupportExt, Window, canvas, div,
};

use crate::cockpit::{CenterView, Cockpit, GroupKey, sidebar_groups};
use crate::column_head::{self, Rule};
use crate::focus::Walk;
use crate::motion::{Reveal, Toggles};
use crate::page::scrolled;
use crate::shortcuts::NewSession;
use crate::tokens::{Type, motion, space};
use crate::{ids, new_session};
use keys::Spot;
use nav::{hint, nav_row};

const NOTHING_FOUND: &str = "No matches";

pub struct Sidebar {
    cockpit: Entity<Cockpit>,
    search: Entity<InputState>,
    collapsed: HashSet<GroupKey>,
    folds: Toggles<GroupKey>,
    walk: Walk<Spot>,
    scroll: ScrollHandle,
    overflows: Rc<Cell<bool>>,
    pointed: Option<SessionId>,
    _ages: Task<()>,
    _subscriptions: [Subscription; 3],
}

struct Group {
    key: GroupKey,
    title: String,
    project: Option<Arc<Project>>,
    sessions: Vec<Arc<TaskSession>>,
}

impl Sidebar {
    pub fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let subscriptions = [
            cx.observe(&cockpit, |_, _, cx| cx.notify()),
            cx.observe(&search, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(
                    event,
                    InputEvent::Change | InputEvent::Focus | InputEvent::Blur
                ) {
                    cx.notify();
                }
            }),
        ];
        Self {
            cockpit,
            search,
            collapsed: HashSet::new(),
            folds: Toggles::default(),
            walk: Walk::new(cx),
            scroll: ScrollHandle::new(),
            overflows: Rc::default(),
            pointed: None,
            _ages: Self::keep_ages(cx),
            _subscriptions: subscriptions,
        }
    }

    fn overflow_watch(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (scroll, overflows) = (self.scroll.clone(), Rc::clone(&self.overflows));
        let view = cx.entity();
        canvas(
            move |_, window, cx| {
                let found = scroll.max_offset().y > Pixels::ZERO;
                if overflows.replace(found) != found {
                    window.defer(cx, move |_, cx| view.update(cx, |_, cx| cx.notify()));
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0()
    }

    fn keep_ages(cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(motion::AGES).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        })
    }

    pub fn searching(&self, cx: &App) -> gpui_kit::FocusHandle {
        self.search.read(cx).focus_handle(cx)
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search
            .update(cx, |search, cx| search.focus(window, cx));
    }

    pub fn is_collapsed(&self, key: GroupKey) -> bool {
        self.collapsed.contains(&key)
    }

    pub fn folded(&self) -> Vec<String> {
        let mut folded: Vec<String> = self.collapsed.iter().map(|key| key.name()).collect();
        folded.sort_unstable();
        folded
    }

    pub fn restore_folded(&mut self, names: &[String], cx: &mut Context<Self>) {
        self.collapsed = names
            .iter()
            .filter_map(|name| GroupKey::named(name))
            .collect();
        cx.notify();
    }

    fn toggle(&mut self, key: GroupKey, cx: &mut Context<Self>) {
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
        self.folds.mark(key, cx);
        cx.notify();
    }

    fn groups(&self, query: &str, cx: &App) -> Vec<Group> {
        let view = self.cockpit.read(cx);
        sidebar_groups(view.state(), view.pinned(), query)
            .into_iter()
            .map(|group| Group {
                project: match group.key {
                    GroupKey::Project(id) => view.state().project(id).cloned(),
                    _ => None,
                },
                key: group.key,
                title: group.title,
                sessions: group.sessions.into_iter().cloned().collect(),
            })
            .collect()
    }

    fn query(&self, cx: &App) -> String {
        self.search.read(cx).value().trim().to_owned()
    }

    fn with_earlier(&self, group: &Group, query: &str) -> Option<ProjectId> {
        let open = group.sessions.is_empty() || !self.is_collapsed(group.key);
        let project = group
            .project
            .as_ref()
            .filter(|_| query.is_empty() && open)?;
        Some(project.id)
    }

    fn list(
        &mut self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let groups = self.groups(query, cx);
        self.lay_stops(&groups, query, window, cx);
        if groups.is_empty() && !query.is_empty() {
            return vec![nothing_found(cx)];
        }
        let view = self.cockpit.read(cx);
        let shown_session = view.shown_session();
        let shown_project = match view.view() {
            CenterView::Project(project) => Some(project),
            _ => None,
        };
        let mut blocks = Vec::new();
        let mut projects = Vec::new();
        let mut roomy_before = false;
        for group in &groups {
            let rows = self.rows(group, shown_session, window, cx);
            let earlier = self
                .with_earlier(group, query)
                .map(|project| self.earlier(project, shown_session, window, cx))
                .unwrap_or_default();
            match (&group.project, group.key) {
                (Some(project), _) => {
                    let empty = group.sessions.is_empty();
                    let roomy = !empty || self.cockpit.read(cx).earlier_unfolded(project.id, false);
                    let selected = shown_project == Some(project.id);
                    let header = self.project_header(project, empty, selected, window, cx);
                    projects.push(
                        v_flex()
                            .when(!projects.is_empty() && (roomy || roomy_before), |block| {
                                block.mt(space::S2)
                            })
                            .child(header)
                            .children(rows)
                            .children(earlier)
                            .into_any_element(),
                    );
                    roomy_before = roomy;
                }
                (None, GroupKey::Other) => projects.push(
                    v_flex()
                        .when(!projects.is_empty(), |block| block.mt(space::S2))
                        .child(self.label_row(group.key, &group.title, cx))
                        .children(rows)
                        .into_any_element(),
                ),
                _ => blocks.push(
                    v_flex()
                        .mt(space::S3)
                        .child(self.label_row(group.key, &group.title, cx))
                        .children(rows)
                        .into_any_element(),
                ),
            }
        }
        if query.is_empty() || !projects.is_empty() {
            blocks.push(
                v_flex()
                    .mt(space::S3)
                    .child(self.projects_label(cx))
                    .children(projects)
                    .into_any_element(),
            );
        }
        blocks
    }

    fn rows(
        &self,
        group: &Group,
        shown: Option<SessionId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let reveal = Reveal::new(
            &ids::sidebar_group(group.key),
            !self.is_collapsed(group.key),
            self.folds.since(group.key),
            window,
            cx,
        );
        if !reveal.shown() || group.sessions.is_empty() {
            return None;
        }
        let now = time::now();
        let natural = group
            .sessions
            .iter()
            .map(|session| row::height(session))
            .fold(Pixels::ZERO, |total, height| total + height);
        let body: Vec<AnyElement> = group
            .sessions
            .iter()
            .map(|session| self.late_row(session, shown == Some(session.id), now, cx))
            .collect();
        Some(reveal.clip(v_flex().w_full().children(body), natural))
    }

    fn navigation(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let at_home = self.cockpit.read(cx).view() == CenterView::Home;
        let home = nav_row(
            ids::SIDEBAR_HOME,
            IconName::House,
            "Home",
            at_home,
            window,
            cx,
        );
        let search = self.search_row(window, cx);
        let begin = nav_row(
            ids::SIDEBAR_NEW_SESSION,
            IconName::SquarePen,
            "New session",
            false,
            window,
            cx,
        );
        let keys = hint(&NewSession, window, cx);
        let (homeward, launcher) = (self.cockpit.clone(), self.cockpit.clone());
        v_flex()
            .flex_none()
            .px(space::S2)
            .child(
                home.on_click(move |_, _, cx| {
                    homeward.update(cx, |cockpit, cx| cockpit.show_home(cx));
                })
                .test_support(),
            )
            .child(search)
            .child(
                begin
                    .children(keys)
                    .on_click(move |_, window, cx| {
                        new_session::open(&launcher, None, window, cx);
                    })
                    .test_support(),
            )
    }
}

fn nothing_found(cx: &App) -> AnyElement {
    div()
        .id(ids::SIDEBAR_NOTHING)
        .mt(space::S3)
        .px(space::S3)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(NOTHING_FOUND)
        .test_support()
        .into_any_element()
}

impl Render for Sidebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.query(cx);
        let blocks = self.list(&query, window, cx);
        let navigation = self.navigation(window, cx);
        let foot = self.foot(window, cx);
        let theme = cx.theme();
        let head = column_head::column_head(
            ids::SIDEBAR_HEAD,
            Rule::Open,
            column_head::sidebar_row(&self.cockpit, window, cx),
            cx,
        );
        v_flex()
            .size_full()
            .text_color(theme.sidebar_foreground)
            .child(head)
            .child(navigation)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .on_key_down(cx.listener(|this, event, window, cx| {
                        this.walked(event, window, cx);
                    }))
                    .child(scrolled(
                        ids::SIDEBAR_GROUPS,
                        &self.scroll,
                        v_flex().px(space::S2).pb(space::S3).children(blocks),
                        cx,
                    ))
                    .child(self.overflow_watch(cx))
                    .when(self.overflows.get(), |list| {
                        list.child(
                            column_head::edge(cx)
                                .id(ids::SIDEBAR_EDGE)
                                .bottom_0()
                                .test_support(),
                        )
                    }),
            )
            .child(foot)
    }
}
