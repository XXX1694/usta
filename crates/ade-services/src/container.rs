use std::path::PathBuf;

use serde::Deserialize;

use crate::condition::Condition;
use crate::port::{Port, ports_in};

pub(crate) const FORM: &str = concat!(
    r#"{"id":{{json .ID}},"name":{{json .Names}},"state":{{json .State}},"#,
    r#""status":{{json .Status}},"ports":{{json .Ports}},"#,
    r#""project":{{json (.Label "com.docker.compose.project")}},"#,
    r#""service":{{json (.Label "com.docker.compose.service")}},"#,
    r#""dir":{{json (.Label "com.docker.compose.project.working_dir")}},"#,
    r#""print":{{json (.Label "com.docker.compose.config-hash")}},"#,
    r#""once":{{json (.Label "com.docker.compose.oneoff")}}}"#,
);
const ONCE: &str = "True";

#[derive(Deserialize)]
struct Told {
    id: String,
    name: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    ports: String,
    #[serde(default)]
    project: String,
    #[serde(default)]
    service: String,
    #[serde(default)]
    dir: String,
    #[serde(default)]
    print: String,
    #[serde(default)]
    once: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub condition: Condition,
    pub ports: Vec<Port>,
    pub project: Option<String>,
    pub service: Option<String>,
    pub dir: Option<PathBuf>,
    pub print: Option<String>,
    pub runs_once: bool,
}

impl From<Told> for Container {
    fn from(told: Told) -> Self {
        let some = |text: String| (!text.is_empty()).then_some(text);
        Self {
            condition: Condition::of(&told.state, &told.status),
            ports: ports_in(&told.ports),
            id: told.id,
            name: told.name,
            project: some(told.project),
            service: some(told.service),
            dir: some(told.dir).map(PathBuf::from),
            print: some(told.print),
            runs_once: told.once == ONCE,
        }
    }
}

pub(crate) fn containers_in(printed: &str) -> Vec<Container> {
    let lines = printed.lines().filter(|line| !line.trim().is_empty());
    lines
        .filter_map(|line| match serde_json::from_str::<Told>(line) {
            Ok(told) => Some(Container::from(told)),
            Err(error) => {
                tracing::warn!(%error, "docker told of a container in a new form");
                None
            }
        })
        .collect()
}
