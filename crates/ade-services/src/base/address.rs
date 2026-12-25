use std::fmt;

use ade_core::Engine;

const OF_JAVA: &str = "jdbc:";
const HERE: [&str; 4] = ["localhost", "127.0.0.1", "[::1]", "0.0.0.0"];
const SOCKET: &str = "host=";

#[derive(Clone, PartialEq, Eq)]
pub struct Address {
    before: String,
    after: String,
    pub engine: Engine,
    pub user: Option<String>,
    pub port: u16,
    pub is_here: bool,
    pub name: String,
}

impl fmt::Debug for Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct(stringify!(Address))
            .field("engine", &self.engine)
            .field("port", &self.port)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

fn engine_of(scheme: &str) -> Option<Engine> {
    let scheme = scheme.split('+').next().unwrap_or(scheme);
    match scheme.to_ascii_lowercase().as_str() {
        "postgres" | "postgresql" | "postgis" | "pgsql" => Some(Engine::Postgres),
        "mysql" | "mysql2" | "mariadb" => Some(Engine::Mysql),
        _ => None,
    }
}

fn usual_port(engine: Engine) -> u16 {
    match engine {
        Engine::Postgres => 5432,
        Engine::Mysql => 3306,
    }
}

pub(crate) fn is_a_plain_name(name: &str) -> bool {
    let is_plain = |sign: char| sign.is_ascii_alphanumeric() || matches!(sign, '_' | '-');
    !name.is_empty() && !name.starts_with('-') && name.chars().all(is_plain)
}

impl Address {
    pub fn read(value: &str) -> Option<Self> {
        let bare = value.strip_prefix(OF_JAVA).unwrap_or(value);
        let (scheme, rest) = bare.split_once("://")?;
        let engine = engine_of(scheme)?;
        let (place, path) = rest.split_once('/')?;
        let ends = path.find(['?', '#']).unwrap_or(path.len());
        let (name, after) = path.split_at(ends);
        if !is_a_plain_name(name) || after.contains(SOCKET) {
            return None;
        }
        let (user, door) = match place.rsplit_once('@') {
            Some((who, door)) => (who.split(':').next(), door),
            None => (None, place),
        };
        let is_a_port = |port: &str| !port.is_empty() && port.chars().all(|it| it.is_ascii_digit());
        let (host, port) = match door.rsplit_once(':') {
            Some((host, port)) if is_a_port(port) => (host, port.parse().ok()?),
            _ => (door, usual_port(engine)),
        };
        let before = value.len() - path.len();
        Some(Self {
            before: value[..before].to_owned(),
            after: after.to_owned(),
            engine,
            user: user.filter(|user| is_a_plain_name(user)).map(str::to_owned),
            port,
            is_here: HERE.contains(&host.to_ascii_lowercase().as_str()),
            name: name.to_owned(),
        })
    }

    pub fn named(&self, name: &str) -> String {
        format!("{}{name}{}", self.before, self.after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_and_only_its_name_changes() {
        for (written, engine, port, copied) in [
            (
                "postgres://app:s3cret@localhost:5433/harbor_dev?sslmode=disable",
                Engine::Postgres,
                5433,
                "postgres://app:s3cret@localhost:5433/own?sslmode=disable",
            ),
            (
                "postgresql+asyncpg://app@127.0.0.1/harbor_dev",
                Engine::Postgres,
                5432,
                "postgresql+asyncpg://app@127.0.0.1/own",
            ),
            (
                "mysql://root:p%40ss:word@[::1]:3307/harbor_dev#x",
                Engine::Mysql,
                3307,
                "mysql://root:p%40ss:word@[::1]:3307/own#x",
            ),
            (
                "jdbc:postgresql://localhost:5432/harbor_dev?user=app",
                Engine::Postgres,
                5432,
                "jdbc:postgresql://localhost:5432/own?user=app",
            ),
        ] {
            let address = Address::read(written).unwrap();
            assert_eq!((address.engine, address.port), (engine, port), "{written}");
            assert_eq!(address.name, "harbor_dev");
            assert!(address.is_here);
            assert_eq!(address.named("own"), copied);
        }
    }

    #[test]
    fn what_is_not_surely_an_address_is_no_address() {
        for written in [
            "harbor_dev",
            "redis://localhost:6379/0",
            "postgres://localhost:5432",
            "postgres://localhost:5432/",
            "postgres://localhost/harbor;drop",
            "postgres://app@/harbor?host=/tmp",
            "postgres://localhost:5432/har%20bor",
            "file:./dev.db",
        ] {
            assert_eq!(Address::read(written), None, "{written}");
        }
        let far = Address::read("postgres://app@db.example.com/harbor").unwrap();
        assert!(!far.is_here);
    }

    #[test]
    fn a_password_is_never_shown() {
        let address = Address::read("postgres://app:s3cret@localhost/harbor").unwrap();
        let shown = format!("{address:?}");
        assert!(!shown.contains("s3cret"), "{shown}");
        assert_eq!(address.user.as_deref(), Some("app"));
    }
}
