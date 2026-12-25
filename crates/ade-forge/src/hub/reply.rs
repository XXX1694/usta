use chrono::{DateTime, TimeDelta, Utc};

use ade_core::lack::Lack;

const NOT_MODIFIED: u16 = 304;
const FORBIDDEN: u16 = 403;
const TOO_MANY: u16 = 429;
const ENDS: [&[u8]; 2] = [b"\r\n\r\n", b"\n\n"];

pub(super) struct Reply<'a> {
    pub(super) status: u16,
    headers: Vec<(String, &'a str)>,
    pub(super) body: &'a [u8],
}

fn end_of_the_head(said: &[u8]) -> Option<(usize, usize)> {
    let place = |end: &[u8]| {
        let at = said.windows(end.len()).position(|part| part == end);
        at.map(|at| (at, end.len()))
    };
    ENDS.into_iter().filter_map(place).min()
}

impl<'a> Reply<'a> {
    pub(super) fn of(said: &'a [u8]) -> Option<Self> {
        let (head, body) = match end_of_the_head(said) {
            Some((at, long)) => (&said[..at], &said[at + long..]),
            None => (said, &[][..]),
        };
        let mut lines = str::from_utf8(head).ok()?.lines();
        let first = lines.next()?;
        let status = first
            .strip_prefix("HTTP/")?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()?;
        let headers = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim()))
            .collect();
        Some(Self {
            status,
            headers,
            body,
        })
    }

    pub(super) fn is_the_same(&self) -> bool {
        self.status == NOT_MODIFIED
    }

    pub(super) fn header(&self, name: &str) -> Option<&'a str> {
        let found = self.headers.iter().find(|(known, _)| known == name);
        found.map(|(_, value)| *value)
    }

    pub(super) fn mark(&self) -> Option<String> {
        self.header("etag").map(str::to_owned)
    }

    pub(super) fn limit(&self, now: DateTime<Utc>) -> Option<Lack> {
        if !matches!(self.status, FORBIDDEN | TOO_MANY) {
            return None;
        }
        let after = self.header("retry-after");
        let is_spent = self.header("x-ratelimit-remaining") == Some("0");
        if after.is_none() && !is_spent && self.status != TOO_MANY {
            return None;
        }
        let after = after
            .and_then(|seconds| seconds.parse().ok())
            .and_then(TimeDelta::try_seconds)
            .and_then(|wait| now.checked_add_signed(wait));
        let resets = self
            .header("x-ratelimit-reset")
            .filter(|_| is_spent)
            .and_then(|at| at.parse().ok())
            .and_then(|at| DateTime::from_timestamp(at, 0));
        Some(Lack::Limited {
            until: after.or(resets),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noon() -> DateTime<Utc> {
        DateTime::from_timestamp(1_798_000_000, 0).unwrap()
    }

    #[test]
    fn a_reply_is_read_with_its_head_and_its_body() {
        let said = b"HTTP/2.0 200 OK\r\nEtag: \"36e7\"\r\nDate: Fri, 25 Dec 2026 09:53:11 GMT\r\n\r\n{\"a\":1}";
        let reply = Reply::of(said).unwrap();
        assert_eq!((reply.status, reply.body), (200, &b"{\"a\":1}"[..]));
        assert_eq!(reply.mark().as_deref(), Some("\"36e7\""));
        assert_eq!(reply.header("date"), Some("Fri, 25 Dec 2026 09:53:11 GMT"));
        assert!(!reply.is_the_same());
        assert!(
            Reply::of(b"HTTP/2.0 304 Not Modified\r\nEtag: W/\"1\"\r\n\r\n")
                .is_some_and(|it| it.is_the_same())
        );
        assert!(Reply::of(b"{\"a\":1}").is_none());
        assert!(Reply::of(b"").is_none());
    }

    #[test]
    fn a_limit_names_the_time_the_server_gave() {
        let limit = |said: &[u8]| Reply::of(said).unwrap().limit(noon());
        let spent = b"HTTP/2.0 403 Forbidden\r\nX-Ratelimit-Remaining: 0\r\nX-Ratelimit-Reset: 1798000600\r\n\r\n{}";
        let until = DateTime::from_timestamp(1_798_000_600, 0);
        assert_eq!(limit(spent), Some(Lack::Limited { until }));
        let asked = b"HTTP/2.0 429 Too Many Requests\r\nRetry-After: 60\r\n\r\n";
        let until = DateTime::from_timestamp(1_798_000_060, 0);
        assert_eq!(limit(asked), Some(Lack::Limited { until }));
        let wordless = b"HTTP/2.0 429 Too Many Requests\r\nRetry-After: soon\r\n\r\n";
        assert_eq!(limit(wordless), Some(Lack::Limited { until: None }));
        let refused = b"HTTP/2.0 403 Forbidden\r\nX-Ratelimit-Remaining: 4999\r\n\r\n";
        assert_eq!(limit(refused), None);
        assert_eq!(
            limit(b"HTTP/2.0 200 OK\r\nX-Ratelimit-Remaining: 0\r\n\r\n"),
            None
        );
    }
}
