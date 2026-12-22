use ade_core::{ProjectId, SessionId, time};
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, ElementId, SharedString, Stateful, TestSupportExt, Window, div,
};

use super::Sidebar;
use crate::surface::list_row;
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;
use crate::{fill, ids};

const EARLIER: &str = "Earlier";
const ARCHIVED: &str = "Archived";
const MORE: &str = "Show more";

impl Sidebar {
    pub(super) fn earlier(
        &self,
        project: ProjectId,
        shown: Option<SessionId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let view = self.cockpit.read(cx);
        let ended = view.earlier_count(project, false);
        let archived = view.earlier_count(project, true);
        if ended + archived == 0 {
            return Vec::new();
        }
        let unfolded = view.earlier_unfolded(project, false);
        let mut lines = vec![self.fold_line(project, false, ended, window, cx)];
        if !unfolded {
            return lines;
        }
        lines.extend(self.shelf(project, false, ended, shown, window, cx));
        if archived > 0 {
            lines.push(self.fold_line(project, true, archived, window, cx));
            if self.cockpit.read(cx).earlier_unfolded(project, true) {
                lines.extend(self.shelf(project, true, archived, shown, window, cx));
            }
        }
        lines
    }

    fn shelf(
        &self,
        project: ProjectId,
        archived: bool,
        count: usize,
        shown: Option<SessionId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let now = time::now();
        let sessions = self.cockpit.read(cx).earlier_sessions(project, archived);
        let more = !sessions.is_empty() && sessions.len() < count;
        let mut lines: Vec<AnyElement> = sessions
            .iter()
            .map(|session| self.session_row(session, shown == Some(session.id), now, window, cx))
            .collect();
        if more {
            let cockpit = self.cockpit.clone();
            lines.push(
                quiet_line(ids::earlier_more(project, archived), window, cx)
                    .child(MORE)
                    .on_click(move |_, _, cx| {
                        cockpit.update(cx, |cockpit, cx| {
                            cockpit.show_more_earlier(project, archived, cx);
                        });
                    })
                    .test_support()
                    .into_any_element(),
            );
        }
        lines
    }

    fn fold_line(
        &self,
        project: ProjectId,
        archived: bool,
        count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let unfolded = self.cockpit.read(cx).earlier_unfolded(project, archived);
        let cockpit = self.cockpit.clone();
        let chevron = inline_icon(if unfolded {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        })
        .text_color(fill::idle(cx));
        quiet_line(ids::earlier(project, archived), window, cx)
            .child(if archived { ARCHIVED } else { EARLIER })
            .child(chevron)
            .child(div().flex_1())
            .when(count > 0, |line| {
                line.child(SharedString::from(count.to_string()))
            })
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.toggle_earlier(project, archived, cx);
                });
            })
            .test_support()
            .into_any_element()
    }
}

fn quiet_line(id: ElementId, window: &mut Window, cx: &mut Context<Sidebar>) -> Stateful<Div> {
    let muted = cx.theme().muted_foreground;
    list_row(id, false, window, cx)
        .h(size::ROW_SM)
        .pl(space::S3 + size::ICON + space::S2)
        .gap(space::S1)
        .type_caption()
        .text_color(muted)
}
