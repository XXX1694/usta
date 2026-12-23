const SCHEMES: [&str; 2] = ["http://", "https://"];
const HERE: [&str; 5] = ["localhost", "127.0.0.1", "0.0.0.0", "[::1]", "[::]"];
const TELLS: [&str; 7] = [
    "local",
    "ready",
    "listening",
    "running",
    "serving",
    "started",
    "available",
];

pub fn served_at(printed: &str) -> Option<String> {
    let mut found = printed
        .lines()
        .filter_map(|line| Some((line, address_in(line)?)))
        .peekable();
    let first = found.peek().map(|(_, address)| address.clone());
    let told = found.find(|(line, _)| {
        let before = line.split("://").next().unwrap_or_default().to_lowercase();
        TELLS.iter().any(|word| before.contains(word))
    });
    told.map(|(_, address)| address).or(first)
}

fn address_in(line: &str) -> Option<String> {
    line.split(|letter: char| {
        letter.is_whitespace() || matches!(letter, '"' | '\'' | '(' | ')' | '<' | '>')
    })
    .find_map(address)
}

fn address(word: &str) -> Option<String> {
    let scheme = SCHEMES
        .into_iter()
        .find(|scheme| word.starts_with(scheme))?;
    let place = word[scheme.len()..].split(['/', '?', '#']).next()?;
    let (host, port) = place.rsplit_once(':')?;
    let port = port.trim_end_matches(['.', ',', ';']);
    let port: u16 = port.parse().ok()?;
    HERE.contains(&host)
        .then(|| format!("{scheme}localhost:{port}"))
}

pub fn moved_to(planned: Option<&str>, served: &str) -> String {
    let path = planned
        .and_then(|planned| planned.split_once("://"))
        .and_then(|(_, rest)| rest.find('/').map(|at| &rest[at..]))
        .unwrap_or_default();
    format!("{served}{path}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_says_where_it_is() {
        for (printed, at) in [
            (
                "Port 5173 is in use, trying another one...\n\n  VITE v7.0.0  ready in 212 ms\n\n  ➜  Local:   http://localhost:5174/\n  ➜  Network: http://192.168.1.4:5174/",
                Some("http://localhost:5174"),
            ),
            (
                "  ▲ Next.js 15.1\n  - Local:        http://localhost:3001\n",
                Some("http://localhost:3001"),
            ),
            (
                "Starting development server at http://127.0.0.1:8000/\nQuit with CONTROL-C.",
                Some("http://localhost:8000"),
            ),
            (
                "api is http://localhost:4000/v1\nListening on http://0.0.0.0:8080.",
                Some("http://localhost:8080"),
            ),
            (
                "open \"https://localhost:8443\"",
                Some("https://localhost:8443"),
            ),
            ("see https://vite.dev/config", None),
            ("proxy to http://10.0.0.2:9000", None),
            ("", None),
        ] {
            assert_eq!(served_at(printed).as_deref(), at, "{printed}");
        }
    }

    #[test]
    fn the_page_of_the_project_is_kept_on_another_port() {
        let served = "http://localhost:5174";
        let planned = |address: &str| moved_to(Some(address), served);
        assert_eq!(
            planned("http://localhost:5173/shop?a=1"),
            "http://localhost:5174/shop?a=1"
        );
        assert_eq!(planned("http://localhost:5173"), served);
        assert_eq!(moved_to(None, served), served);
    }
}
