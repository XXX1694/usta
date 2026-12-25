use std::path::PathBuf;

use ade_files::link::{Place, places};
use ade_terminal::RowRange;
use gpui_kit::{
    AppContext as _, Context, EventEmitter, Modifiers, ModifiersChangedEvent, MouseDownEvent, Task,
    Window,
};

use super::TerminalView;
use super::mouse::cell_at;
use crate::closed::Part;
use crate::cockpit::is_a_file_near;

pub struct PlacePressed(pub Place);

impl EventEmitter<PlacePressed> for TerminalView {}

struct Pointed {
    place: Place,
    cells: Vec<RowRange>,
    is_there: Option<bool>,
    _looks: Task<()>,
}

pub(super) struct Pointing {
    root: Option<PathBuf>,
    at: Option<Pointed>,
}

impl Pointing {
    pub(super) fn from(root: Option<PathBuf>) -> Self {
        Self { root, at: None }
    }

    pub(super) fn underlined(&self) -> &[RowRange] {
        let at = self.at.as_ref().filter(|at| at.is_there == Some(true));
        at.map_or(&[], |at| &at.cells)
    }

    fn is_at(&self, place: &Place, cells: &[RowRange]) -> bool {
        let at = self.at.as_ref();
        at.is_some_and(|at| at.place == *place && at.cells == cells)
    }
}

impl TerminalView {
    pub fn underlined(&self) -> &[RowRange] {
        self.pointing.underlined()
    }

    fn place_here(&self) -> Option<(Place, Vec<RowRange>)> {
        let (row, column) = self.hovered?;
        let line = self.snapshot.as_ref()?.whole_line(row);
        let at = line.byte_at(row, column)?;
        let mut told = places(line.text()).into_iter();
        let place = told.find(|place| place.text.contains(&at))?;
        let cells = line.rows_of(&place.text);
        Some((place, cells))
    }

    pub(super) fn points(&mut self, held: Modifiers, cx: &mut Context<Self>) {
        let may_point = held.platform && !self.selecting && Part::Code.is_open();
        let root = self.pointing.root.clone().filter(|_| may_point);
        let told = root.and_then(|root| Some((root, self.place_here()?)));
        let Some((root, (place, cells))) = told else {
            if self.pointing.at.take().is_some() {
                cx.notify();
            }
            return;
        };
        if self.pointing.is_at(&place, &cells) {
            return;
        }
        let path = place.path.clone();
        let looked = cx.background_spawn(async move { is_a_file_near(&root, &path) });
        let looks = cx.spawn(async move |this, cx| {
            let is_there = looked.await;
            this.update(cx, |view, cx| {
                if let Some(at) = &mut view.pointing.at {
                    at.is_there = Some(is_there);
                }
                cx.notify();
            })
            .ok();
        });
        self.pointing.at = Some(Pointed {
            place,
            cells,
            is_there: None,
            _looks: looks,
        });
        cx.notify();
    }

    pub(super) fn points_at_what_is_left(&mut self) {
        if self.pointing.at.is_none() {
            return;
        }
        let here = self.place_here();
        if !here.is_some_and(|(place, cells)| self.pointing.is_at(&place, &cells)) {
            self.pointing.at = None;
        }
    }

    pub(super) fn holds_other_keys(
        &mut self,
        event: &ModifiersChangedEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.points(event.modifiers, cx);
    }

    pub(super) fn is_pointed_at(&mut self, is_over: &bool, _: &mut Window, cx: &mut Context<Self>) {
        if !is_over {
            self.hovered = None;
            self.points(Modifiers::none(), cx);
        }
    }

    pub(super) fn left_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(grid) = self.grid().filter(|_| event.modifiers.platform) {
            let at = cell_at(event.position, self.origin, self.cell, grid);
            self.hovered = Some((at.row, at.column));
            self.points(event.modifiers, cx);
            let pressed = self.pointing.at.as_ref();
            if let Some(pressed) = pressed.filter(|at| at.is_there != Some(false)) {
                return cx.emit(PlacePressed(pressed.place.clone()));
            }
        }
        self.mouse_down(event, window, cx);
    }
}
