use std::rc::Rc;
use std::time::Instant;

use ade_core::SessionId;
use gpui_kit::base::ResizeHandleRenderer;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, TestSupportExt as _, Window, div};

use crate::cockpit::{CenterView, Fit, Half as Side};
use crate::ids;
use crate::look::{ActiveLook as _, Material};
use crate::motion::{Edge, now, turned_at};
use crate::surface::{self, Stretch};
use crate::theme::layout;
use crate::tokens::island::Around;
use crate::tokens::radius;

pub(super) type Page = (CenterView, Option<SessionId>, bool);

#[derive(Clone, Copy, Debug)]
struct Column {
    side: Side,
    open: bool,
    since: Option<Instant>,
    width: Pixels,
    turned: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Moving {
    side: Side,
    open: bool,
    edge: Edge,
    width: Pixels,
    spare: Pixels,
    turned: bool,
}

#[derive(Debug, Default)]
pub(super) struct Slides {
    page: Option<Page>,
    column: Option<Column>,
}

#[derive(Debug, Default)]
pub(super) struct Halves(Option<Column>);

impl Halves {
    pub(super) fn follow(
        &mut self,
        open: bool,
        (side, width): (Side, Pixels),
        window: &Window,
        cx: &App,
    ) -> Moving {
        let column = self.0.get_or_insert(Column {
            side,
            open,
            since: None,
            width,
            turned: false,
        });
        if column.open != open {
            column.side = side;
        }
        column.follow(open, width, true, now(cx));
        column.moving(window, cx)
    }

    pub(super) fn are_away(&mut self) {
        self.0 = None;
    }
}

impl Column {
    fn follow(&mut self, open: bool, width: Pixels, is_same_page: bool, now: Instant) {
        self.turned = self.open != open;
        if self.turned {
            self.since = is_same_page.then(|| turned_at(open, self.since, now));
            self.open = open;
        }
        if open {
            self.width = width;
        }
    }

    fn moving(&mut self, window: &Window, cx: &App) -> Moving {
        let edge = Edge::shown(self.open, self.since, window, cx);
        if !edge.moves() && edge.opened == f32::from(u8::from(self.open)) {
            self.since = None;
        }
        Moving {
            side: self.side,
            open: self.open,
            edge,
            width: self.width,
            spare: Pixels::ZERO,
            turned: self.turned,
        }
    }
}

impl Slides {
    pub(super) fn follow(
        &mut self,
        page: Page,
        fit: Fit,
        (width, spare): (Pixels, Pixels),
        window: &Window,
        cx: &App,
    ) -> Moving {
        let now = now(cx);
        let is_same_page = self.page.replace(page) == Some(page);
        let column = self.column.get_or_insert(Column {
            side: Side::Right,
            open: fit.panel,
            since: None,
            width,
            turned: false,
        });
        column.follow(fit.panel, width, is_same_page, now);
        Moving {
            spare,
            ..column.moving(window, cx)
        }
    }

    pub(super) fn carry(beside: &Moving, page: AnyElement) -> Div {
        let pushed = beside.pushes();
        let stands = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(pushed)
            .right(beside.reach() - pushed)
            .child(page);
        div().absolute().inset_0().overflow_hidden().child(stands)
    }

    pub(super) fn between(
        id: &'static str,
        beside: &Moving,
        (around, material): (Around, Option<Material>),
        page: impl IntoElement,
        cx: &App,
    ) -> Div {
        let island = match material {
            Some(material) => surface::rimmed(material, page, cx),
            None => surface::bare(page),
        };
        let island = island.id(id);
        let stands = div()
            .absolute()
            .top(around.top)
            .bottom(around.bottom)
            .left(around.left)
            .right(around.right - beside.reach())
            .child(island.test_support());
        div().relative().size_full().child(stands)
    }

    pub(super) fn leaves(panel: &Moving, across: Pixels, cx: &App) -> Option<Div> {
        panel.leaves_as_island(across, cx)
    }

    pub(super) fn dividers() -> ResizeHandleRenderer {
        Rc::new(|_, _, _| Some(div().into_any_element()))
    }
}

impl Moving {
    pub(super) fn is_at_rest(&self) -> bool {
        !self.edge.moves() && self.edge.opened == f32::from(u8::from(self.open))
    }

    pub(super) fn pushes(&self) -> Pixels {
        let still_to_go = match self.open {
            true => 1.0 - self.edge.opened,
            false => -self.edge.opened,
        };
        let way = match self.side {
            Side::Left => -0.5,
            Side::Right => 0.5,
        };
        self.width * (way * still_to_go)
    }

    pub(super) fn has_turned(&self) -> bool {
        self.turned
    }

    pub(super) fn stretch(&self, across: Pixels, gap: Pixels) -> Stretch {
        let pushed = self.pushes();
        let beyond = match self.open {
            true => self.reach(),
            false => -(self.width - across + gap) * self.edge.opened,
        };
        match self.is_at_rest() {
            true => Stretch::default(),
            false => Stretch {
                left: pushed,
                right: beyond - pushed,
            },
        }
    }

    pub(super) fn stretch_of_a_half(&self) -> Stretch {
        let pushed = self.pushes().abs();
        let both = match self.open {
            true => pushed,
            false => -pushed,
        };
        Stretch {
            left: both,
            right: both,
        }
    }

    pub(super) fn reach(&self) -> Pixels {
        match self.open && !self.is_at_rest() {
            true => (self.width - self.spare) * (1.0 - self.edge.opened),
            false => Pixels::ZERO,
        }
    }

    pub(super) fn over(
        &self,
        id: &'static str,
        (around, material): (Around, Material),
        column: AnyElement,
        cx: &App,
    ) -> Div {
        let whole = div().relative().size_full();
        let sheet = div().absolute().top(around.top).bottom(around.bottom);
        if self.is_at_rest() || !self.open {
            let island = surface::rimmed(material, column, cx).id(id);
            let sheet = sheet.left(around.left).right(around.right);
            return whole.child(sheet.child(island.test_support()));
        }
        let sheet = match self.side {
            Side::Left => sheet.left(around.left),
            Side::Right => sheet.right(around.right),
        };
        let room = self.width - around.across();
        let stands = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(room)
            .opacity(self.edge.words)
            .child(column);
        let stands = match self.side {
            Side::Left => stands.left_0(),
            Side::Right => stands.right_0(),
        };
        let island = surface::rimmed(material, stands, cx).id(id);
        whole.child(
            sheet
                .w(room * self.edge.opened)
                .child(island.test_support()),
        )
    }

    pub(super) fn half(&self, column: AnyElement, cx: &App) -> Div {
        let whole = div().relative().size_full();
        if self.is_at_rest() || !self.open {
            return whole.child(column);
        }
        let stands = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(self.width)
            .opacity(self.edge.words)
            .child(column);
        let ground = div()
            .absolute()
            .inset_0()
            .opacity(1.0 - self.edge.words)
            .bg(cx.look().glass.of(Material::Pane));
        let shown = self.lined(self.width * self.edge.opened, cx).child(ground);
        whole.child(shown.child(match self.side {
            Side::Left => stands.left_0(),
            Side::Right => stands.right_0(),
        }))
    }

    pub(super) fn leaves_as_sheet(&self, material: Material, cx: &App) -> Option<Div> {
        let is_gone = self.is_at_rest() || self.open;
        (!is_gone).then(|| {
            self.lined(self.width * self.edge.opened, cx)
                .bg(cx.look().glass.solid(material))
        })
    }

    pub(super) fn leaves_as_island(&self, across: Pixels, cx: &App) -> Option<Div> {
        let is_gone = self.is_at_rest() || self.open;
        (!is_gone).then(|| {
            let glass = &cx.look().glass;
            let width = (self.width - across) * self.edge.opened;
            let body = div().size_full().opacity(self.edge.words);
            let rim = div()
                .absolute()
                .inset_0()
                .border_1()
                .border_color(glass.hair)
                .rounded(radius::PANE);
            let island = div()
                .id(ids::ISLAND_PANEL)
                .relative()
                .size_full()
                .overflow_hidden()
                .bg(glass.solid(Material::Pane))
                .rounded(radius::PANE)
                .child(body)
                .child(rim);
            let sheet = div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(width)
                .overflow_hidden()
                .child(island.test_support());
            match self.side {
                Side::Left => sheet.left_0(),
                Side::Right => sheet.right_0(),
            }
        })
    }

    fn lined(&self, width: Pixels, cx: &App) -> Div {
        let sheet = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(width)
            .overflow_hidden()
            .child(self.line(cx));
        match self.side {
            Side::Left => sheet.left_0(),
            Side::Right => sheet.right_0(),
        }
    }

    fn line(&self, cx: &App) -> Div {
        let line = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(layout::HAIRLINE)
            .bg(cx.theme().border);
        match self.side {
            Side::Left => line.right_0(),
            Side::Right => line.left_0(),
        }
    }
}

#[cfg(test)]
mod tests;
