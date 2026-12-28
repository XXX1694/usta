use ade_core::SessionId;

use super::{way_back, ways_back_in};
use crate::engine::neighbours::{Called, Calling, Neighbours};

pub(crate) const FILES_GO_BACK: &str = "The person is bringing the files of this folder back to an \
earlier state through Usta, and it is not over yet, so this call did not run. Wait a few seconds \
and make it again. Read again the files you need before you change them.";

pub(crate) async fn a_call_begins(
    neighbours: &Neighbours,
    session: SessionId,
) -> Result<Option<Calling>, &'static str> {
    let Some(called) = neighbours.calls(session) else {
        return Ok(None);
    };
    let Called {
        calling,
        folder,
        own,
    } = called;
    let beside = ways_back_in(neighbours.clone(), session, folder).await;
    let own_is_quiet = way_back::close_at_once(&own);
    match way_back::give_way_at_once(&beside) && own_is_quiet {
        true => Ok(Some(calling)),
        false => Err(FILES_GO_BACK),
    }
}

#[cfg(test)]
mod tests;
