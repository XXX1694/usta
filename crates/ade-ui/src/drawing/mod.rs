mod blocks;
mod export;
mod ink;
mod laid;
mod large;
mod lit;
mod menu;
mod paint;
mod plate;
mod raster;
mod reading;
mod ruler;
mod view;

use std::rc::Rc;

use gpui_kit::{App, Window};

pub(crate) use blocks::{Drawn, drawn};
pub(crate) use export::{FONT, png};
#[cfg(test)]
pub(crate) use ink::ink;
pub(crate) use ink::written;
pub(crate) use laid::{Sheet, is_laid, room_for};
pub(crate) use large::open as open_large;
pub(crate) use paint::trimmed;
pub(crate) use plate::{Grown, Plate};

pub(crate) type Opens = Rc<dyn Fn(&str, &mut Window, &mut App)>;
