use std::ops::Range;

use ade_core::{PlanUsage, time};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use super::Sidebar;
use super::nav::nav_row;
use crate::cockpit::CenterView;
use crate::fill;
use crate::format::counted;
use crate::theme::layout;
use crate::tokens::{Type, space};
use crate::trouble::reset_time;
use crate::{ids, release};

const NEW_VERSION: &str = "New version";
const NEARLY_SPENT: Range<u8> = 80..100;

struct Spent {
    label: &'static str,
    name: &'static str,
    percent: u8,
    resets: Option<String>,
}

impl Spent {
    fn is_near(&self) -> bool {
        NEARLY_SPENT.contains(&self.percent) && self.resets.is_some()
    }

    fn told(&self) -> String {
        let used = format!("{}% of the {} limit", self.percent, self.name);
        match &self.resets {
            Some(at) => format!("{used}, resets {at}"),
            None => used,
        }
    }
}

fn spent(plan: PlanUsage, now: DateTime<Utc>) -> [Spent; 2] {
    let of = |label, name, percent, resets: Option<DateTime<Utc>>| Spent {
        label,
        name,
        percent: if resets.is_some_and(|at| at <= now) {
            0
        } else {
            percent
        },
        resets: resets.filter(|at| *at > now).map(|at| reset_time(at, now)),
    };
    [
        of(
            "5h",
            "5-hour",
            plan.five_hour_percent,
            plan.five_hour_resets_at,
        ),
        of("Week", "weekly", plan.weekly_percent, plan.weekly_resets_at),
    ]
}

fn share(label: &str, percent: u8, cx: &App) -> impl IntoElement {
    div()
        .flex_none()
        .when(NEARLY_SPENT.contains(&percent), |share| {
            share.text_color(fill::waiting(cx))
        })
        .child(SharedString::from(format!("{label} {percent}%")))
}

fn usage(limits: &[Spent; 2], worded: bool, cx: &App) -> impl IntoElement {
    let said = limits.iter().map(Spent::told).collect::<Vec<_>>();
    let said = SharedString::from(said.join("\n"));
    let [five_hour, weekly] = limits;
    h_flex()
        .id(ids::PLAN_USAGE)
        .flex_none()
        .gap(space::S3)
        .type_caption()
        .text_color(cx.theme().muted_foreground)
        .when(!five_hour.is_near(), |line| {
            line.child(share(five_hour.label, five_hour.percent, cx))
        })
        .when(worded && !weekly.is_near(), |line| {
            line.child(share(weekly.label, weekly.percent, cx))
        })
        .tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
        .test_support()
}

fn nearly_spent(limits: &[Spent; 2], cx: &App) -> Option<impl IntoElement> {
    let near: Vec<SharedString> = limits
        .iter()
        .filter(|limit| limit.is_near())
        .map(|limit| {
            let resets = limit.resets.as_deref().unwrap_or_default();
            SharedString::from(format!(
                "{} {}%, resets {resets}",
                limit.label, limit.percent
            ))
        })
        .collect();
    (!near.is_empty()).then(|| {
        v_flex()
            .id(ids::PLAN_NEAR)
            .w_full()
            .px(space::S3)
            .type_caption()
            .text_color(fill::waiting(cx))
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
        let worded = view.fit_widths().sidebar >= layout::SIDEBAR_WORDED;
        let settings = nav_row(
            ids::SIDEBAR_SETTINGS,
            IconName::Settings,
            "Settings",
            open,
            window,
            cx,
        );
        let newer = release::unread(cx).map(|there| {
            let told =
                SharedString::from(format!("Usta {}. Opens the download page", there.name()));
            nav_row(
                ids::SIDEBAR_RELEASE,
                IconName::Download,
                NEW_VERSION,
                false,
                window,
                cx,
            )
            .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
            .on_click(|_, _, cx| release::open_the_page(cx))
            .test_support()
        });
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
                        .child(SharedString::from(format!(
                            "{} missed",
                            counted(missed, "update")
                        )))
                        .test_support(),
                )
            })
            .children(newer)
            .children(limits.as_ref().and_then(|limits| nearly_spent(limits, cx)))
            .child(
                settings
                    .children(limits.as_ref().map(|limits| usage(limits, worded, cx)))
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
            five_hour_percent: 93,
            weekly_percent: 41,
            five_hour_resets_at: Some(now + TimeDelta::minutes(90)),
            weekly_resets_at: None,
        };
        let [five_hour, weekly] = spent(plan, now);
        assert!(five_hour.is_near() && !weekly.is_near());
        assert!(
            five_hour
                .told()
                .starts_with("93% of the 5-hour limit, resets ")
        );
        assert_eq!(weekly.told(), "41% of the weekly limit");
        let [passed, _] = spent(plan, now + TimeDelta::minutes(90));
        assert_eq!((passed.percent, passed.is_near()), (0, false));
    }
}
