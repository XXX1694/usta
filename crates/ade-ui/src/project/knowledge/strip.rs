use ade_core::time;
use ade_project::knowledge::{Shares, about};
use ade_words as say;
use ade_words::figures::grouped;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Hsla, Role, SharedString, TestSupportExt, div, relative};

use super::told::weight;
use crate::cockpit::Looked;
use crate::fill;
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, space};
use crate::trouble::reset_time;
use crate::widgets::dot;

struct Part {
    id: &'static str,
    name: &'static str,
    tokens: usize,
    ink: Hsla,
}

fn parts(shares: &Shares, cx: &App) -> [Part; 4] {
    [
        Part {
            id: "yours",
            name: say::knowledge::yours(),
            tokens: shares.ours,
            ink: cx.theme().foreground,
        },
        Part {
            id: "plugins",
            name: say::knowledge::plugins(),
            tokens: shares.plugins,
            ink: fill::soft(cx),
        },
        Part {
            id: "usta",
            name: say::knowledge::usta(),
            tokens: shares.usta,
            ink: fill::idle(cx),
        },
        Part {
            id: "rest",
            name: say::knowledge::claude_code_and_tools(),
            tokens: shares.rest,
            ink: fill::at_rest(cx),
        },
    ]
}

fn phrase(shares: &Shares) -> [String; 2] {
    [
        say::knowledge::before_your_first_message(grouped(about(shares.whole()))),
        say::knowledge::yours_are(grouped(about(shares.ours))),
    ]
}

pub(super) fn strip(looked: &Looked, leaf: Leaf, cx: &App) -> Div {
    let Some(shares) = &looked.shares else {
        let later = page::hint(say::knowledge::known_after_the_first(), cx)
            .id(ids::KNOWLEDGE_WHOLE)
            .test_support();
        return leaf.row(later).pt(space::S6);
    };
    let whole = shares.whole().max(1) as f32;
    let shown: Vec<Part> = parts(shares, cx)
        .into_iter()
        .filter(|part| part.tokens > 0)
        .collect();
    let told = shown
        .iter()
        .map(|part| format!("{} {}", part.name, weight(part.tokens)))
        .collect::<Vec<_>>()
        .join(", ");
    let quiet = cx.theme().muted_foreground;
    let [whole_said, ours_said] = phrase(shares);
    let last = looked.last_session.map(|at| {
        page::hint(
            say::knowledge::last_session(reset_time(at, time::now())),
            cx,
        )
        .id(ids::KNOWLEDGE_LAST)
        .flex_none()
        .test_support()
    });
    let bar = h_flex()
        .id(ids::KNOWLEDGE_STRIP)
        .w_full()
        .h(space::S1)
        .role(Role::Image)
        .aria_label(SharedString::from(told))
        .children(shown.iter().map(|part| {
            let share = part.tokens as f32 / whole;
            div()
                .h_full()
                .min_w(space::S1)
                .w(relative(share))
                .bg(part.ink)
        }))
        .test_support();
    let names = h_flex()
        .w_full()
        .flex_wrap()
        .gap_x(space::S5)
        .children(shown.iter().map(|part| {
            h_flex()
                .id(ids::knowledge_share(part.id))
                .gap(space::S2)
                .child(dot(part.ink))
                .child(page::hint(part.name, cx))
                .child(page::hint(weight(part.tokens), cx).tabular())
                .test_support()
        }));
    let body = v_flex()
        .w_full()
        .gap(space::S3)
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .items_baseline()
                .justify_between()
                .gap_x(space::S5)
                .child(
                    div()
                        .id(ids::KNOWLEDGE_WHOLE)
                        .type_title()
                        .child(
                            h_flex()
                                .flex_wrap()
                                .gap_x(space::S1)
                                .child(SharedString::from(whole_said))
                                .child(
                                    div().text_color(quiet).child(SharedString::from(ours_said)),
                                ),
                        )
                        .test_support(),
                )
                .children(last),
        )
        .child(bar)
        .child(names);
    leaf.row(body).pt(space::S6)
}

#[cfg(test)]
mod tests {
    use ade_project::knowledge::Shares;
    use gpui_kit::TestAppContext;
    use gpui_kit::component::ActiveTheme;

    use super::parts;
    use crate::look::{self, pairs::MARK, shade::ratio};

    #[gpui_kit::test]
    fn every_share_is_seen_on_the_page_and_is_quieter_than_the_one_before(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            for look in look::ready() {
                look::wear(look, false, cx);
                let page = cx.theme().background;
                let parts = parts(&Shares::default(), cx);
                let seen: Vec<f32> = parts.iter().map(|part| ratio(part.ink, page)).collect();
                assert!(seen.iter().all(|by| *by >= MARK), "{}: {seen:?}", look.id);
                let falls = seen.windows(2).all(|pair| pair[0] > pair[1]);
                assert!(falls, "{}: {seen:?}", look.id);
            }
        });
    }
}
