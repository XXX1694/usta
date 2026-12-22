use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const PAGE: &str = include_str!("sample.html");
const FORM: &str = include_str!("form.html");

pub fn serve() -> u16 {
    let door = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = door.local_addr().unwrap().port();
    thread::spawn(move || {
        for visitor in door.incoming().filter_map(Result::ok) {
            thread::spawn(move || answer(&visitor));
        }
    });
    port
}

fn answer(mut visitor: &TcpStream) {
    let mut asked = String::new();
    let mut lines = BufReader::new(visitor);
    if lines.read_line(&mut asked).is_err() {
        return;
    }
    let mut line = String::new();
    while lines.read_line(&mut line).is_ok_and(|read| read > 2) {
        line.clear();
    }
    let wants_the_page = asked.starts_with("GET / ") || asked.starts_with("GET /?");
    let (status, body) = if wants_the_page {
        ("200 OK", PAGE)
    } else if asked.starts_with("GET /form") {
        ("200 OK", FORM)
    } else {
        ("404 Not Found", "")
    };
    let length = body.len();
    let _ = write!(
        visitor,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\n\
         Content-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    );
}
