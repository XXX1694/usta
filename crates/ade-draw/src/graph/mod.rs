mod bands;
mod cells;
mod centre;
mod circles;
mod cost;
mod nets;
mod order;
mod place;
mod route;
mod rows;
mod score;
mod simplex;
mod slots;
mod sorting;

use crate::shape::{Area, Point};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extent {
    pub across: f32,
    pub along: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub before: f32,
    pub after: f32,
    pub over: f32,
    pub under: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub extent: Extent,
    pub pen: Option<usize>,
    pub rigid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    pub parent: Option<usize>,
    pub room: Room,
    pub least: Extent,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub label: Option<Extent>,
    pub heads: (bool, bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaps {
    pub item: f32,
    pub lane: f32,
    pub track: f32,
    pub row: f32,
    pub head: f32,
    pub stem: f32,
    pub shaft: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub items: Vec<Item>,
    pub pens: Vec<Pen>,
    pub links: Vec<Link>,
    pub across: f32,
    pub gaps: Gaps,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Route {
    pub points: Vec<Point>,
    pub label: Option<Point>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laid {
    pub items: Vec<Area>,
    pub pens: Vec<Area>,
    pub routes: Vec<Route>,
    pub across: f32,
    pub along: f32,
    pub crossings: usize,
    pub bends: usize,
    pub folds: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Care {
    Rough,
    Fine,
}

pub fn lay(plan: &Plan, care: Care) -> Laid {
    if plan.items.is_empty() {
        return Laid::default();
    }
    let rows = rows::rows(plan);
    let cells = cells::Cells::of(plan, &rows);
    let mut laid = order::best(plan, &cells, care);
    laid.folds = rows.folds;
    laid
}

fn drawn(plan: &Plan, cells: &cells::Cells, order: &[usize]) -> (f32, Laid) {
    let mut slots = slots::slots(plan, cells, order);
    let across = place::place(plan, cells, order, &slots);
    slots::snap(plan, cells, &mut slots, &across.cell);
    let mut laid = route::route(plan, cells, order, &slots, &across);
    laid.crossings = score::crossings(plan, &laid);
    (score::score(plan, &laid), laid)
}
