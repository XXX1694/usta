use ade_core::team::Member;
use ade_core::{Picture, Standing};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, SharedString, TestSupportExt, div};

use super::TeamView;
use super::who::Cast;
use super::words;
use crate::ids;
use crate::tokens::{Type, space};
use crate::words::Words as _;

pub(super) struct Fell {
    why: String,
    next: Option<String>,
    draft: Option<String>,
}

impl Fell {
    pub(super) fn of(member: &Member, picture: &Picture, cast: &Cast) -> Option<Self> {
        if member.standing() != Standing::Failed {
            return None;
        }
        let told = words::urgent(member, picture, None)?.near(cast);
        let is_alone = !member.is_main() && !words::is_led(member, picture);
        let draft = is_alone.then(|| {
            let why = told.told.trim_end_matches(['.', '!', '?']);
            say::team::again_draft(cast.name(member.key()), why)
        });
        Some(Self {
            why: told.told,
            next: told.next,
            draft,
        })
    }
}

impl TeamView {
    pub(super) fn fell(&self, fell: &Fell, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let why = div()
            .id(ids::TEAM_WHY)
            .w_full()
            .type_body()
            .text_color(theme.foreground)
            .aria_label(fell.why.clone())
            .child(SharedString::from(fell.why.clone()))
            .test_support();
        let next = fell.next.clone().map(|next| {
            div()
                .id(ids::TEAM_NEXT)
                .w_full()
                .type_meta()
                .text_color(theme.muted_foreground)
                .aria_label(next.clone())
                .child(SharedString::from(next))
                .test_support()
        });
        v_flex()
            .w_full()
            .pt(space::S3)
            .gap(space::S1)
            .child(why)
            .children(next)
    }

    pub(super) fn asks_again(&self, fell: &Fell, cx: &Context<Self>) -> Option<Button> {
        let draft = fell.draft.clone()?;
        let ask = Button::new(ids::TEAM_AGAIN)
            .label(say::team::ask_again())
            .offered(cx.theme().foreground, cx)
            .on_click(cx.listener(move |this, _, _, cx| this.ask_the_main_agent(&draft, cx)));
        Some(ask)
    }

    fn ask_the_main_agent(&mut self, draft: &str, cx: &mut Context<Self>) {
        let Some(session) = self.shown else {
            return;
        };
        self.cockpit.update(cx, |cockpit, cx| {
            if cockpit.selected() != Some(session) {
                cockpit.open_session(session, cx);
            }
            cockpit.show_chat(cx);
            cockpit.offer_draft(session, draft.to_owned(), cx);
        });
    }
}
