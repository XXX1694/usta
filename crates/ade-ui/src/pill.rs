use ade_core::SessionId;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{StyledExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, Hsla, SharedString, Stateful, div};

use crate::fill;
use crate::look::ActiveLook as _;
use crate::session_sign::{ink_of, word_of};
use crate::tokens::Type as _;
use crate::tokens::sign::pill as sizes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    Works(SessionId),
    Waits,
    Passed,
    Failed,
    Rests,
}

impl Says {
    pub fn ink(self, cx: &App) -> Hsla {
        let pills = &cx.look().pills;
        match self {
            Says::Works(session) => word_of(session, cx),
            Says::Waits => pills.waits,
            Says::Passed => pills.passed,
            Says::Failed => pills.failed,
            Says::Rests => fill::soft(cx),
        }
    }
}

pub fn pill(
    id: impl Into<ElementId>,
    word: impl Into<SharedString>,
    says: Says,
    cx: &App,
) -> Stateful<Div> {
    let (word, ink) = (word.into(), says.ink(cx));
    let fill = match says {
        Says::Works(session) => ink_of(session, cx),
        _ => ink,
    };
    h_flex()
        .id(id.into())
        .flex_none()
        .h(sizes::HEIGHT)
        .px(sizes::PAD)
        .gap(sizes::GAP)
        .rounded_full()
        .bg(fill.opacity(cx.look().pills.share))
        .text_color(ink)
        .type_caption()
        .font_medium()
        .whitespace_nowrap()
        .child(div().child(word.clone()).test_text(word))
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;
    use crate::look;

    #[gpui_kit::test]
    fn a_pill_is_one_flat_fill_in_the_ink_of_its_word(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let session = SessionId::new();
            for worn in look::ready() {
                look::wear(worn, false, cx);
                let pills = cx.look().pills;
                let all = [
                    (Says::Works(session), ink_of(session, cx)),
                    (Says::Waits, pills.waits),
                    (Says::Passed, pills.passed),
                    (Says::Failed, pills.failed),
                ];
                for (says, ink) in all {
                    let mut pill = pill("pill", "Working", says, cx);
                    let style = pill.style();
                    assert!(style.box_shadow.is_none(), "{says:?} glows");
                    assert!(style.border_widths.top.is_none(), "{says:?} has an edge");
                    let fill = style.background.clone().and_then(|fill| fill.color());
                    let fill = fill.and_then(|fill| fill.as_solid());
                    assert_eq!(fill, Some(ink.opacity(pills.share)), "{says:?}");
                    assert!(pills.share < 0.25, "a pill is pale");
                }
            }
        });
    }
}
