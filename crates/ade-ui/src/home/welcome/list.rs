use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, TestSupportExt, div};

use super::{Next, PROJECT, PROJECT_NOTE, Welcome, quiet_line, sign};
use crate::fill;
use crate::format::home_path;
use crate::home::leaf::Leaf;
use crate::ids;
use crate::page;
use crate::readiness::words::{Stands, Told};
use crate::tokens::{Type, face, press, size, space};

struct Row {
    number: &'static str,
    id: &'static str,
    stands: Stands,
    title: SharedString,
    note: Option<SharedString>,
    command: Option<Div>,
    button: Option<AnyElement>,
}

fn headline(steps: usize) -> &'static str {
    match steps {
        0 => "Looking around…",
        1 => "One step to the first answer.",
        2 => "Two steps to the first answer.",
        _ => "Three steps to the first answer.",
    }
}

impl Welcome {
    fn listed(&self, id: &'static str, told: &Told, leads: bool, cx: &Context<Self>) -> Row {
        let act = match id {
            ids::WELCOME_CLAUDE => ids::WELCOME_INSTALL,
            _ => ids::WELCOME_SIGN_IN,
        };
        Row {
            number: if id == ids::WELCOME_CLAUDE { "1" } else { "2" },
            id,
            stands: told.stands,
            title: told.title.clone(),
            note: told.note.clone(),
            command: self.command(told, cx),
            button: self.act(act, told, leads, cx).map(|button| {
                v_flex()
                    .items_end()
                    .gap(space::S2)
                    .child(button)
                    .children(self.other_way(told, cx))
                    .into_any_element()
            }),
        }
    }

    pub(super) fn list(&self, cx: &Context<Self>) -> AnyElement {
        let leaf = page::leaf(&self.cockpit, cx);
        let (claude, account, next) = self.told(cx);
        let project = self.cockpit.read(cx).first_project().cloned();
        let chosen = project.is_some();
        let ready = [&claude, &account].map(|told| told.stands) == [Stands::Ready; 2];
        if ready && !chosen {
            return self.only_the_project(leaf, cx);
        }
        let steps = [
            claude.stands != Stands::Ready,
            account.stands != Stands::Ready,
            !chosen,
        ];
        let left = steps.into_iter().filter(|step| *step).count();
        let project = match project {
            Some(project) => Row {
                number: "3",
                id: ids::WELCOME_PROJECT,
                stands: Stands::Ready,
                title: project.name.clone().into(),
                note: Some(home_path(&project.root).into()),
                command: None,
                button: None,
            },
            None => Row {
                number: "3",
                id: ids::WELCOME_PROJECT,
                stands: Stands::Missing,
                title: PROJECT.into(),
                note: Some(PROJECT_NOTE.into()),
                command: None,
                button: Some(self.choose(next == Next::Project, cx).into_any_element()),
            },
        };
        let rows = [
            self.listed(ids::WELCOME_CLAUDE, &claude, next == Next::Claude, cx),
            self.listed(ids::WELCOME_ACCOUNT, &account, next == Next::Account, cx),
            project,
        ];
        let head = div().type_display().child(headline(left));
        leaf.column()
            .pt(space::S12)
            .child(leaf.row(None, head).pb(space::S8))
            .children(rows.into_iter().map(|row| self.row(row, leaf, cx)))
            .child(
                leaf.row(None, h_flex().ml(-press::PAD).children(self.demo(cx)))
                    .pt(space::S6),
            )
            .into_any_element()
    }

    fn only_the_project(&self, leaf: Leaf, cx: &Context<Self>) -> AnyElement {
        let body = v_flex()
            .items_start()
            .child(div().type_display().child(PROJECT))
            .child(
                div()
                    .pt(space::S2)
                    .pb(space::S6)
                    .type_prose()
                    .text_color(cx.theme().muted_foreground)
                    .child(PROJECT_NOTE),
            )
            .child(self.choose(true, cx))
            .child(
                h_flex()
                    .pt(space::S8)
                    .ml(-press::PAD)
                    .children(self.demo(cx)),
            );
        leaf.column()
            .pt(space::S12)
            .child(leaf.row(None, body))
            .into_any_element()
    }

    fn row(&self, row: Row, leaf: Leaf, cx: &Context<Self>) -> AnyElement {
        let small = matches!(row.stands, Stands::Ready | Stands::Later);
        let missing = row.stands == Stands::Missing;
        let theme = cx.theme();
        let room = if small { space::S3 } else { space::S5 };
        let mark = match row.stands {
            Stands::Ready | Stands::Looking => sign(row.stands, cx),
            Stands::Missing | Stands::Later => div()
                .type_title()
                .text_color(match missing {
                    true => theme.foreground,
                    false => fill::off(),
                })
                .child(row.number)
                .into_any_element(),
        };
        let mark = h_flex()
            .flex_none()
            .justify_center()
            .size(size::HEADLINE)
            .child(mark);
        let title = div()
            .min_w_0()
            .truncate()
            .h(size::HEADLINE)
            .line_height(size::HEADLINE)
            .map(|title| match small {
                true => title
                    .text_size(face::BODY)
                    .text_color(theme.muted_foreground),
                false => title.type_title(),
            })
            .child(row.title);
        let beside = row.note.clone().filter(|_| row.stands == Stands::Later);
        let note = row.note.filter(|_| !small);
        let words =
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S1)
                .child(h_flex().gap(space::S2).child(title).children(
                    beside.map(|note| div().type_meta().text_color(fill::off()).child(note)),
                ))
                .children(note.map(|note| quiet_line(note, cx)))
                .children(
                    row.command
                        .map(|command| div().pt(space::S2).child(command)),
                );
        let (beside, within) = match leaf.annotated() {
            true => (Some(div().pt(room).child(mark)), None),
            false => (None, Some(mark)),
        };
        let body = h_flex()
            .id(row.id)
            .w_full()
            .items_start()
            .gap(space::S6)
            .py(room)
            .border_b_1()
            .border_color(theme.border)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_start()
                    .gap(space::S3)
                    .children(within)
                    .child(words),
            )
            .children(row.button.map(|button| div().flex_none().child(button)))
            .test_support();
        leaf.row(beside, body).into_any_element()
    }
}
