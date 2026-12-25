use ade_core::SessionId;
use gpui_kit::ElementId;

use super::scoped;

pub const CHANGES_PROOF: &str = "changes-proof";
pub const PROOF_ADD_CHECKS: &str = "proof-add-checks";

pub fn proof_line(session: SessionId) -> ElementId {
    scoped("proof-line", session.to_string())
}

pub fn proof_told(session: SessionId) -> ElementId {
    scoped("proof-told", session.to_string())
}
