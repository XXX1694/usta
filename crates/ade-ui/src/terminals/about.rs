use std::path::PathBuf;

use ade_core::AgentKind;
use ade_terminal::Command;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Launch;
use super::agents::Origin;
use super::preset::Preset;
use super::run::{PUSH_TAB, RUN_TAB, SETUP_TAB};

const LINES: [&str; 3] = [RUN_TAB, SETUP_TAB, PUSH_TAB];

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", content = "of", rename_all = "snake_case")]
enum From {
    Agent(AgentKind, Option<String>),
    Preset(Preset),
    Line(String),
}

#[derive(Serialize, Deserialize)]
struct About {
    from: From,
    program: String,
    args: Vec<String>,
    directory: PathBuf,
}

pub(super) fn told(launch: &Launch) -> Value {
    let from = match &launch.origin {
        Origin::Agent { kind, resumed } => From::Agent(*kind, resumed.clone()),
        Origin::Preset(preset) => From::Preset(*preset),
        Origin::Line(name) => From::Line((*name).to_owned()),
    };
    let about = About {
        from,
        program: launch.command.program.clone(),
        args: launch.command.args.clone(),
        directory: launch.directory.clone(),
    };
    serde_json::to_value(about).unwrap_or_default()
}

pub(super) fn read(about: Value) -> Option<Launch> {
    let About {
        from,
        program,
        args,
        directory,
    } = serde_json::from_value(about).ok()?;
    let origin = match from {
        From::Agent(kind, resumed) => Origin::Agent { kind, resumed },
        From::Preset(preset) => Origin::Preset(preset),
        From::Line(name) => Origin::Line(LINES.into_iter().find(|line| *line == name)?),
    };
    Some(Launch {
        origin,
        command: Command { program, args },
        directory,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_is_the_same_after_it_was_told() {
        let origins = [
            Origin::Agent {
                kind: AgentKind::Claude,
                resumed: Some("conversation".to_owned()),
            },
            Origin::Preset(Preset::Shell),
            Origin::Line(RUN_TAB),
            Origin::Line(SETUP_TAB),
            Origin::Line(PUSH_TAB),
        ];
        for origin in origins {
            let launch = Launch {
                origin,
                command: Command::new("/bin/sh", ["-c", "make run"]),
                directory: PathBuf::from("/work/shop"),
            };
            let read = read(told(&launch)).unwrap();
            assert_eq!(read.origin, launch.origin);
            assert_eq!(read.command, launch.command);
            assert_eq!(read.directory, launch.directory);
        }
        assert!(read(Value::Null).is_none());
    }
}
