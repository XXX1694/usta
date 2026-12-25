use std::sync::{Arc, Mutex};

use ade_small::Door;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

type Asked = Arc<Mutex<Vec<String>>>;

pub struct Pretend {
    pub door: Door,
    asked: Asked,
}

impl Pretend {
    pub async fn that(answers: impl Fn(&str) -> Option<String> + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let door = Door::on(listener.local_addr().unwrap().port());
        let asked = Asked::default();
        let (heard, answers) = (Arc::clone(&asked), Arc::new(answers));
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let (heard, answers) = (Arc::clone(&heard), Arc::clone(&answers));
                tokio::spawn(async move { serve(stream, &heard, &*answers).await });
            }
        });
        Self { door, asked }
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

async fn serve(
    mut stream: TcpStream,
    heard: &Asked,
    answers: &(dyn Fn(&str) -> Option<String> + Send + Sync),
) {
    let asked = whole(&mut stream).await;
    heard.lock().unwrap().push(asked.clone());
    match answers(&asked) {
        Some(answer) => drop(stream.write_all(answer.as_bytes()).await),
        None => std::future::pending().await,
    }
}

async fn whole(stream: &mut TcpStream) -> String {
    let mut read = Vec::new();
    let mut piece = [0; 4096];
    loop {
        let size = stream.read(&mut piece).await.unwrap();
        read.extend_from_slice(&piece[..size]);
        let text = String::from_utf8_lossy(&read).into_owned();
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let length = head
            .lines()
            .find_map(|line| {
                line.to_lowercase()
                    .strip_prefix("content-length: ")?
                    .parse()
                    .ok()
            })
            .unwrap_or(0);
        if size == 0 || body.len() >= length {
            return text;
        }
    }
}

pub fn answer(status: &str, body: &str) -> Option<String> {
    let length = body.len();
    Some(format!(
        "HTTP/1.1 {status}\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}"
    ))
}

pub fn says(text: &str) -> Option<String> {
    let body = serde_json::json!({ "message": { "role": "assistant", "content": text } });
    answer("200 OK", &body.to_string())
}
