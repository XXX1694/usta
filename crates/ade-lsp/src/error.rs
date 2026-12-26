#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LspError {
    #[error("the server is gone")]
    Gone,
    #[error("there is no server for this file")]
    Nobody,
    #[error("the server cannot do this")]
    Unable,
    #[error("the server refused: {words}")]
    Refused { code: i64, words: String },
    #[error("the server wants to move, create or delete files")]
    MovesFiles,
    #[error("the answer makes no sense")]
    Odd,
}

const CONTENT_MODIFIED: i64 = -32801;
const SERVER_CANCELLED: i64 = -32802;

impl LspError {
    pub fn is_to_be_asked_again(&self) -> bool {
        matches!(self, LspError::Refused { code, .. }
            if [CONTENT_MODIFIED, SERVER_CANCELLED].contains(code))
    }
}
