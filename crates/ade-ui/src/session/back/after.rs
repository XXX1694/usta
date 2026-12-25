use std::sync::Arc;

use ade_core::{GoBack, SessionId, TaskSession, WentBack};
use ade_words as say;
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, TestSupportExt, div};

use crate::cockpit::{BackStands, hour};
use crate::ids;
use crate::session::SessionView;
use crate::session::along::named;
use crate::session::notice::{Face, face};
use crate::session::sheet::Sheet;
use crate::tokens::{Type, size, space};
use crate::trouble::Told;
use crate::words::Words as _;

fn failed(went: &WentBack) -> Told {
    let count = went.failed.len();
    let back = went.written.len() + went.removed.len();
    let others = (back > 0).then(|| say::back::others_are_back(back));
    let advice = [Some(format!("{}.", named(&went.failed))), others];
    let advice: Vec<String> = advice.into_iter().flatten().collect();
    Told::new(say::back::some_failed(count), advice.join(" "))
}

impl SessionView {
    pub(in crate::session) fn after_the_return(
        &self,
        session: &TaskSession,
        sheet: Sheet,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let stands = self.cockpit.read(cx).how_the_return_stands(session.id)?;
        let line = match stands {
            BackStands::Goes => self.a_line(say::back::goes().to_owned(), None, cx),
            BackStands::Went { went, .. } if !went.failed.is_empty() => {
                return Some(self.some_failed(session.id, went, sheet, cx));
            }
            BackStands::Went {
                to,
                went,
                was_not_compared,
            } => {
                let left = went.left_mine.len();
                let beside = match was_not_compared {
                    true => Some(say::back::could_not_compare().to_owned()),
                    false => (left > 0).then(|| say::back::mine_left(left)),
                };
                self.went(session.id, *to, beside, cx)
            }
        };
        Some(sheet.row(None, line).into_any_element())
    }

    fn a_line(&self, words: String, beside: Option<AnyElement>, cx: &Context<Self>) -> AnyElement {
        h_flex()
            .id(ids::SESSION_WENT_BACK)
            .w_full()
            .min_h(size::ROW)
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().foreground)
            .child(div().flex_none().child(words))
            .children(beside)
            .test_support()
            .into_any_element()
    }

    fn undo(&self, id: SessionId, cx: &Context<Self>) -> Button {
        Button::new(ids::SESSION_BACK_UNDO)
            .label(say::back::undo())
            .word(cx.theme().foreground, cx)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.cockpit
                    .update(cx, |cockpit, cx| cockpit.undoes_the_return(id, cx));
            }))
    }

    fn went(
        &self,
        id: SessionId,
        to: DateTime<Utc>,
        told: Option<String>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let beside = h_flex()
            .flex_1()
            .min_w_0()
            .gap(space::S2)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(cx.theme().muted_foreground)
                    .children(told),
            )
            .child(self.undo(id, cx));
        let words = say::back::went(hour(to));
        self.a_line(words, Some(beside.into_any_element()), cx)
    }

    fn some_failed(
        &self,
        id: SessionId,
        went: &Arc<WentBack>,
        sheet: Sheet,
        cx: &Context<Self>,
    ) -> AnyElement {
        let wanted = GoBack {
            session_id: id,
            checkpoint: went.to.clone(),
            seen: None,
            leave: went.left_mine.clone(),
        };
        let again = Button::new(ids::SESSION_BACK_AGAIN)
            .label(say::back::try_again())
            .offered(cx.theme().foreground, cx)
            .on_click(cx.listener(move |view, _, _, cx| {
                let wanted = wanted.clone();
                view.cockpit
                    .update(cx, |cockpit, cx| cockpit.goes_back(wanted, cx));
            }));
        let drawn = Face {
            told: failed(went),
            sign: IconName::FileExclamationPoint,
            waits: true,
            answers: vec![
                again.into_any_element(),
                self.undo(id, cx).into_any_element(),
            ],
            starts_with_a_word: false,
            raw: None,
            command: None,
            to_copy: None,
        };
        face(drawn, sheet, cx)
    }
}
