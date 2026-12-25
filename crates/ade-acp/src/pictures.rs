use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

const MOST: usize = 10;
const LARGEST: u64 = 8 * 1024 * 1024;
const KINDS: [(&str, &str); 5] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
];

fn kind_of(path: &Path) -> Option<&'static str> {
    let ending = path.extension()?.to_str()?.to_lowercase();
    let known = KINDS.iter().find(|(known, _)| *known == ending);
    known.map(|(_, kind)| *kind)
}

async fn block(path: &Path) -> Option<Value> {
    let kind = kind_of(path)?;
    let size = tokio::fs::metadata(path).await.ok()?.len();
    let bytes = match size <= LARGEST {
        true => tokio::fs::read(path).await.ok()?,
        false => return None,
    };
    Some(json!({ "type": "image", "mimeType": kind, "data": STANDARD.encode(bytes) }))
}

pub(crate) async fn blocks(pictures: &[PathBuf]) -> Vec<Value> {
    let mut blocks = Vec::new();
    for picture in pictures.iter().take(MOST) {
        match block(picture).await {
            Some(block) => blocks.push(block),
            None => tracing::warn!("a picture goes to the agent by its path only"),
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_a_picture_that_is_there_is_sent() {
        let room = tempfile::tempdir().unwrap();
        let picture = room.path().join("a.PNG");
        std::fs::write(&picture, [1, 2, 3]).unwrap();
        let text = room.path().join("a.txt");
        std::fs::write(&text, "a").unwrap();
        let all = [picture, text, room.path().join("gone.png")];
        let sent = blocks(&all).await;
        let wanted = json!({ "type": "image", "mimeType": "image/png", "data": "AQID" });
        assert_eq!(sent, [wanted]);
    }
}
