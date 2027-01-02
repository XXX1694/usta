use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, ElementId, Role, TestSupportExt, Window, div};

use super::{Now, Welcome};
use crate::motion::entering;
use crate::readiness::mend;
use crate::readiness::words::Told;
use crate::release::count;
use crate::shortcuts::AddProject;
use crate::tokens::{Type, size, space, welcome};
use crate::widgets::brand_mark;
use crate::words::Words as _;
use crate::{demo, ids, projects};

const NAME: &str = "Usta";

fn brand(cx: &App) -> Div {
    h_flex()
        .gap(space::S3)
        .child(brand_mark(size::TILE.px(), cx))
        .child(div().type_heading().child(NAME))
}

fn demo_word(cx: &App) -> Option<Button> {
    demo::can_be_seen(cx).then(|| {
        Button::new(ids::WELCOME_DEMO)
            .label(say::home::see_a_demo())
            .word(cx.theme().muted_foreground, cx)
            .on_click(|_, window, cx| demo::enter(window, cx))
    })
}

impl Welcome {
    fn choose(&self, cx: &App) -> Button {
        let cockpit = self.cockpit.clone();
        Button::new(ids::HOME_START)
            .label(say::home::choose_a_folder())
            .commit(false, cx)
            .track_focus(&self.first)
            .tooltip_with_action(say::commands::add_project(), &AddProject, None)
            .on_click(move |_, window, cx| projects::pick_to_begin(&cockpit, window, cx))
    }

    fn past(&self, cx: &App) -> Button {
        let cockpit = self.cockpit.clone();
        Button::new(ids::WELCOME_GO_ON)
            .label(say::home::company_signs_me_in())
            .tooltip(say::home::goes_on_without())
            .word_once_moved(
                self.stirred.since(Now::Account),
                cx.theme().muted_foreground,
                cx,
            )
            .on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.go_on_without_an_account(cx));
            })
    }

    fn acts(&self, now: Now, told: &Told, cx: &App) -> Div {
        let id = match now {
            Now::Claude => ids::WELCOME_INSTALL,
            Now::Account => ids::WELCOME_SIGN_IN,
            Now::Project => return h_flex().child(self.choose(cx)),
        };
        let act = mend::act(id, told, &self.cockpit, cx)
            .map(|act| act.commit(false, cx).track_focus(&self.first));
        let (ink, has_moved) = (cx.theme().muted_foreground, self.stirred.since(now));
        let other = mend::other_way(ids::WELCOME_CONSOLE, told, &self.cockpit, cx)
            .map(|other| other.word_once_moved(has_moved, ink, cx));
        let past = (now == Now::Account && told.step.is_some()).then(|| self.past(cx));
        h_flex()
            .gap(space::S2)
            .children(act)
            .children(other)
            .children(past)
    }

    fn below(&self, now: Now, told: &Told, cx: &App) -> Option<Div> {
        match now {
            Now::Project => Some(
                div()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(say::home::or_drop_it()),
            ),
            _ => mend::command(told, self.cockpit.read(cx).readiness(), cx),
        }
    }

    fn step(&self, now: Now, told: &Told, cx: &App) -> AnyElement {
        let quiet = cx.theme().muted_foreground;
        let title = div()
            .id(ids::WELCOME_TITLE)
            .role(Role::Heading)
            .aria_label(told.title.clone())
            .min_h(size::DISPLAY_LINE)
            .type_display()
            .child(told.title.clone())
            .test_support();
        let note = div()
            .id(ids::WELCOME_NOTE)
            .min_h(size::PROSE_LINE)
            .type_prose()
            .text_color(quiet)
            .children(told.note.clone())
            .test_support();
        let step = v_flex()
            .w_full()
            .items_center()
            .text_center()
            .child(title)
            .child(div().pt(space::S2).child(note))
            .child(
                div()
                    .pt(space::S6)
                    .h(space::S6 + size::ROW)
                    .child(self.acts(now, told, cx)),
            )
            .child(
                div()
                    .pt(space::S4)
                    .min_h(space::S4 + size::ROW_SM * 2.)
                    .children(self.below(now, told, cx)),
            );
        let key = ElementId::from((ElementId::from(ids::WELCOME_TITLE), told.title.clone()));
        entering(step, key, cx)
    }

    pub(super) fn stage(
        &self,
        now: Now,
        told: Option<Told>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        v_flex()
            .w_full()
            .min_h_full()
            .items_center()
            .justify_center()
            .px(space::S6)
            .pb(size::HEAD)
            .child(brand(cx))
            .child(
                div()
                    .w_full()
                    .min_h(welcome::STEP)
                    .pt(space::S8)
                    .children(told.map(|told| self.step(now, &told, cx))),
            )
            .child(self.path.draw(now, window, cx))
            .child(
                h_flex()
                    .h(space::S8 + size::ROW)
                    .pt(space::S8)
                    .children(demo_word(cx)),
            )
            .children(count::counts(cx).then(|| {
                let told = count::told(cx);
                div().w_full().pt(space::S6).text_center().child(told)
            }))
            .into_any_element()
    }
}
