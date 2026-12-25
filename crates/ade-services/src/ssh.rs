mod files;
mod pattern;
mod words;

use std::path::{Path, PathBuf};

use files::{Block, Reader};
use pattern::Holds;

const FOLDER: &str = ".ssh";
const FILE: &str = "config";
const NAME_OF_ITSELF: &str = "%h";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub name: String,
    pub user: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub depends_on_conditions: bool,
    pub file: PathBuf,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Servers {
    pub servers: Vec<Server>,
    pub unread: usize,
}

impl Server {
    pub fn place(&self) -> String {
        let host = self.host.as_deref().unwrap_or(&self.name);
        let user = self.user.as_ref().map(|user| format!("{user}@"));
        let port = self.port.map(|port| format!(":{port}"));
        [
            user.unwrap_or_default(),
            host.to_owned(),
            port.unwrap_or_default(),
        ]
        .concat()
    }

    pub fn line(&self) -> String {
        format!("ssh -- '{}'", self.name.replace('\'', r"'\''"))
    }
}

impl Servers {
    pub fn of(home: &Path) -> Self {
        Self::written_in(&home.join(FOLDER).join(FILE), home, |name| {
            std::env::var(name).ok()
        })
    }

    pub fn written_in(
        config: &Path,
        home: &Path,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Self {
        if !config.exists() {
            return Self::default();
        }
        let mut reader = Reader::new(home.join(FOLDER), home.to_owned(), &variable);
        reader.read(config, &[]);
        let mut servers: Vec<Server> = Vec::new();
        for block in &reader.blocks {
            for name in &block.declares {
                let is_known = servers.iter().any(|known| known.name == *name);
                if !is_known && block.holds_for(name) != Holds::No {
                    servers.push(server(name, block, &reader.blocks));
                }
            }
        }
        Self {
            servers,
            unread: reader.unread,
        }
    }
}

fn server(name: &str, declared: &Block, blocks: &[Block]) -> Server {
    let mut server = Server {
        name: name.to_owned(),
        user: None,
        host: None,
        port: None,
        depends_on_conditions: false,
        file: declared.file.clone(),
    };
    for block in blocks {
        match block.holds_for(name) {
            Holds::No => continue,
            Holds::Perhaps => {
                server.depends_on_conditions = true;
                continue;
            }
            Holds::Yes => {}
        }
        for (key, value) in &block.settings {
            match key.as_str() {
                "hostname" if server.host.is_none() => {
                    server.host = Some(value.replace(NAME_OF_ITSELF, name));
                }
                "user" if server.user.is_none() => server.user = Some(value.clone()),
                "port" if server.port.is_none() => server.port = value.parse().ok(),
                _ => {}
            }
        }
    }
    server
}
