use std::rc::Rc;

use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, Role, SharedString, TestSupportExt, Window, div, relative,
};

use super::super::away::Away;
use super::super::leaf::{Columns, Leaf};
use super::scale::Scale;
use crate::cockpit::{Cockpit, HomeKey};
use crate::names::Script;
use crate::queue::morning::When;
use crate::tokens::{Type, face, home, night, size, space};
use crate::{fill, ids};

#[derive(Clone)]
pub(in crate::home) struct Top {
    scale: Rc<Scale>,
    title: &'static str,
    leaf: Leaf,
}

pub(super) fn clock(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local).format("%H:%M").to_string()
}

fn scale_width(columns: Columns) -> Pixels {
    match columns.leaf {
        Leaf::Annotated => columns.text - home::NAME - night::SAID - space::S4 * 2.,
        Leaf::Plain => night::SCALE_NARROW.px(),
    }
}

impl Top {
    pub(super) fn of(scale: Rc<Scale>, when: When, leaf: Leaf) -> Self {
        let title = match when {
            When::Overnight => say::night::night(),
            When::Away | When::Lately => say::home::while_away(),
        };
        Self { scale, title, leaf }
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        let lines = match self.leaf {
            Leaf::Annotated => 1.,
            Leaf::Plain => 2.,
        };
        night::OVER_THE_NIGHT + size::META_LINE * lines + night::UNDER_THE_HOURS
    }

    fn limit(&self, width: Pixels, ends: [&str; 2], window: &Window, cx: &App) -> Option<Div> {
        let (from, to) = self.scale.longest_limit()?;
        let told = say::night::limit_until(clock(to));
        let reaches = |text: &str| Script::words(face::NOTE.px()).reaches(text, window, cx);
        let share = self.scale.share(from);
        let (begins, needs) = (width * share, reaches(&told));
        let after = reaches(ends[0]) + space::S3;
        let before = width - reaches(ends[1]) - space::S3;
        let fits = begins >= after && begins + needs <= before;
        let told = SharedString::from(told);
        fits.then(|| div().absolute().left(relative(share)).child(told))
    }

    fn hours(&self, width: Pixels, window: &Window, cx: &App) -> Div {
        let begins = clock(self.scale.from);
        let ends = match self.scale.ends_now {
            true => say::night::now().to_owned(),
            false => clock(self.scale.to),
        };
        let limit = self.limit(width, [&begins, &ends], window, cx);
        h_flex()
            .relative()
            .h(size::META_LINE)
            .justify_between()
            .type_note()
            .text_color(fill::idle(cx))
            .child(SharedString::from(begins))
            .children(limit)
            .child(SharedString::from(ends))
    }

    pub(in crate::home) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        away: &Away,
        columns: Columns,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let hours = self.hours(scale_width(columns), window, cx);
        let aside = away.beside_the_title(cockpit, cx);
        let title = h_flex().h(size::META_LINE).child(self.title);
        let body = match self.leaf {
            Leaf::Annotated => h_flex()
                .gap(space::S4)
                .child(title.flex_none().w(home::NAME))
                .child(hours.flex_1())
                .child(
                    h_flex()
                        .flex_none()
                        .w(night::SAID)
                        .h(size::META_LINE)
                        .justify_end()
                        .children(aside),
                )
                .into_any_element(),
            Leaf::Plain => v_flex()
                .child(
                    title
                        .justify_between()
                        .child(h_flex().flex_none().h(size::META_LINE).children(aside)),
                )
                .child(
                    h_flex()
                        .justify_end()
                        .gap(space::S4)
                        .child(hours.flex_none().w(night::SCALE_NARROW))
                        .child(div().flex_none().w(night::SAID_SHORTLY)),
                )
                .into_any_element(),
        };
        div()
            .id(ids::home_section(HomeKey::Away.name()))
            .role(Role::Heading)
            .aria_label(self.title)
            .flex_none()
            .w_full()
            .h(self.height())
            .pt(night::OVER_THE_NIGHT)
            .type_caption()
            .line_height(size::META_LINE)
            .text_color(cx.theme().muted_foreground)
            .child(body)
            .test_support()
            .into_any_element()
    }
}
