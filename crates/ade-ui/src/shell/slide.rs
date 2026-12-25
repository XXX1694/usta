use std::rc::Rc;
use std::time::Instant;

use ade_core::SessionId;
use gpui_kit::base::ResizeHandleRenderer;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::resizable::resize_handle_appearance;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, Window, div};

use crate::cockpit::{CenterView, Fit, Half as Side};
use crate::motion::{Edge, now, turned_at};
use crate::theme::layout;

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
    beside_a_moving_one: bool,
}

#[derive(Debug, Default)]
pub(super) struct Slides {
    page: Option<Page>,
    columns: Option<[Column; 2]>,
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
            beside_a_moving_one: false,
        }
    }
}

impl Slides {
    pub(super) fn follow(
        &mut self,
        page: Page,
        fit: Fit,
        widths: (Pixels, Pixels),
        window: &Window,
        cx: &App,
    ) -> [Moving; 2] {
        let now = now(cx);
        let is_same_page = self.page.replace(page) == Some(page);
        let at_rest = |side, open, width| Column {
            side,
            open,
            since: None,
            width,
        };
        let columns = self.columns.get_or_insert([
            at_rest(Side::Left, fit.sidebar, widths.0),
            at_rest(Side::Right, fit.panel, widths.1),
        ]);
        columns[0].follow(fit.sidebar, widths.0, is_same_page, now);
        columns[1].follow(fit.panel, widths.1, is_same_page, now);
        let columns = columns.each_mut().map(|column| column.moving(window, cx));
        let is_moving = columns.iter().any(|column| !column.is_at_rest());
        columns.map(|column| Moving {
            beside_a_moving_one: is_moving,
            ..column
        })
    }

    pub(super) fn carry(columns: &[Moving; 2], page: AnyElement) -> Div {
        let [aside, beside] = columns;
        let pushed = aside.pushes() + beside.pushes();
        let stands = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(aside.hidden() + pushed)
            .right(beside.hidden() - pushed)
            .child(page);
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(-aside.hidden())
            .right(-beside.hidden())
            .overflow_hidden()
            .child(stands)
    }

    pub(super) fn dividers(columns: &[Moving; 2]) -> ResizeHandleRenderer {
        match columns.iter().any(|column| column.beside_a_moving_one) {
            true => Rc::new(|_, _, _| Some(div().into_any_element())),
            false => resize_handle_appearance(),
        }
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

    pub(super) fn hidden(&self) -> Pixels {
        match self.open && !self.is_at_rest() {
            true => self.width * (1.0 - self.edge.opened),
            false => Pixels::ZERO,
        }
    }

    pub(super) fn over(&self, column: AnyElement, cx: &App) -> Div {
        let whole = div().relative().size_full();
        if self.is_at_rest() || !self.open {
            return whole
                .child(column)
                .when(self.beside_a_moving_one, |whole| whole.child(self.line(cx)));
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

    pub(super) fn leaves(&self, cx: &App) -> Option<Div> {
        let is_gone = self.is_at_rest() || self.open;
        (!is_gone).then(|| {
            self.lined(self.width * self.edge.opened, cx)
                .bg(cx.theme().background)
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
            beside_a_moving_one: false,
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
}
