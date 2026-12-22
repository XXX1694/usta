use ade_core::PlanUsage;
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
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, space};

const NEARLY_SPENT: u8 = 80;

fn share(label: &str, percent: u8, cx: &App) -> impl IntoElement {
    div()
        .flex_none()
        .when(percent >= NEARLY_SPENT, |share| {
            share.text_color(fill::waiting(cx))
        })
        .child(SharedString::from(format!("{label} {percent}%")))
}

fn usage(plan: PlanUsage, worded: bool, cx: &App) -> impl IntoElement {
    let said = format!(
        "Plan usage: {}% of the 5-hour limit, {}% of the weekly limit",
        plan.five_hour_percent, plan.weekly_percent
    );
    h_flex()
        .id(ids::PLAN_USAGE)
        .flex_none()
        .gap(space::S3)
        .type_caption()
        .text_color(cx.theme().muted_foreground)
        .child(share("5h", plan.five_hour_percent, cx))
        .when(worded, |line| {
            line.child(share("Week", plan.weekly_percent, cx))
        })
        .tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
        .test_support()
}

impl Sidebar {
    pub(super) fn foot(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let view = self.cockpit.read(cx);
        let open = view.view() == CenterView::Settings;
        let plan = view.state().plan();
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
        let theme = cx.theme();
        let opener = self.cockpit.clone();
        v_flex()
            .id(ids::SIDEBAR_FOOT)
            .flex_none()
            .p(space::S2)
            .gap(space::S1)
            .border_t_1()
            .border_color(theme.sidebar_border)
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
            .child(
                settings
                    .children(plan.map(|plan| usage(plan, worded, cx)))
                    .on_click(move |_, _, cx| {
                        opener.update(cx, |cockpit, cx| cockpit.show_settings(cx));
                    })
                    .test_support(),
            )
            .into_any_element()
    }
}
