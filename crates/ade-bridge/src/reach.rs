use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

const API: (&str, u16) = ("api.anthropic.com", 443);
const PATIENCE: Duration = Duration::from_secs(3);

pub fn reaches_claude() -> bool {
    API.to_socket_addrs().is_ok_and(|mut found| {
        found.any(|address| TcpStream::connect_timeout(&address, PATIENCE).is_ok())
    })
}
