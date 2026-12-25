use std::fmt::{self, Debug, Formatter};

use serde_json::json;

use crate::client::Reply;

pub struct Applying(Option<Reply>);

impl Applying {
    pub(crate) fn over(reply: Reply) -> Self {
        Self(Some(reply))
    }

    pub fn is_done(mut self, lands: bool) {
        self.says(lands);
    }

    fn says(&mut self, lands: bool) {
        if let Some(reply) = self.0.take() {
            reply.gives(&json!({ "applied": lands }));
        }
    }
}

impl Drop for Applying {
    fn drop(&mut self) {
        self.says(false);
    }
}

impl Debug for Applying {
    fn fmt(&self, to: &mut Formatter<'_>) -> fmt::Result {
        to.debug_struct("Applying")
            .field("waits", &self.0.is_some())
            .finish()
    }
}
