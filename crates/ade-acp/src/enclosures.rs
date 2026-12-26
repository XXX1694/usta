use std::path::{Path, PathBuf};

use ade_core::enclosed::{self, Opened};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

const MOST_PICTURES: usize = 10;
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

async fn picture(path: &Path) -> Option<Value> {
    let kind = kind_of(path)?;
    let size = tokio::fs::metadata(path).await.ok()?.len();
    let bytes = match size <= LARGEST {
        true => tokio::fs::read(path).await.ok()?,
        false => return None,
    };
    Some(json!({ "type": "image", "mimeType": kind, "data": STANDARD.encode(bytes) }))
}

fn address(path: &str) -> String {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte);
    let letters = path.bytes().map(|byte| match is_plain(byte) {
        true => char::from(byte).to_string(),
        false => format!("%{byte:02X}"),
    });
    format!("file://{}", letters.collect::<String>())
}

fn link(path: &Path) -> Value {
    let path = path.to_string_lossy();
    json!({
        "type": "resource_link",
        "name": enclosed::file_name(&path),
        "uri": address(&path),
    })
}

pub(crate) async fn blocks(text: &str, folder: &Path, takes_pictures: bool) -> Vec<Value> {
    let Opened { words, files } = enclosed::opened(text);
    let mut blocks = Vec::new();
    if !words.is_empty() {
        blocks.push(json!({ "type": "text", "text": words }));
    }
    let mut pictures = 0;
    for file in files {
        let path: PathBuf = folder.join(file);
        let may_be_shown = takes_pictures && pictures < MOST_PICTURES;
        let shown = match may_be_shown {
            true => picture(&path).await,
            false => None,
        };
        pictures += usize::from(shown.is_some());
        blocks.push(shown.unwrap_or_else(|| link(&path)));
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_picture_is_shown_to_who_sees_and_is_a_link_for_the_rest() {
        let room = tempfile::tempdir().unwrap();
        std::fs::write(room.path().join("a b.PNG"), [1, 2, 3]).unwrap();
        std::fs::write(room.path().join("a.txt"), "a").unwrap();
        let text = enclosed::enclose("Look at it", ["a b.PNG", "a.txt", "gone.png"]);
        let sent = blocks(&text, room.path(), true).await;
        let kinds: Vec<&str> = sent.iter().map(|it| it["type"].as_str().unwrap()).collect();
        let wanted = ["text", "image", "resource_link", "resource_link"];
        assert_eq!(kinds, wanted);
        assert_eq!(sent[0]["text"], "Look at it");
        assert_eq!(
            (&sent[1]["mimeType"], &sent[1]["data"]),
            (&json!("image/png"), &json!("AQID"))
        );
        let blind = blocks(&text, room.path(), false).await;
        assert_eq!(blind[1]["name"], "a b.PNG");
        assert!(blind[1]["uri"].as_str().unwrap().ends_with("/a%20b.PNG"));
        let plain = blocks("Only words", room.path(), true).await;
        assert_eq!(plain, [json!({ "type": "text", "text": "Only words" })]);
    }
}
