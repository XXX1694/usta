use gpui_kit::component::{StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Pixels, Window, div};

use super::ask::{command, consequence, cut_command, framed, head_high, inside, question};
use super::choice::option;
use super::granting::told;
use super::held::Folding;
use crate::cockpit::Cockpit;
use crate::motion::{Edge, now, opened};
use crate::signal::Told;
use crate::surface::{Joint, beneath_an_island};
use crate::tokens::{Type, island, kit, space};

impl Folding {
    fn head(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
        let told = Told::of(&self.entry.session, &self.entry.line, cockpit.read(cx));
        h_flex()
            .w_full()
            .h(head_high())
            .items_end()
            .type_body()
            .child(div().min_w_0().truncate().font_medium().child(told.title))
    }

    fn answered(&self, cx: &App) -> Option<Div> {
        let choice = self.wants.choice.as_ref();
        let options = choice.map(|choice| {
            let labels = choice.options.iter().enumerate();
            let rows = labels.map(|(index, label)| {
                let is_chosen = self.answer.map(|answer| answer == index);
                option(label, index, is_chosen, cx)
                    .when(is_chosen == Some(false), |row| row.invisible())
            });
            v_flex().pt(space::S3).gap(space::S0_5).children(rows)
        });
        let grant = self.wants.grant.as_ref().zip(self.answer);
        let grant = grant.map(|(_, answer)| {
            let row = div().relative().h(kit::ICON_BUTTON).child(told(answer, cx));
            div().pt(space::S3).child(row)
        });
        options.or(grant)
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let passed = now(cx).saturating_duration_since(self.since);
        window.request_animation_frame();
        let gone = Edge::leaving(passed).words;
        let cut = cut_command(&self.wants, width, window, cx);
        let words = v_flex()
            .w_full()
            .opacity(gone)
            .child(self.head(cockpit, cx))
            .child(question(&self.wants))
            .children(self.wants.follows.iter().map(|it| consequence(*it, cx)))
            .children(cut.map(|cut| command(&cut, cx)))
            .children(self.answered(cx));
        let words = (gone > 0.).then_some(words);
        let sheet = beneath_an_island(Joint::Alone, cx).bottom(island::GAP);
        framed(Some(self.height * (1.0 - opened(passed))))
            .child(inside().child(sheet.opacity(gone)).children(words))
            .into_any_element()
    }
}
