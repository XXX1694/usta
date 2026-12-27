use ade_core::TaskSession;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, div};

use super::super::SessionView;
use super::super::sheet::Sheet;
use crate::ids;
use crate::motion::entering;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;

impl SessionView {
    pub(super) fn taking_line(
        &self,
        session: &TaskSession,
        sheet: Sheet,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let cockpit = self.cockpit.read(cx);
        if cockpit.is_told_at_the_foot(session.id) {
            return None;
        }
        let (taking, base) = cockpit.taking_of(session.id)?;
        let (told, offer) = taking.told(|| say::taking::lags(base))?;
        let (told, id) = (SharedString::from(told), session.id);
        let theme = cx.theme();
        let (ink, quiet) = (theme.foreground, theme.muted_foreground);
        let take = offer.map(|offer| {
            Button::new(ids::SESSION_TAKE)
                .label(offer.label())
                .word(ink, cx)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.cockpit.update(cx, |cockpit, cx| {
                        cockpit.takes_into_the_project(id, offer, cx)
                    });
                }))
        });
        let line = h_flex()
            .id(ids::SESSION_TAKING)
            .w_full()
            .min_h(size::ROW)
            .py(space::S1)
            .gap(space::S2)
            .type_body()
            .text_color(quiet)
            .aria_label(told.clone())
            .child(div().min_w_0().child(told))
            .child(div().flex_1())
            .children(take)
            .test_support();
        let line = entering(line, ids::SESSION_TAKING.into(), cx);
        Some(sheet.row(None, line).into_any_element())
    }
}
