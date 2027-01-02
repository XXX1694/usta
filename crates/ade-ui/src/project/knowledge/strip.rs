use ade_core::time;
use ade_project::knowledge::{Shares, about};
use ade_words as say;
use ade_words::figures::grouped;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, HighlightStyle, Hsla, Role, SharedString, StyledText, TestSupportExt,
    div, relative,
};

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
            ink: cx.theme().muted_foreground,
        },
        Part {
            id: "rest",
            name: say::knowledge::claude_code_and_tools(),
            tokens: shares.rest,
            ink: fill::the_rest(cx),
        },
    ]
}

fn phrase(shares: &Shares, cx: &App) -> AnyElement {
    let whole = say::knowledge::before_your_first_message(grouped(about(shares.whole())));
    let ours = say::knowledge::yours_are(grouped(about(shares.ours)));
    let from = whole.len();
    let said = SharedString::from(format!("{whole} {ours}"));
    let quiet = HighlightStyle {
        color: Some(cx.theme().muted_foreground),
        ..HighlightStyle::default()
    };
    StyledText::new(said.clone())
        .with_highlights([(from..said.len(), quiet)])
        .test_text(said)
        .into_any_element()
}

fn headline(shares: &Shares, cx: &App) -> Div {
    let whole = div()
        .id(ids::KNOWLEDGE_WHOLE)
        .min_w_0()
        .type_title()
        .child(phrase(shares, cx))
        .test_support();
    h_flex()
        .w_full()
        .flex_wrap()
        .items_baseline()
        .justify_between()
        .gap_x(space::S5)
        .child(whole)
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
        .gap(space::S0_5)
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
        .child(headline(shares, cx).children(last))
        .child(bar)
        .child(names);
    leaf.row(body).pt(space::S6)
}

#[cfg(test)]
mod tests {
    use ade_project::knowledge::Shares;
    use ade_words::{Tongue, here};
    use gpui_kit::component::ActiveTheme;
    use gpui_kit::prelude::*;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{Context, Pixels, TestAppContext, Window, div, px};

    use super::{headline, parts};
    use crate::ids;
    use crate::look::{
        self,
        pairs::{LEVELS, MARK},
        shade::{apart, over, ratio},
    };
    use crate::tokens::size;

    const COLUMN: Pixels = px(552.);

    struct Column;

    impl Render for Column {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let shares = Shares {
                ours: 230,
                plugins: 0,
                usta: 1_200,
                rest: 54_000,
            };
            div().w(COLUMN).child(headline(&shares, cx))
        }
    }

    #[gpui_kit::test]
    fn the_headline_goes_to_a_second_line_before_it_leaves_the_column(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            look::wear(look::usual(), false, cx);
        });
        let _here = here(Tongue::Kazakh);
        let (_, cx) = cx.add_window_view(|_, _| Column);
        cx.update(|window, cx| {
            window.render_frame(cx);
            let said = window.find(ids::KNOWLEDGE_WHOLE).bounds();
            assert!(said.right() <= COLUMN, "{said:?}");
            assert!(said.size.height >= size::HEADLINE.px() * 2., "{said:?}");
        });
    }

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
                let on_the_page = |ink| over(ink, page);
                let steps = parts
                    .windows(2)
                    .map(|pair| apart(on_the_page(pair[0].ink), on_the_page(pair[1].ink)));
                let steps: Vec<f32> = steps.collect();
                let told_apart = steps.iter().all(|step| *step >= LEVELS * 1.5);
                assert!(told_apart, "{}: {steps:?} {seen:?}", look.id);
            }
        });
    }
}
