use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, div};

use super::{Next, PROJECT, PROJECT_NOTE, Welcome, sign};
use crate::fill;
use crate::ids;
use crate::readiness::words::{Stands, Told};
use crate::tokens::{Type, size, space, width};
use crate::widgets::{brand_mark, inline_icon};

const NAMES: [&str; 3] = ["Claude Code", "Account", "Project"];

impl Welcome {
    fn rail(&self, stands: [Stands; 3], now: usize, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let parts = NAMES.iter().zip(stands).enumerate();
        h_flex()
            .gap(space::S3)
            .children(parts.map(|(at, (name, stands))| {
                let ready = stands == Stands::Ready;
                let ink = match at == now {
                    true => theme.foreground,
                    false if ready => theme.muted_foreground,
                    false => fill::off(),
                };
                h_flex()
                    .gap(space::S2)
                    .when(at > 0, |part| {
                        part.child(
                            inline_icon(IconName::ChevronRight)
                                .text_color(fill::off())
                                .mr(space::S1),
                        )
                    })
                    .children(ready.then(|| sign(stands, cx)))
                    .child(div().type_body().text_color(ink).child(*name))
            }))
    }

    pub(super) fn stage(&self, cx: &Context<Self>) -> AnyElement {
        let (claude, account, next) = self.told(cx);
        let chosen = self.cockpit.read(cx).first_project().is_some();
        let project = Told {
            stands: if chosen { Stands::Ready } else { Stands::Later },
            title: PROJECT.into(),
            note: Some(PROJECT_NOTE.into()),
            step: None,
        };
        let stands = [claude.stands, account.stands, project.stands];
        let looking = [&claude, &account]
            .into_iter()
            .position(|told| told.stands == Stands::Looking);
        let now = looking.unwrap_or(match next {
            Next::Claude => 0,
            Next::Account => 1,
            Next::Project => 2,
        });
        let told = [claude, account, project][now].clone();
        let act = match now {
            0 => ids::WELCOME_INSTALL,
            _ => ids::WELCOME_SIGN_IN,
        };
        let button = match now {
            0 | 1 => self.act(act, &told, true, cx),
            _ => Some(self.choose(true, cx)),
        };
        let begun = now < 2 || stands[..2] != [Stands::Ready; 2];
        let note: Option<SharedString> = told.note.clone();
        v_flex()
            .w_full()
            .min_h_full()
            .items_center()
            .justify_center()
            .px(space::S8)
            .pb(size::HEAD)
            .child(brand_mark(size::TILE, cx))
            .child(
                div()
                    .pt(space::S6)
                    .type_display()
                    .text_center()
                    .child(told.title.clone()),
            )
            .children(note.map(|note| {
                div()
                    .pt(space::S3)
                    .max_w(width::SAMPLE)
                    .text_center()
                    .type_prose()
                    .text_color(cx.theme().muted_foreground)
                    .child(note)
            }))
            .children(
                self.command(&told, cx)
                    .map(|command| div().pt(space::S5).text_center().child(command)),
            )
            .children(button.map(|button| {
                v_flex()
                    .items_center()
                    .pt(space::S6)
                    .gap(space::S2)
                    .child(button)
                    .children(self.other_way(&told, cx))
            }))
            .when(begun, |stage| {
                stage.child(div().pt(space::S10).child(self.rail(stands, now, cx)))
            })
            .child(div().pt(space::S6).children(self.demo(cx)))
            .into_any_element()
    }
}
