const SCHEMES: [&str; 2] = ["http://", "https://"];
const HERE: [&str; 5] = ["localhost", "127.0.0.1", "0.0.0.0", "[::1]", "[::]"];
const NEAR: &str = ".localhost";
const TELLS: [&str; 7] = [
    "local",
    "ready",
    "listening",
    "running",
    "serving",
    "started",
    "available",
];

fn served_at(printed: &str) -> Option<String> {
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
    words(line).find_map(address)
}

fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|letter: char| {
        letter.is_whitespace() || matches!(letter, '"' | '\'' | '(' | ')' | '<' | '>')
    })
}

fn address(word: &str) -> Option<String> {
    let place = Place::of(word).filter(Place::is_here)?;
    let (scheme, port) = (place.scheme, place.port?);
    Some(format!("{scheme}localhost:{port}"))
}

struct Place<'a> {
    scheme: &'static str,
    host: &'a str,
    port: Option<u16>,
    path: &'a str,
}

impl<'a> Place<'a> {
    fn of(address: &'a str) -> Option<Self> {
        let scheme = SCHEMES
            .into_iter()
            .find(|scheme| address.starts_with(scheme))?;
        let rest = &address[scheme.len()..];
        let ends = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (door, path) = rest.split_at(ends);
        let bare = |host| Self {
            scheme,
            host,
            port: None,
            path,
        };
        if door.ends_with(']') {
            return Some(bare(door));
        }
        let Some((host, port)) = door.rsplit_once(':') else {
            return Some(bare(door));
        };
        let port = port.trim_end_matches(['.', ',', ';']).parse().ok()?;
        Some(Self {
            port: Some(port),
            ..bare(host)
        })
    }

    fn is_here(&self) -> bool {
        HERE.contains(&self.host)
    }

    fn door(&self) -> u16 {
        self.port.unwrap_or(match self.scheme {
            "https://" => 443,
            _ => 80,
        })
    }
}

pub fn on_port(address: &str, port: u16) -> Option<String> {
    let place = Place::of(address.trim())?;
    let is_near = place.is_here() || place.host.ends_with(NEAR);
    let Place {
        scheme, host, path, ..
    } = place;
    is_near.then(|| format!("{scheme}{host}:{port}{path}"))
}

pub fn where_it_stands(planned: Option<&str>, printed: &str) -> Option<String> {
    let Some((planned, place)) = planned.and_then(|planned| Some((planned, Place::of(planned)?)))
    else {
        return served_at(printed);
    };
    let is_near = |other: &Place<'_>| {
        other.is_here() || other.host.ends_with(NEAR) || other.host == place.host
    };
    let mut told = printed.lines().flat_map(words).filter_map(Place::of);
    if told.any(|other| is_near(&other) && other.port == Some(place.door())) {
        return Some(planned.to_owned());
    }
    let served = served_at(printed)?;
    let Place {
        scheme, host, path, ..
    } = place;
    Some(match (place.is_here(), place.port) {
        (true, _) => format!("{served}{path}"),
        (false, None) => planned.to_owned(),
        (false, Some(_)) => {
            let door = Place::of(&served)?.door();
            format!("{scheme}{host}:{door}{path}")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_planned_address_stays_while_somebody_serves_it() {
        let two = "docs: Local: http://localhost:3001\nweb: Local: http://localhost:3000";
        let api = "[api] listening on http://localhost:4000\n[web] Local: http://localhost:5173/";
        let one = "Local: http://localhost:3000";
        for (planned, printed, at) in [
            ("http://localhost:3000", two, "http://localhost:3000"),
            ("http://127.0.0.1:3000/a", two, "http://127.0.0.1:3000/a"),
            (
                "http://localhost:5173/shop",
                api,
                "http://localhost:5173/shop",
            ),
            (
                "http://localhost:5174/shop",
                api,
                "http://localhost:4000/shop",
            ),
            (
                "http://acme.localhost:3000",
                one,
                "http://acme.localhost:3000",
            ),
            (
                "http://acme.localhost:3009/a?b=1",
                one,
                "http://acme.localhost:3000/a?b=1",
            ),
            ("https://shop.localhost", one, "https://shop.localhost"),
            ("https://shop.localhost/a", one, "https://shop.localhost/a"),
            (
                "http://acme.localhost:3000",
                "Local: http://acme.localhost:3000\nInspector: http://localhost:9229",
                "http://acme.localhost:3000",
            ),
            ("http://localhost:80", one, "http://localhost:3000"),
        ] {
            let stands = where_it_stands(Some(planned), printed);
            assert_eq!(stands.as_deref(), Some(at), "{planned}");
        }
        assert_eq!(where_it_stands(None, one).as_deref(), Some(&one[7..]));
        assert_eq!(where_it_stands(Some("http://localhost:1"), "wait"), None);
    }

    #[test]
    fn a_page_of_a_copy_stands_on_its_own_port() {
        for (planned, at) in [
            ("http://localhost:5173", Some("http://localhost:42010")),
            (
                "http://localhost:5173/a?b=1",
                Some("http://localhost:42010/a?b=1"),
            ),
            ("http://localhost/shop", Some("http://localhost:42010/shop")),
            (
                "https://acme.localhost:3000",
                Some("https://acme.localhost:42010"),
            ),
            ("http://[::1]:3000/", Some("http://[::1]:42010/")),
            ("https://shop.example.com", None),
            ("file:///etc/passwd", None),
        ] {
            assert_eq!(on_port(planned, 42_010).as_deref(), at, "{planned}");
        }
    }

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
        let planned = |address: &str| where_it_stands(Some(address), served).unwrap();
        assert_eq!(
            planned("http://localhost:5173/shop?a=1"),
            "http://localhost:5174/shop?a=1"
        );
        assert_eq!(planned("http://localhost:5173"), served);
        assert_eq!(where_it_stands(None, served).as_deref(), Some(served));
    }
}
