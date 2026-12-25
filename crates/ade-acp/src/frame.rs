use std::io;

use tokio::io::{AsyncBufReadExt as _, AsyncRead, BufReader};

const LONGEST: usize = 16 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Line {
    Whole(Vec<u8>),
    TooLong,
}

pub(crate) struct Lines<R> {
    reads: BufReader<R>,
    longest: usize,
}

fn room_for(held: usize, needed: usize, longest: usize) -> usize {
    match held >= needed {
        true => held,
        false => needed.max(held * 2).min(longest),
    }
}

impl<R: AsyncRead + Unpin> Lines<R> {
    pub(crate) fn of(reads: R) -> Self {
        Self::up_to(LONGEST, reads)
    }

    fn up_to(longest: usize, reads: R) -> Self {
        Self {
            reads: BufReader::new(reads),
            longest,
        }
    }

    pub(crate) async fn next(&mut self) -> io::Result<Option<Line>> {
        let mut line = Vec::new();
        let mut is_too_long = false;
        loop {
            let part = self.reads.fill_buf().await?;
            let end = part.iter().position(|byte| *byte == b'\n');
            let taken = end.unwrap_or(part.len());
            let is_over = part.is_empty();
            is_too_long |= line.len() + taken > self.longest;
            if is_too_long {
                line = Vec::new();
            } else {
                let room = room_for(line.capacity(), line.len() + taken, self.longest);
                line.reserve_exact(room - line.len());
                line.extend_from_slice(&part[..taken]);
            }
            self.reads.consume(taken + usize::from(end.is_some()));
            if is_over && line.is_empty() && !is_too_long {
                return Ok(None);
            }
            if is_over || end.is_some() {
                return Ok(Some(match is_too_long {
                    true => Line::TooLong,
                    false => Line::Whole(line),
                }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn read(said: &'static [u8]) -> Vec<Line> {
        let mut lines = Lines::up_to(5, said);
        let mut all = Vec::new();
        while let Some(line) = lines.next().await.unwrap() {
            all.push(line);
        }
        all
    }

    fn whole(line: &str) -> Line {
        Line::Whole(line.as_bytes().to_vec())
    }

    #[test]
    fn a_line_never_takes_more_room_than_the_longest_one() {
        let (mut held, mut most) = (0, 0);
        for needed in (1..=LONGEST).step_by(8 * 1024) {
            let room = room_for(held, needed, LONGEST);
            assert!(room >= needed);
            if room != held {
                most = most.max(held + room);
            }
            held = room;
        }
        assert_eq!(held, LONGEST);
        assert!(most <= 32 * 1024 * 1024, "{most} while a line moves");
    }

    #[tokio::test]
    async fn a_flood_without_an_end_is_not_kept() {
        use tokio::io::AsyncReadExt as _;
        let flood = tokio::io::repeat(b'x').take(4 * LONGEST as u64);
        let mut lines = Lines::of(flood.chain(&b"\nafter\n"[..]));
        assert_eq!(lines.next().await.unwrap(), Some(Line::TooLong));
        assert_eq!(lines.next().await.unwrap(), Some(whole("after")));
    }

    #[tokio::test]
    async fn a_line_that_is_too_long_is_skipped_and_the_next_one_is_read() {
        let lines = read(b"one\n\n1234567890\ntwo\nlast").await;
        let wanted = [
            whole("one"),
            whole(""),
            Line::TooLong,
            whole("two"),
            whole("last"),
        ];
        assert_eq!(lines, wanted);
        assert_eq!(read(b"1234567890").await, [Line::TooLong]);
        assert_eq!(read(b"").await, []);
    }
}
