use std::time::{Duration, Instant};

use ade_bridge::Bridge;
use ade_core::SessionId;
use serde_json::Value;

use super::hook;

#[derive(Clone)]
pub struct Line {
    port: u16,
    token: String,
    pub session: SessionId,
}

impl Line {
    pub fn to(bridge: &Bridge, session: SessionId) -> Self {
        Self {
            port: bridge.port(),
            token: bridge.token().to_owned(),
            session,
        }
    }

    pub async fn send(&self, route: &str, event: &str, extra: Value) -> (u16, String) {
        let session = self.session.to_string();
        let path = format!("/{route}/{event}");
        let body = hook(event, extra);
        super::post(self.port, &path, Some(&self.token), Some(&session), &body).await
    }

    pub async fn tell(&self, event: &str, extra: Value) {
        assert_eq!(self.send("notify", event, extra).await.0, 204, "{event}");
    }

    pub async fn guarded(&self, call: Value) -> (Duration, (u16, String)) {
        let began = Instant::now();
        let answer = self.send("ask", "PreToolUse", call).await;
        (began.elapsed(), answer)
    }
}
