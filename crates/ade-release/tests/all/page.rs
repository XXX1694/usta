use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ade_release::Web;

#[derive(Clone, Default)]
pub struct Serves {
    pub bytes: Vec<u8>,
    pub stops_after: Option<usize>,
    pub waits: Option<Duration>,
    pub answers: Option<&'static str>,
    pub knows_no_ranges: bool,
    pub refuses_the_rest: bool,
}

pub struct Page {
    pub web: Web,
    serves: Arc<Mutex<Serves>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Page {
    pub fn with(serves: Serves) -> Self {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let home = format!("http://{}/", door.local_addr().unwrap());
        let serves = Arc::new(Mutex::new(serves));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (kept, heard) = (Arc::clone(&serves), Arc::clone(&asked));
        thread::spawn(move || {
            for guest in door.incoming().flatten() {
                let serves = kept.lock().unwrap().clone();
                let heard = Arc::clone(&heard);
                thread::spawn(move || answer(guest, &serves, &heard));
            }
        });
        Self {
            web: Web {
                home,
                speaks: "=http",
            },
            serves,
            asked,
        }
    }

    pub fn changes(&self, change: impl FnOnce(&mut Serves)) {
        change(&mut self.serves.lock().unwrap());
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

fn answer(mut guest: TcpStream, serves: &Serves, heard: &Mutex<Vec<String>>) {
    let mut lines = BufReader::new(guest.try_clone().unwrap()).lines();
    let first = lines.next().unwrap().unwrap();
    let rest = lines.map_while(Result::ok).take_while(|it| !it.is_empty());
    let range = rest
        .filter_map(|line| {
            line.to_lowercase()
                .strip_prefix("range: bytes=")
                .map(str::to_owned)
        })
        .last();
    let from = range
        .as_ref()
        .and_then(|it| it.trim_end_matches('-').parse::<usize>().ok());
    let told = format!("{first} {}", range.unwrap_or_default());
    heard.lock().unwrap().push(told.trim().to_owned());
    let has_no_rest = from.filter(|_| serves.refuses_the_rest);
    let has_no_rest = has_no_rest.map(|_| "416 Range Not Satisfiable");
    if let Some(status) = serves.answers.or(has_no_rest) {
        write!(
            guest,
            "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )
        .ok();
        return;
    }
    let from = from.filter(|_| !serves.knows_no_ranges).unwrap_or(0);
    let whole = serves.bytes.len();
    let body = &serves.bytes[from..];
    let status = match from {
        0 => "200 OK".to_owned(),
        from => format!(
            "206 Partial Content\r\nContent-Range: bytes {from}-{}/{whole}",
            whole - 1
        ),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    guest.write_all(head.as_bytes()).ok();
    let ends = serves.stops_after.unwrap_or(whole).saturating_sub(from);
    for piece in body[..ends.min(body.len())].chunks(64 * 1024) {
        if guest.write_all(piece).is_err() {
            return;
        }
        if let Some(waits) = serves.waits {
            thread::sleep(waits);
        }
    }
}
