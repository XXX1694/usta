const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
const UNITS: [&str; 5] = ["ms", "µs", "us", "ns", "s"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub status: u16,
    pub took: Option<String>,
}

pub fn requests(text: &str) -> Vec<Request> {
    text.lines().filter_map(request).collect()
}

fn request(line: &str) -> Option<Request> {
    let words: Vec<&str> = line
        .split(|symbol: char| symbol.is_whitespace() || symbol == '|')
        .filter(|word| !word.is_empty())
        .collect();
    let at = words
        .iter()
        .position(|word| METHODS.contains(&bare(word)))?;
    let path = bare(words.get(at + 1)?);
    if !path.starts_with('/') {
        return None;
    }
    let (before, after) = (&words[..at], &words[at + 2..]);
    let status = after
        .iter()
        .find_map(|word| status(word))
        .or_else(|| before.iter().rev().find_map(|word| status(word)))?;
    let took = after
        .iter()
        .chain(before)
        .find(|word| is_duration(word))
        .map(|word| bare(word).trim_end_matches([',', ')']).to_owned());
    Some(Request {
        method: bare(words[at]).to_owned(),
        path: path.to_owned(),
        status,
        took,
    })
}

fn bare(word: &str) -> &str {
    let word = word.trim_matches(|symbol| matches!(symbol, '"' | '\'' | '[' | ']'));
    match word.split_once('=') {
        Some((key, value)) if is_key(key) => value.trim_matches('"'),
        _ => word,
    }
}

fn is_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|symbol| symbol.is_ascii_alphabetic() || symbol == '_')
}

fn status(word: &str) -> Option<u16> {
    let digits = bare(word).trim_end_matches([',', ':']);
    if digits.len() != 3 {
        return None;
    }
    digits.parse().ok().filter(|code| (100..600).contains(code))
}

fn is_duration(word: &str) -> bool {
    let word = bare(word).trim_end_matches([',', ')']);
    UNITS.iter().any(|unit| {
        word.strip_suffix(unit).is_some_and(|number| {
            !number.is_empty()
                && number.starts_with(|symbol: char| symbol.is_ascii_digit())
                && number
                    .chars()
                    .all(|symbol| symbol.is_ascii_digit() || symbol == '.')
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(line: &str) -> (String, String, u16, Option<String>) {
        let found = requests(line);
        assert_eq!(found.len(), 1, "{line}");
        let request = found.into_iter().next().unwrap();
        (request.method, request.path, request.status, request.took)
    }

    #[test]
    fn common_server_logs_are_read_as_requests() {
        assert_eq!(
            one(r#"127.0.0.1 - - [20/Dec/2026:10:00:00 +0000] "GET /api/users HTTP/1.1" 200 512"#),
            ("GET".into(), "/api/users".into(), 200, None)
        );
        assert_eq!(
            one(" GET /dashboard 200 in 43ms"),
            ("GET".into(), "/dashboard".into(), 200, Some("43ms".into()))
        );
        assert_eq!(
            one(
                r#"[GIN] 2026/12/20 - 10:00:00 | 404 |     1.2ms |       ::1 | DELETE   "/items/7""#
            ),
            (
                "DELETE".into(),
                "/items/7".into(),
                404,
                Some("1.2ms".into())
            )
        );
        assert_eq!(
            one(r#"INFO:     127.0.0.1:53124 - "POST /login HTTP/1.1" 401 Unauthorized"#),
            ("POST".into(), "/login".into(), 401, None)
        );
        assert_eq!(
            one("2026-12-20T10:00:00Z INFO request method=PUT /v1/cart 500 0.004s"),
            ("PUT".into(), "/v1/cart".into(), 500, Some("0.004s".into()))
        );
        assert_eq!(
            one("level=info method=GET path=/search?q=a=b status=204 duration=3ms"),
            (
                "GET".into(),
                "/search?q=a=b".into(),
                204,
                Some("3ms".into())
            )
        );
    }

    #[test]
    fn other_lines_are_left_out() {
        let noise = [
            "Compiling harbor v0.1.0",
            "GET ready on port 3000",
            r#"Started GET "/posts" for ::1"#,
            "Completed 200 OK in 12ms",
            "listening on http://localhost:3000",
            "POST /upload 99999",
        ];
        assert_eq!(requests(&noise.join("\n")), Vec::new());
    }

    #[test]
    fn requests_keep_their_order() {
        let log = "GET /a 200 in 3ms\nnoise\nPOST /b 201 in 9ms\n";
        let paths: Vec<String> = requests(log).into_iter().map(|found| found.path).collect();
        assert_eq!(paths, ["/a", "/b"]);
    }
}
