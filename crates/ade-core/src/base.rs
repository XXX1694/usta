use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    Postgres,
    Mysql,
}

impl Engine {
    pub fn label(self) -> &'static str {
        match self {
            Engine::Postgres => "Postgres",
            Engine::Mysql => "MySQL",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Base {
    File {
        path: String,
    },
    Server {
        engine: Engine,
        service: String,
        name: String,
        variables: Vec<String>,
    },
}

impl Base {
    pub fn name(&self) -> &str {
        match self {
            Base::File { path } => path,
            Base::Server { name, .. } => name,
        }
    }
}
