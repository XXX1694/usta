use std::rc::Rc;

use ade_core::{ProjectId, SavedPrompt};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Role, SharedString, TestSupportExt, Window, div};

use super::{for_a, forget};
use crate::tokens::{Type, press, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};
use crate::words::Words as _;
use crate::{fill, ids};

const MOST: usize = 5;

type Picks = Rc<dyn Fn(&str, &mut Window, &mut App)>;

fn row(prompt: &SavedPrompt, picks: &Picks, cx: &App) -> impl IntoElement + use<> {
    let (id, text, picks) = (prompt.id, prompt.text.clone(), Rc::clone(picks));
    let title = SharedString::from(prompt.title().to_owned());
    let adds = say::panel::add_to_message();
    let words = Button::new(ids::saved_prompt(id))
        .word(cx.theme().muted_foreground, cx)
        .flex_1()
        .min_w_0()
        .h(size::ROW_LG)
        .font_normal()
        .accessibility_label(SharedString::from(format!("{adds}: {title}")))
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S2)
                .child(
                    inline_icon(IconName::Bookmark)
                        .flex_none()
                        .text_color(fill::idle(cx)),
                )
                .child(div().flex_1().min_w_0().text_left().truncate().child(title)),
        )
        .on_click(move |_, window, cx| picks(&text, window, cx));
    let removes = Button::new(ids::saved_prompt_remove(id))
        .ghost()
        .xsmall()
        .icon(inline_icon(IconName::X))
        .text_color(fill::idle(cx))
        .tooltip(say::session::remove())
        .accessibility_label(say::session::remove())
        .on_click(move |_, window, cx| forget(id, window, cx));
    h_flex()
        .group(ROW_GROUP)
        .w_full()
        .gap(space::S1)
        .child(words)
        .child(
            div()
                .flex_none()
                .invisible()
                .group_hover(ROW_GROUP, |removes| removes.visible())
                .child(removes),
        )
}

pub(crate) fn offered(
    project: Option<ProjectId>,
    picks: impl Fn(&str, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Option<AnyElement> {
    let prompts = for_a(project, cx);
    if prompts.is_empty() {
        return None;
    }
    let picks: Picks = Rc::new(picks);
    let left = prompts.len().saturating_sub(MOST);
    let rows = prompts.iter().take(MOST);
    let rows: Vec<AnyElement> = rows
        .map(|prompt| row(prompt, &picks, cx).into_any_element())
        .collect();
    let more = (left > 0).then(|| {
        div()
            .px(press::PAD)
            .type_note()
            .text_color(fill::idle(cx))
            .child(SharedString::from(say::saved::more_in_the_search(left)))
    });
    Some(
        v_flex()
            .id(ids::SAVED_PROMPTS)
            .role(Role::Group)
            .aria_label(say::saved::saved_requests())
            .mx(-press::PAD)
            .children(rows)
            .children(more)
            .test_support()
            .into_any_element(),
    )
}
