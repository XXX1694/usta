use std::sync::Arc;

use ade_core::time;
use ade_services::{Group, Page};
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, div};

use super::log::OpenLog;
use super::{Key, ServicesView, told};
use crate::fill;
use crate::focus::Keyboard as _;
use crate::format::is_now;
use crate::ids;
use crate::tokens::{Type, radius, services, size, space};

#[derive(Default)]
pub(super) struct Errors {
    order: Vec<String>,
    pub(super) open: Option<String>,
    has_opened: bool,
    is_pointed_at: bool,
}

impl Errors {
    fn lay(&mut self, groups: &[Group]) {
        let fresh = groups.iter().map(|group| group.title.clone());
        if !self.is_pointed_at {
            self.order = fresh.collect();
            return;
        }
        let has = |title: &String| groups.iter().any(|group| group.title == *title);
        self.order.retain(has);
        for title in fresh {
            if !self.order.contains(&title) {
                self.order.push(title);
            }
        }
    }

    pub(super) fn follows(&mut self, page: &Page) {
        self.lay(&page.groups);
        if !self.has_opened {
            self.open = self.order.first().cloned();
            self.has_opened = self.open.is_some();
        }
    }

    pub(super) fn turns(&mut self, title: &str) {
        self.open = match self.open.as_deref() == Some(title) {
            true => None,
            false => Some(title.to_owned()),
        };
    }

    pub(super) fn chosen<'a>(&self, page: &'a Page) -> Option<&'a Group> {
        let open = self.open.as_deref()?;
        page.groups.iter().find(|group| group.title == open)
    }

    fn in_order<'a>(&self, page: &'a Page) -> Vec<&'a Group> {
        let find = |title: &String| page.groups.iter().find(|group| group.title == *title);
        self.order.iter().filter_map(find).collect()
    }
}

pub(super) fn count(page: &Page) -> usize {
    let all: u64 = page.groups.iter().map(|group| group.count).sum();
    usize::try_from(all).unwrap_or(usize::MAX)
}

fn when(group: &Group) -> String {
    match is_now(group.last, time::now()) {
        true => say::servers::just_now().to_owned(),
        false => told::clock(group.last),
    }
}

fn example(group: &Group, cx: &App) -> Div {
    let lines = group.example.iter().map(|line| {
        div()
            .w_full()
            .min_h(size::META_LINE)
            .child(SharedString::from(Arc::clone(line)))
    });
    v_flex()
        .ml(services::COUNT + space::S3)
        .mb(space::S3)
        .px(space::S3)
        .py(space::S2)
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .font_family(cx.theme().mono_font_family.clone())
        .type_note()
        .text_color(fill::control(cx))
        .children(lines)
}

impl ServicesView {
    pub(super) fn is_far(&self, key: Key, cx: &App) -> bool {
        let known = self.far(cx);
        known
            .iter()
            .any(|source| Key::of_a_source(&source.name) == key)
    }

    pub(super) fn open_a_far_log(&mut self, key: Key, cx: &mut Context<Self>) {
        let known = self.far(cx).into_iter();
        let mut known = known.map(|source| source.name);
        let Some(name) = known.find(|name| Key::of_a_source(name) == key) else {
            self.log = None;
            return;
        };
        let mut log = OpenLog::new(key, &name, "", self.rows.clone());
        log.begins_anew();
        log.errors = Some(Errors::default());
        log.only_faults = true;
        self.log = Some(log);
        self.follow_a_far_log(cx);
    }

    pub(super) fn follow_a_far_log(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.far_log().map(str::to_owned) else {
            return;
        };
        let Some(place) = self.far_place(&name) else {
            return;
        };
        let sources = self.cockpit.read(cx).sources().read(cx);
        let page = sources.page(&place).cloned().unwrap_or_default();
        if let Some(log) = self.log.as_mut()
            && !Arc::ptr_eq(&log.page, &page)
        {
            if let Some(errors) = &mut log.errors {
                errors.follows(&page);
            }
            log.takes(page);
        }
        cx.notify();
    }

    pub(super) fn far_log(&self) -> Option<&str> {
        let log = self.log.as_ref().filter(|log| log.errors.is_some())?;
        Some(&log.name)
    }

    pub fn turn_a_group(&mut self, title: &str, cx: &mut Context<Self>) {
        let errors = self.log.as_mut().and_then(|log| log.errors.as_mut());
        if let Some(errors) = errors {
            errors.turns(title);
            cx.notify();
        }
    }

    fn point_at_errors(&mut self, is_there: bool, cx: &mut Context<Self>) {
        let Some(log) = self.log.as_mut() else {
            return;
        };
        if let Some(errors) = &mut log.errors {
            errors.is_pointed_at = is_there;
            errors.lay(&log.page.groups);
            cx.notify();
        }
    }

    fn group(&self, group: &Group, is_open: bool, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let (quiet, line) = (theme.muted_foreground, theme.border);
        let title = SharedString::from(group.title.clone());
        let when = SharedString::from(when(group));
        let times = usize::try_from(group.count).unwrap_or(usize::MAX);
        let spoken = SharedString::from(format!("{title}, {}, {when}", say::servers::times(times)));
        let turned = group.title.clone();
        let head = h_flex()
            .id(ids::log_group(&group.title))
            .w_full()
            .min_h(size::ROW_LG)
            .py(space::S2)
            .gap(space::S3)
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(spoken)
            .aria_expanded(is_open)
            .keyboard_stop(cx)
            .on_click(cx.listener(move |this, _, _, cx| this.turn_a_group(&turned, cx)))
            .child(
                div()
                    .flex_none()
                    .w(services::COUNT)
                    .type_meta()
                    .tabular()
                    .text_color(quiet)
                    .child(SharedString::from(format!("×{}", group.count))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family(theme.mono_font_family.clone())
                    .type_note()
                    .child(title),
            )
            .child(
                div()
                    .flex_none()
                    .type_meta()
                    .tabular()
                    .text_color(quiet)
                    .child(when),
            )
            .test_support();
        v_flex()
            .w_full()
            .border_b_1()
            .border_color(line)
            .child(head)
            .children(is_open.then(|| example(group, cx)))
            .into_any_element()
    }

    pub(super) fn groups(&self, log: &OpenLog, cx: &mut Context<Self>) -> Option<AnyElement> {
        let errors = log.errors.as_ref().filter(|_| log.only_faults)?;
        let shown = errors.in_order(&log.page);
        if shown.is_empty() {
            return None;
        }
        let open = errors.open.as_deref();
        let rows: Vec<AnyElement> = shown
            .into_iter()
            .map(|group| self.group(group, open == Some(group.title.as_str()), cx))
            .collect();
        let pointed = cx.listener(|this, is_there: &bool, _, cx| {
            this.point_at_errors(*is_there, cx);
        });
        let list = v_flex()
            .id(ids::LOG_GROUPS)
            .size_full()
            .overflow_y_scroll()
            .role(Role::List)
            .aria_label(say::services::errors())
            .on_hover(pointed)
            .children(rows)
            .test_support();
        Some(list.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(titles: &[&str]) -> Page {
        let group = |title: &&str| Group {
            title: (*title).to_owned(),
            count: 2,
            first: time::now(),
            last: time::now(),
            example: Vec::new(),
        };
        Page {
            groups: titles.iter().map(group).collect(),
            ..Page::default()
        }
    }

    fn told(errors: &Errors, page: &Page) -> Vec<String> {
        let shown = errors.in_order(page).into_iter();
        shown.map(|group| group.title.clone()).collect()
    }

    #[test]
    fn groups_stand_still_under_the_pointer() {
        let mut errors = Errors::default();
        errors.follows(&page(&["a"]));
        assert_eq!(errors.open.as_deref(), Some("a"), "the first one is open");
        errors.follows(&page(&["b", "a"]));
        assert_eq!(told(&errors, &page(&["b", "a"])), ["b", "a"]);
        errors.is_pointed_at = true;
        let next = page(&["c", "a", "b"]);
        errors.follows(&next);
        assert_eq!(told(&errors, &next), ["b", "a", "c"]);
        errors.is_pointed_at = false;
        errors.follows(&next);
        assert_eq!(told(&errors, &next), ["c", "a", "b"]);
        assert_eq!(count(&next), 6);
        errors.turns("a");
        assert!(errors.chosen(&next).is_none());
    }
}
