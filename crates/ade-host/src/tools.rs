use ade_bridge::{Answering, Asked, Tools};
use serde_json::json;

const NO_WINDOW: &str = "The Usta window is closed. Devices and the board need it.";

pub(crate) struct NoWindow;

impl Tools for NoWindow {
    fn call(&self, _: Asked) -> Answering {
        Box::pin(async { json!({ "text": NO_WINDOW, "failed": true }) })
    }

    fn types_a_password(&self, _: ade_core::SessionId, _: &serde_json::Value) -> bool {
        true
    }
}
