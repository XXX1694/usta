use ade_core::asked::revealed;
use ade_core::{EventId, TraceEvent, TracePayload};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div};

use super::super::SessionView;
use super::body::body;
use super::face::{beneath, title};
use super::permission::{asker_of, sign_of, wish_of};
use super::question::option;
use super::title_line;
use crate::ids;
use crate::tokens::{Type, space};

impl SessionView {
    pub(in super::super) fn last_look(&self, card: EventId, cx: &App) -> Option<AnyElement> {
        let seen = self.last_seen.as_ref().filter(|seen| seen.is_of(card))?;
        let state = self.cockpit.read(cx).state();
        let event = state.timeline(self.shown?)?.event(card)?;
        let look = match &event.payload {
            TracePayload::Permission {
                tool,
                detail,
                asked,
                ..
            } => {
                let open = Button::new(ids::permission_action(card, "whole"));
                let held = seen.held(card)?;
                let held = (held, held.takes_keys());
                let body = body(card, tool, asked.as_ref(), detail, held, (open, true), cx);
                self.last_title(event, tool, cx).child(body)
            }
            TracePayload::Question {
                question,
                options,
                about,
                ..
            } => {
                let options = options.iter().enumerate();
                let options = options.map(|(at, label)| {
                    let about = about.get(at).filter(|about| !about.is_empty());
                    let about = about.map(|about| revealed(about));
                    option(&revealed(label), about.as_deref(), Some(at), false, cx)
                });
                v_flex()
                    .child(title_line(revealed(question).into_owned()))
                    .child(v_flex().mx(-space::S2).children(options))
            }
            _ => return None,
        };
        Some(look.w_full().gap(space::S3).into_any_element())
    }

    fn last_title(&self, event: &TraceEvent, tool: &str, cx: &App) -> Div {
        let asker = asker_of(self, event, cx);
        let sign = sign_of(&asker, event.id, cx).filter(|_| !self.sheet().has_a_lane());
        let path = match &event.payload {
            TracePayload::Permission { asked, .. } => {
                asked.as_ref().and_then(|asked| asked.path.as_deref())
            }
            _ => None,
        };
        let wish = wish_of(event);
        let title = h_flex()
            .w_full()
            .items_start()
            .gap(space::S2)
            .children(sign)
            .child(
                title_line(title(&asker.name, tool, &wish))
                    .flex_1()
                    .min_w_0(),
            );
        let task = asker
            .task
            .as_deref()
            .map(|task| revealed(task).into_owned());
        let heading = v_flex()
            .w_full()
            .child(title)
            .children(task.map(|task| beneath(task, cx).truncate()))
            .children(path.map(|path| {
                beneath(revealed(path).into_owned(), cx)
                    .font_family(cx.theme().mono_font_family.clone())
                    .type_code()
            }));
        v_flex().child(heading)
    }
}
