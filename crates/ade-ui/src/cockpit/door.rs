use std::io;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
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
    Some(doors.any(|door| is_answered(TcpStream::connect_timeout(&door, PATIENCE))))
}

fn is_answered(knock: io::Result<TcpStream>) -> bool {
    knock.is_ok_and(|knock| !met_itself(&knock))
}

fn met_itself(knock: &TcpStream) -> bool {
    match (knock.local_addr(), knock.peer_addr()) {
        (Ok(own), Ok(far)) => is_one_place(own, far),
        _ => false,
    }
}

fn is_one_place(own: SocketAddr, far: SocketAddr) -> bool {
    (own.ip(), own.port()) == (far.ip(), far.port())
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use tokio::net::TcpSocket;
    use tokio::runtime::Builder;

    use super::*;

    const FAMILIES: [&str; 2] = ["127.0.0.1:0", "[::1]:0"];

    fn knocks_at_its_own_port(family: &str) -> io::Result<TcpStream> {
        let anywhere: SocketAddr = family.parse().map_err(io::Error::other)?;
        let waits = Builder::new_current_thread().enable_io().build()?;
        waits.block_on(async {
            let socket = match anywhere {
                SocketAddr::V4(_) => TcpSocket::new_v4(),
                SocketAddr::V6(_) => TcpSocket::new_v6(),
            }?;
            socket.bind(anywhere)?;
            let own = socket.local_addr()?;
            socket.connect(own).await?.into_std()
        })
    }

    #[test]
    fn a_knock_that_meets_itself_is_nobody_answering() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let guest = TcpStream::connect(server.local_addr().unwrap());
        assert!(is_answered(guest), "a server is somebody");
        let alone = FAMILIES.into_iter().map(knocks_at_its_own_port);
        let alone: Vec<TcpStream> = alone.filter_map(Result::ok).collect();
        assert!(
            !alone.is_empty() || !cfg!(target_os = "linux"),
            "Linux lets a port knock at itself"
        );
        for knock in alone {
            assert!(!is_answered(Ok(knock)), "it only found itself");
        }
    }

    #[test]
    fn one_place_is_the_same_address_and_the_same_port() {
        let at = |place: &str| place.parse::<SocketAddr>().unwrap();
        assert!(is_one_place(at("127.0.0.1:5173"), at("127.0.0.1:5173")));
        assert!(is_one_place(at("[::1]:5173"), at("[::1]:5173")));
        assert!(!is_one_place(at("127.0.0.1:5173"), at("127.0.0.1:5174")));
        assert!(!is_one_place(at("127.0.0.1:5173"), at("[::1]:5173")));
    }
}
