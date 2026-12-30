use ade_core::SessionId;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Window};

use crate::pulse::in_time;
use crate::session_sign::sign_of;
use crate::tokens::motion;

use super::own_with;

pub struct Running {
    session: SessionId,
    place: &'static str,
}

impl Running {
    pub fn hold(session: SessionId, place: &'static str, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self { session, place })
    }
}

impl Render for Running {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session;
        let child = match cx.reduce_motion() {
            true => sign_of(session, None).into_any_element(),
            false => in_time(motion::SIGN_RUNS, move |at| {
                sign_of(session, Some(at)).into_any_element()
            })
            .into_any_element(),
        };
        own_with(session, self.place, child)
    }
}
