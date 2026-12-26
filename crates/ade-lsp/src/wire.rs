use std::io::{self, BufRead, ErrorKind, Write};

const MOST: usize = 64 * 1024 * 1024;
const LENGTH: &str = "content-length:";

fn length_in(line: &str) -> Option<usize> {
    let line = line.to_ascii_lowercase();
    let at = line.rfind(LENGTH)?;
    line[at + LENGTH.len()..].trim().parse().ok()
}

pub(crate) fn read(from: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut length = None;
    let mut line = Vec::new();
    loop {
        line.clear();
        if from.read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        let told = String::from_utf8_lossy(&line);
        let told = told.trim_end();
        length = length_in(told).or(length);
        if let (true, Some(length)) = (told.is_empty(), length) {
            if length > MOST {
                return Err(ErrorKind::InvalidData.into());
            }
            let mut body = vec![0; length];
            from.read_exact(&mut body)?;
            return Ok(Some(body));
        }
    }
}

pub(crate) fn write(into: &mut impl Write, body: &[u8]) -> io::Result<()> {
    write!(into, "Content-Length: {}\r\n\r\n", body.len())?;
    into.write_all(body)?;
    into.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_follow_each_other_and_noise_between_them_is_passed_over() {
        let mut wire = Vec::new();
        write(&mut wire, b"{\"a\":1}").unwrap();
        wire.extend_from_slice(b"Welcome to your shell\n\nrunning: Content-Length: 4\r\n");
        wire.extend_from_slice(b"Content-Type: utf-8\r\n\r\nnull");
        write(&mut wire, "\"\u{446}\u{435}\u{43d}\u{430}\"".as_bytes()).unwrap();
        let mut from = wire.as_slice();
        let mut heard = Vec::new();
        while let Some(body) = read(&mut from).unwrap() {
            heard.push(String::from_utf8(body).unwrap());
        }
        assert_eq!(
            heard,
            ["{\"a\":1}", "null", "\"\u{446}\u{435}\u{43d}\u{430}\""]
        );
    }

    #[test]
    fn a_message_without_an_end_and_one_without_measure_are_errors() {
        let mut cut = b"Content-Length: 10\r\n\r\nabc".as_slice();
        assert_eq!(read(&mut cut).unwrap_err().kind(), ErrorKind::UnexpectedEof);
        let mut vast = b"Content-Length: 99999999999\r\n\r\n".as_slice();
        assert_eq!(read(&mut vast).unwrap_err().kind(), ErrorKind::InvalidData);
    }
}
