use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_millis(400);
const HTTP: u16 = 80;
const HTTPS: u16 = 443;

pub(super) fn is_here(address: &str) -> bool {
    door_of(address).is_some_and(|(host, _)| is_near(&host))
}

pub(super) fn door_of(address: &str) -> Option<(String, u16)> {
    let (scheme, rest) = address.trim().split_once("://")?;
    let place = rest.split(['/', '?', '#']).next()?;
    let place = place.rsplit_once('@').map_or(place, |(_, place)| place);
    let usual = match scheme {
        "https" => HTTPS,
        _ => HTTP,
    };
    if let Some(host) = place.strip_prefix('[') {
        let (host, port) = host.split_once(']')?;
        let port = port
            .strip_prefix(':')
            .map_or(Some(usual), |port| port.parse().ok())?;
        return Some((host.to_owned(), port));
    }
    match place.rsplit_once(':') {
        Some((host, port)) => Some((host.to_owned(), port.parse().ok()?)),
        None => Some((place.to_owned(), usual)),
    }
    .filter(|(host, _)| !host.is_empty())
}

fn is_near(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1" | "0.0.0.0") || host.ends_with(".localhost")
}

pub(super) fn answers(address: &str) -> Option<bool> {
    let (host, port) = door_of(address).filter(|(host, _)| is_near(host))?;
    let doors = (host.as_str(), port).to_socket_addrs().ok()?;
    let mut doors = doors.peekable();
    doors.peek()?;
    Some(doors.any(|door| TcpStream::connect_timeout(&door, PATIENCE).is_ok()))
}
