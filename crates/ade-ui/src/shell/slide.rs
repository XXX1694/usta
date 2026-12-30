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
use crate::surface;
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
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Moving {
    side: Side,
    open: bool,
    edge: Edge,
    width: Pixels,
    spare: Pixels,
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
        if self.open != open {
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
        let shown = self.lined(self.width * self.edge.opened, cx);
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
mod tests {
    use std::time::Duration;

    use gpui_kit::px;

    use super::*;

    fn moving(side: Side, open: bool, after: u64) -> Moving {
        let start = Instant::now();
        let edge = Edge::at(open, Some(start), start + Duration::from_millis(after));
        Moving {
            side,
            open,
            edge,
            width: px(480.),
            spare: Pixels::ZERO,
        }
    }

    #[test]
    fn the_page_starts_where_it_stood_and_ends_at_its_new_place() {
        assert_eq!(moving(Side::Right, true, 0).pushes(), px(240.));
        assert_eq!(moving(Side::Right, false, 0).pushes(), px(-240.));
        assert_eq!(moving(Side::Left, true, 0).pushes(), px(-240.));
        assert_eq!(moving(Side::Left, false, 0).pushes(), px(240.));
        for (side, open) in [(Side::Left, true), (Side::Right, false)] {
            assert_eq!(moving(side, open, 500).pushes(), px(0.));
            assert!(moving(side, open, 500).is_at_rest());
        }
    }

    #[test]
    fn the_middle_gives_way_as_the_island_grows() {
        let opening = moving(Side::Right, true, 0);
        assert!(opening.reach() > px(400.), "{:?}", opening.reach());
        let open = moving(Side::Right, true, 500);
        assert_eq!(open.reach(), px(0.));
        let leaving = moving(Side::Right, false, 80);
        assert_eq!(leaving.reach(), px(0.));
    }
}
