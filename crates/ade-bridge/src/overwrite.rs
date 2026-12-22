use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::oneshot;

use crate::event::{HookEvent, HookKind};

pub(crate) const LONGEST_LOOK: Duration = Duration::from_millis(200);

pub(crate) async fn replaces_a_file(event: &HookEvent) -> bool {
    match written(event) {
        Some(path) => within(LONGEST_LOOK, move || is_a_file(&path)).await,
        None => false,
    }
}

fn written(event: &HookEvent) -> Option<PathBuf> {
    let HookKind::PermissionRequest {
        tool_name,
        tool_input,
        ..
    } = &event.kind
    else {
        return None;
    };
    let path = tool_input.get("file_path").and_then(Value::as_str)?;
    let folder = event.common.cwd.clone().unwrap_or_default();
    (tool_name == "Write").then(|| folder.join(path))
}

fn is_a_file(path: &Path) -> bool {
    path.metadata().is_ok_and(|found| found.is_file())
}

pub(crate) async fn within(limit: Duration, look: impl FnOnce() -> bool + Send + 'static) -> bool {
    let (tell, told) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = tell.send(look());
    });
    matches!(tokio::time::timeout(limit, told).await, Ok(Ok(true)))
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[tokio::test]
    async fn a_disk_that_does_not_answer_is_not_waited_for() {
        let began = Instant::now();
        let slow = || {
            std::thread::sleep(Duration::from_secs(3));
            true
        };
        assert!(!within(Duration::from_millis(50), slow).await);
        assert!(began.elapsed() < Duration::from_secs(2));
        assert!(within(LONGEST_LOOK, || true).await);
    }
}
