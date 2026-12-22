mod axe;
mod backstage;
mod canvas;
mod clock;
mod fault;
mod helper;
mod link;
#[cfg(test)]
mod link_tests;
mod luck;
mod own;
mod port;
mod shots;
mod source;
mod stream;
#[cfg(test)]
mod tests;
mod typing;
mod way;
mod wire;

use self::backstage::Simulated;
use self::source::Patience;
use self::way::Turns;
use super::clipboard::Clipboard;
use super::{Simctl, shape};
use crate::live::Live;

pub(super) fn serve(udid: &str, port: &str) -> Result<(), String> {
    helper::serve(udid, port)
}

pub(super) fn open(simctl: &Simctl, udid: &str, clipboard: Clipboard) -> Live {
    let body = shape::of(simctl, udid);
    let (model, shape) = match body {
        Ok(body) => (body.model, Some(body.shape)),
        Err(error) => {
            tracing::warn!(%error, "the shape of a simulator is not known");
            (String::new(), None)
        }
    };
    let backstage = Simulated {
        simctl: simctl.clone(),
        udid: udid.to_owned(),
        clipboard,
        turns_over: model.starts_with("iPad"),
    };
    let live = source::open(&model, Turns::default(), Patience::default(), backstage);
    match shape {
        Some(shape) => live.shaped(shape),
        None => live,
    }
}
