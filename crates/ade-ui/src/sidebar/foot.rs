use std::ops::Range;

use ade_core::{PlanUsage, time};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, MouseButton, SharedString, Stateful, TestSupportExt,
    Window, div,
};

use super::Sidebar;
use super::nav::nav_row;
use crate::cockpit::{CenterView, Cockpit};
use crate::fill;
use crate::tokens::{Type, space};
use crate::trouble::reset_time;
use crate::{ids, release};

const NEARLY_SPENT: Range<u8> = 80..100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Limit {
    FiveHours,
    Week,
}

struct Spent {
    of: Limit,
    percent: u8,
    resets: Option<String>,
}

impl Spent {
    fn is_near(&self) -> bool {
        NEARLY_SPENT.contains(&self.percent) && self.resets.is_some()
    }

    fn told(&self) -> String {
        let percent = self.percent;
        match (self.of, &self.resets) {
            (Limit::FiveHours, None) => say::sidebar::five_hours_used(percent),
            (Limit::FiveHours, Some(at)) => say::sidebar::five_hours_used_until(percent, at),
            (Limit::Week, None) => say::sidebar::week_used(percent),
            (Limit::Week, Some(at)) => say::sidebar::week_used_until(percent, at),
        }
    }

    fn label(&self) -> &'static str {
        match self.of {
            Limit::FiveHours => say::sidebar::five_hours(),
            Limit::Week => say::sidebar::week(),
        }
    }
}

fn spent(plan: PlanUsage, now: DateTime<Utc>) -> Vec<Spent> {
    let of = |of, percent: Option<u8>, resets: Option<DateTime<Utc>>| {
        let is_past = resets.is_some_and(|at| at <= now);
        Some(Spent {
            of,
            percent: percent.map(|percent| if is_past { 0 } else { percent })?,
            resets: resets.filter(|at| *at > now).map(|at| reset_time(at, now)),
        })
    };
    let told = [
        of(
            Limit::FiveHours,
            plan.five_hour_percent,
            plan.five_hour_resets_at,
        ),
        of(Limit::Week, plan.weekly_percent, plan.weekly_resets_at),
    ];
    told.into_iter().flatten().collect()
}

fn fullest(limits: &[Spent]) -> Option<&Spent> {
    limits.iter().rev().max_by_key(|limit| limit.percent)
}

fn usage(limits: &[Spent], cockpit: &Entity<Cockpit>, cx: &App) -> impl IntoElement + use<> {
    let said = limits.iter().map(Spent::told).collect::<Vec<_>>();
    let said = SharedString::from(said.join("\n"));
    let is_told = limits.iter().any(Spent::is_near);
    let shown = fullest(limits).filter(|_| !is_told);
    let ink = match shown.is_some_and(|limit| NEARLY_SPENT.contains(&limit.percent)) {
        true => cx.theme().foreground,
        false => fill::idle(cx),
    };
    let bright = cx.theme().foreground;
    leads_to_usage(div().id(ids::PLAN_USAGE), cockpit)
        .flex_none()
        .type_caption()
        .tabular()
        .text_color(ink)
        .hover(|limit| limit.text_color(bright))
        .children(
            shown.map(|limit| SharedString::from(format!("{} {}%", limit.label(), limit.percent))),
        )
        .tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
        .test_support()
}

fn leads_to_usage(place: Stateful<Div>, cockpit: &Entity<Cockpit>) -> Stateful<Div> {
    let cockpit = cockpit.clone();
    place
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cockpit.update(cx, |cockpit, cx| cockpit.show_usage(cx));
        })
}

fn nearly_spent(limits: &[Spent], cockpit: &Entity<Cockpit>, cx: &App) -> Option<impl IntoElement> {
    let near: Vec<SharedString> = limits
        .iter()
        .filter(|limit| limit.is_near())
        .map(|limit| {
            let resets = limit.resets.as_deref().unwrap_or_default();
            let told = say::sidebar::nearly_spent(limit.label(), limit.percent, resets);
            SharedString::from(told)
        })
        .collect();
    (!near.is_empty()).then(|| {
        leads_to_usage(v_flex().id(ids::PLAN_NEAR), cockpit)
            .w_full()
            .px(space::S3)
            .type_caption()
            .text_color(cx.theme().foreground)
            .children(near.into_iter().map(|said| div().truncate().child(said)))
            .test_support()
    })
}

impl Sidebar {
    pub(super) fn foot(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let view = self.cockpit.read(cx);
        let open = view.view() == CenterView::Settings;
        let limits = view.state().plan().map(|plan| spent(plan, time::now()));
        let missed = usize::try_from(view.skipped_events()).unwrap_or(usize::MAX);
        let settings = nav_row(
            ids::SIDEBAR_SETTINGS,
            IconName::Settings,
            say::settings::settings(),
            open,
            window,
            cx,
        );
        let newer = release::row(&self.cockpit, window, cx);
        let theme = cx.theme();
        let opener = self.cockpit.clone();
        v_flex()
            .id(ids::SIDEBAR_FOOT)
            .flex_none()
            .p(space::S2)
            .gap(space::S1)
            .when(missed > 0, |foot| {
                foot.child(
                    div()
                        .id(ids::TITLE_MISSED)
                        .px(space::S3)
                        .type_caption()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(say::sidebar::missed(missed)))
                        .test_support(),
                )
            })
            .children(newer)
            .children(
                limits
                    .as_ref()
                    .and_then(|limits| nearly_spent(limits, &self.cockpit, cx)),
            )
            .child(
                settings
                    .children(
                        limits
                            .as_ref()
                            .map(|limits| usage(limits, &self.cockpit, cx)),
                    )
                    .on_click(move |_, _, cx| {
                        opener.update(cx, |cockpit, cx| cockpit.show_settings(cx));
                    })
                    .test_support(),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn a_limit_that_is_nearly_spent_says_when_it_resets() {
        let now = DateTime::from_timestamp(1_798_000_000, 0).unwrap();
        let plan = PlanUsage {
            five_hour_percent: Some(93),
            weekly_percent: Some(41),
            five_hour_resets_at: Some(now + TimeDelta::minutes(90)),
            weekly_resets_at: None,
        };
        let told = spent(plan, now);
        let [five_hour, weekly] = told.as_slice() else {
            panic!("both are told");
        };
        assert!(five_hour.is_near() && !weekly.is_near());
        assert!(
            five_hour
                .told()
                .starts_with("93% of the 5-hour limit, resets ")
        );
        assert_eq!(weekly.told(), "41% of the weekly limit");
        let later = spent(plan, now + TimeDelta::minutes(90));
        assert_eq!((later[0].percent, later[0].is_near()), (0, false));
    }

    #[test]
    fn the_foot_shows_the_limit_that_is_nearest_to_its_end() {
        let shown = |five_hour, weekly| {
            let plan = PlanUsage {
                five_hour_percent: five_hour,
                weekly_percent: weekly,
                ..PlanUsage::default()
            };
            fullest(&spent(plan, Utc::now())).map(Spent::label)
        };
        assert_eq!(shown(Some(41), Some(18)), Some("5h"));
        assert_eq!(shown(Some(12), Some(18)), Some("Week"));
        assert_eq!(shown(Some(18), Some(18)), Some("5h"));
        assert_eq!(shown(None, None), None);
    }

    #[test]
    fn a_window_nobody_told_of_is_not_shown_as_empty() {
        let plan = PlanUsage {
            weekly_percent: Some(49),
            ..PlanUsage::default()
        };
        let told = spent(plan, Utc::now());
        let told: Vec<_> = told.iter().map(|it| (it.label(), it.percent)).collect();
        assert_eq!(told, [("Week", 49)]);
    }
}
