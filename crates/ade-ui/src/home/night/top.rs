use std::rc::Rc;

use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, Role, SharedString, TestSupportExt, Window, div, relative,
};

use super::super::away::Away;
use super::super::leaf::{Columns, Leaf};
use super::name_wide;
use super::scale::Scale;
use crate::cockpit::{Cockpit, HomeKey};
use crate::names::Script;
use crate::queue::morning::When;
use crate::tokens::{Type, face, night, size, space};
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
        Leaf::Annotated => columns.text - name_wide(columns.text) - night::SAID - space::S4 * 2.,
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

    pub(in crate::home) fn height() -> Pixels {
        night::OVER_THE_NIGHT + size::META_LINE + night::UNDER_THE_HOURS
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

    fn spent(
        &self,
        away: &Away,
        cockpit: &Entity<Cockpit>,
        columns: Columns,
        window: &Window,
        cx: &App,
    ) -> Option<SharedString> {
        let script = Script::words(face::NOTE.px());
        let reaches = |text: &str| script.reaches(text, window, cx);
        let beside = night::SCALE_NARROW + night::SAID_SHORTLY;
        let gaps = space::S4 * 2. + space::S2;
        let room = columns.text - beside.px() - gaps - reaches(self.title);
        let ways = away.spans(cockpit.read(cx))?.into_iter();
        let mut ways = ways.filter(|way| reaches(way) <= room);
        ways.next().map(SharedString::from)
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
        let line = || h_flex().flex_none().h(size::META_LINE);
        let title = line().pl(space::S1).child(self.title);
        let ends = |width: Pixels| line().w(width).justify_end();
        let body = h_flex().gap(space::S4);
        let body = match self.leaf {
            Leaf::Annotated => body
                .child(title.w(name_wide(columns.text)))
                .child(hours.flex_1())
                .child(ends(night::SAID.px()).children(away.beside_the_title(
                    cockpit,
                    &|_| true,
                    cx,
                ))),
            Leaf::Plain => {
                let spent = self.spent(away, cockpit, columns, window, cx);
                body.child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(space::S2)
                        .child(title)
                        .children(spent.map(|spent| div().tabular().child(spent))),
                )
                .child(hours.flex_none().w(night::SCALE_NARROW))
                .child(ends(night::SAID_SHORTLY.px()).children(away.marks(cockpit, cx)))
            }
        };
        div()
            .id(ids::home_section(HomeKey::Away.name()))
            .role(Role::Heading)
            .aria_label(self.title)
            .flex_none()
            .w_full()
            .h(Self::height())
            .pt(night::OVER_THE_NIGHT)
            .type_caption()
            .line_height(size::META_LINE)
            .text_color(cx.theme().muted_foreground)
            .child(body)
            .test_support()
            .into_any_element()
    }
}
