mod branches;
mod leaving;

use std::collections::HashSet;

use ade_core::{GateStatus, PlanUsage, SessionId, time};
use ade_words::{self as say, figures};
use chrono::{DateTime, Utc};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Hsla, Pixels, Role, SharedString, TestSupportExt, Window, div,
    relative,
};

use self::branches::Branches;
use self::leaving::Leaving;
use super::Entry;
use crate::cockpit::Cockpit;
use crate::look::Material;
use crate::motion::now;
use crate::tokens::{Type, home, island, space, strip};
use crate::widgets::section_label;
use crate::{fill, ids, surface};

const WHOLE: f32 = 100.;
const LEAST_TOLD: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    Passed,
    Failed,
    Runs,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Overview {
    branches: Branches,
    checks: Vec<Check>,
    limits: Vec<(SharedString, u8)>,
    spent: Option<SharedString>,
}

fn used(percent: Option<u8>, resets: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Option<u8> {
    let is_past = resets.is_some_and(|at| at <= now);
    percent.map(|percent| if is_past { 0 } else { percent.min(100) })
}

fn limits(plan: Option<PlanUsage>, now: DateTime<Utc>) -> Vec<(SharedString, u8)> {
    let Some(plan) = plan else {
        return Vec::new();
    };
    let five = used(plan.five_hour_percent, plan.five_hour_resets_at, now);
    let week = used(plan.weekly_percent, plan.weekly_resets_at, now);
    let five = five.map(|used| (say::bar::five_hours(used).into(), used));
    let week = week.map(|used| (say::bar::week(used).into(), used));
    five.into_iter().chain(week).collect()
}

pub(crate) fn limits_now(cockpit: &Cockpit) -> Vec<(SharedString, u8)> {
    limits(cockpit.state().plan(), time::now())
}

impl Overview {
    pub(super) fn of(entries: &[Entry], cockpit: &Cockpit) -> Self {
        let is_said_above = cockpit.fit_widths().window >= strip::LIMITS_FROM;
        let plan = cockpit.state().plan().filter(|_| !is_said_above);
        let checks = entries.iter().filter_map(|entry| {
            Some(match entry.session.gate_status {
                GateStatus::NotRun => return None,
                GateStatus::Running => Check::Runs,
                GateStatus::Passed => Check::Passed,
                GateStatus::Failed => Check::Failed,
            })
        });
        let spent = entries
            .iter()
            .filter_map(|entry| entry.session.spent.as_ref());
        let spent: f64 = spent.map(|spent| spent.dollars).sum();
        let spent = (spent >= LEAST_TOLD).then(|| say::home::spent_by_these(figures::money(spent)));
        Self {
            branches: Branches::of(entries, cockpit),
            checks: checks.collect(),
            limits: limits(plan, time::now()),
            spent: spent.map(SharedString::from),
        }
    }

    fn say_of_the_checks(&self) -> (String, bool) {
        let count = |wanted: Check| self.checks.iter().filter(|check| **check == wanted).count();
        match (count(Check::Failed), count(Check::Runs)) {
            (0, 0) => (say::home::checks_passed().to_owned(), false),
            (0, _) => (say::home::checks_run().to_owned(), false),
            (fell, _) => (say::home::checks_fell(fell), true),
        }
    }

    fn checks(&self, cx: &App) -> Option<AnyElement> {
        if self.checks.is_empty() {
            return None;
        }
        let theme = cx.theme();
        let passed = self.checks.iter().filter(|check| **check == Check::Passed);
        let told = say::home::checks_told(passed.count(), self.checks.len());
        let told = SharedString::from(told);
        let bars = self.checks.iter().map(|check| {
            let ink = match check {
                Check::Passed => theme.success,
                Check::Failed => theme.danger,
                Check::Runs => fill::idle(cx),
            };
            div().flex_1().h_full().rounded_full().bg(ink)
        });
        let (said, is_loud) = self.say_of_the_checks();
        let said = SharedString::from(said);
        let head = section_label(said.clone(), cx)
            .when(is_loud, |head| head.text_color(theme.foreground))
            .test_text(said);
        let bars = h_flex()
            .w_full()
            .h(home::CHECK_HIGH)
            .gap(home::CHECK_GAP)
            .children(bars);
        let checks = v_flex()
            .id(ids::HOME_CHECKS)
            .role(Role::Status)
            .aria_label(told)
            .w_full()
            .gap(space::S2)
            .child(head)
            .child(bars);
        Some(checks.test_support().into_any_element())
    }

    fn limit((told, used): &(SharedString, u8), cx: &App) -> Div {
        let theme = cx.theme();
        let part = f32::from(*used) / WHOLE;
        let share = relative(part);
        let ink: Hsla = theme.muted_foreground;
        let bar = div()
            .flex_1()
            .h(home::USED_LINE)
            .rounded_full()
            .bg(theme.border)
            .child(div().h_full().rounded_full().w(share).bg(ink));
        h_flex()
            .w_full()
            .gap(space::S3)
            .child(
                div()
                    .flex_none()
                    .w(home::LIMIT)
                    .type_meta()
                    .tabular()
                    .text_color(theme.foreground)
                    .child(told.clone())
                    .test_text(told.clone()),
            )
            .child(bar)
    }

    fn spend(&self, cx: &App) -> Option<AnyElement> {
        if self.limits.is_empty() && self.spent.is_none() {
            return None;
        }
        let spent = self.spent.clone().map(|spent| {
            div()
                .type_meta()
                .tabular()
                .text_color(cx.theme().muted_foreground)
                .child(spent.clone())
                .test_text(spent)
        });
        let limits = (!self.limits.is_empty()).then(|| section_label(say::home::limits(), cx));
        let cost = spent.is_some().then(|| {
            let label = section_label(say::home::spend(), cx);
            label.when(limits.is_some(), |label| label.pt(space::S3))
        });
        let spend = v_flex()
            .id(ids::HOME_SPEND)
            .w_full()
            .gap(space::S2)
            .children(limits)
            .children(self.limits.iter().map(|limit| Self::limit(limit, cx)))
            .children(cost)
            .children(spent);
        Some(spend.test_support().into_any_element())
    }

    pub(super) fn drawn(
        &self,
        sentence: Option<AnyElement>,
        width: Pixels,
        material: Material,
        cx: &App,
    ) -> AnyElement {
        surface::island(material, cx)
            .id(ids::HOME_OVERVIEW)
            .role(Role::Group)
            .aria_label(say::home::overview())
            .flex_none()
            .w(width)
            .h_full()
            .overflow_y_scroll()
            .p(home::OVERVIEW_PAD)
            .flex()
            .flex_col()
            .gap(space::S6)
            .children(sentence)
            .children(self.branches.drawn(width >= island::OVERVIEW, cx))
            .children(self.checks(cx))
            .children(self.spend(cx))
            .test_support()
            .into_any_element()
    }
}

pub(super) fn of(
    cockpit: &Entity<Cockpit>,
    entries: &[Entry],
    window: &mut Window,
    cx: &mut App,
) -> Overview {
    let overview = Overview::of(entries, cockpit.read(cx));
    let (moves, at) = (!cx.reduce_motion(), now(cx));
    let sessions = entries.iter().map(|entry| &entry.session);
    let landed = sessions.filter(|session| cockpit.read(cx).branch_is_in_its_base(session));
    let landed: HashSet<SessionId> = landed.map(|session| session.id).collect();
    let leaving = window.use_keyed_state(ids::HOME_BRANCHES_LEFT, cx, |_, _| Leaving::default());
    let (branches, is_moving) = leaving.update(cx, |leaving, _| {
        let has_landed = |session| landed.contains(&session);
        let branches = leaving.in_place(overview.branches.clone());
        leaving.settles(&branches, has_landed, (moves, at));
        let branches = leaving.among(branches, at);
        (branches, leaving.moves())
    });
    if is_moving {
        window.request_animation_frame();
    }
    Overview {
        branches,
        ..overview
    }
}
