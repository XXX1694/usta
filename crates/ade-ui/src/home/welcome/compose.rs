use ade_project::first_tasks;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Focusable as _, SharedString, TestSupportExt, Window, div,
};

use super::{Next, Welcome, choose_folder, sign};
use crate::fill;
use crate::ids;
use crate::page;
use crate::readiness::words::{Stands, Told};
use crate::session::composer::shell as composer_shell;
use crate::tokens::{Type, press, size, space};
use crate::words::Words as _;

const TITLE: &str = "What should Claude do first?";
const FOLDER: &str = "Choose a folder";
const SEND: &str = "Send";
const EXAMPLES: &str = "For example";

impl Welcome {
    fn needs(&self, told: &Told, id: &'static str, leads: bool, cx: &Context<Self>) -> Div {
        let act = match id {
            ids::WELCOME_CLAUDE => ids::WELCOME_INSTALL,
            _ => ids::WELCOME_SIGN_IN,
        };
        let theme = cx.theme();
        let quiet = told.stands != Stands::Missing;
        h_flex()
            .w_full()
            .items_start()
            .gap(space::S3)
            .py(space::S3)
            .border_b_1()
            .border_color(theme.border)
            .child(h_flex().h(size::TITLE_LINE).child(sign(told.stands, cx)))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .type_body()
                            .font_medium()
                            .when(quiet, |title| title.text_color(theme.muted_foreground))
                            .child(told.title.clone()),
                    )
                    .children(told.note.clone().filter(|_| !quiet).map(|note| {
                        div()
                            .type_meta()
                            .text_color(theme.muted_foreground)
                            .child(note)
                    }))
                    .children(
                        self.command(told, cx)
                            .map(|command| div().pt(space::S2).child(command)),
                    ),
            )
            .children(self.act(act, told, leads, cx).map(|button| {
                v_flex()
                    .flex_none()
                    .items_end()
                    .gap(space::S1)
                    .child(button)
                    .children(self.other_way(told, cx))
            }))
    }

    fn message(&self, window: &Window, cx: &Context<Self>) -> Div {
        let focused = self.message.focus_handle(cx).is_focused(window);
        let cockpit = self.cockpit.clone();
        let project = self.cockpit.read(cx).first_project();
        let name = project.map_or(SharedString::from(FOLDER), |project| {
            project.name.clone().into()
        });
        let folder = Button::new(ids::HOME_START)
            .label(name)
            .icon(gpui_kit::assets::IconName::Folder)
            .map(|folder| match self.told(cx).2 == Next::Project {
                true => folder.commit(false, cx).ml(press::PAD),
                false => folder.word(cx.theme().foreground, cx),
            })
            .on_click(move |_, window, cx| {
                choose_folder(&cockpit, window, cx);
            });
        composer_shell(focused, false, cx)
            .child(
                div()
                    .id(ids::WELCOME_MESSAGE)
                    .ml(-size::FIELD_INSET)
                    .child(Textarea::new(&self.message).appearance(false).type_prose())
                    .test_support(),
            )
            .child(
                h_flex()
                    .ml(-press::PAD)
                    .child(folder)
                    .child(div().flex_1())
                    .child(Button::new(ids::WELCOME_SEND).label(SEND).at_rest(cx)),
            )
    }

    fn examples(&self, cx: &Context<Self>) -> Div {
        let stack = self
            .cockpit
            .read(cx)
            .first_project()
            .and_then(|project| project.stack.clone());
        let tasks = first_tasks(stack.as_deref(), self.empty);
        v_flex()
            .w_full()
            .items_start()
            .child(
                div()
                    .type_note()
                    .text_color(cx.theme().muted_foreground)
                    .pb(space::S1)
                    .child(EXAMPLES),
            )
            .children(tasks.into_iter().enumerate().map(|(at, task)| {
                Button::new(ids::first_task(at))
                    .label(task)
                    .word(fill::control(), cx)
                    .font_normal()
                    .ml(-press::PAD)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.message.update(cx, |message, cx| {
                            message.set_value(task, window, cx);
                            message.focus(window, cx);
                        });
                    }))
            }))
    }

    pub(super) fn compose(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let leaf = page::leaf(&self.cockpit, cx);
        let (claude, account, next) = self.told(cx);
        let ready = claude.stands == Stands::Ready && account.stands == Stands::Ready;
        let needs = (!ready).then(|| {
            v_flex()
                .w_full()
                .pt(space::S6)
                .child(
                    div()
                        .type_title()
                        .pb(space::S2)
                        .child("Before it can answer"),
                )
                .child(self.needs(&claude, ids::WELCOME_CLAUDE, next == Next::Claude, cx))
                .child(self.needs(&account, ids::WELCOME_ACCOUNT, next == Next::Account, cx))
        });
        leaf.column()
            .pt(space::S12)
            .child(leaf.row(None, div().type_display().child(TITLE)))
            .child(leaf.row(None, self.message(window, cx)).pt(space::S6))
            .children(needs.map(|needs| leaf.row(None, needs)))
            .child(leaf.row(None, self.examples(cx)).pt(space::S6))
            .child(
                leaf.row(None, h_flex().ml(-press::PAD).children(self.demo(cx)))
                    .pt(space::S6),
            )
            .into_any_element()
    }
}
