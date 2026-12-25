use std::env;

const FALLBACK_SHELL: &str = "/bin/sh";
const ENV_PROGRAM: &str = "/usr/bin/env";

const SESSION_VARIABLES: [&str; 17] = [
    "USTA_SESSION",
    ade_core::HELD_BY,
    "USTA_PORT",
    "USTA_PORTS",
    "CLAUDECODE",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_CHILD_NOTES_DIR",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_STARTER_READS_FOLDER_SETTINGS",
    "CLAUDE_CODE_SSE_PORT",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
}

impl Command {
    pub fn new(
        program: impl Into<String>,
        args: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
        }
    }

    pub fn login_shell(shell: impl Into<String>) -> Self {
        Self::new(shell, ["-l"])
    }

    pub fn in_login_shell(shell: impl Into<String>, line: impl Into<String>) -> Self {
        Self::new(
            shell,
            [
                "-l".to_owned(),
                "-i".to_owned(),
                "-c".to_owned(),
                line.into(),
            ],
        )
    }

    pub fn display(&self) -> String {
        std::iter::once(&self.program)
            .chain(&self.args)
            .map(|part| quote(part))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn without_variables(self, names: &[String]) -> Self {
        if names.is_empty() {
            return self;
        }
        let mut args = Vec::with_capacity(names.len() * 2 + 1 + self.args.len());
        for name in names {
            args.push("-u".to_owned());
            args.push(name.clone());
        }
        args.push(self.program);
        args.extend(self.args);
        Self {
            program: ENV_PROGRAM.to_owned(),
            args,
        }
    }
}

pub fn default_shell() -> String {
    env::var("SHELL")
        .ok()
        .filter(|shell| !shell.trim().is_empty())
        .unwrap_or_else(|| FALLBACK_SHELL.to_owned())
}

pub fn quote(text: &str) -> String {
    let plain = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-./=:@%+,".contains(c));
    if plain {
        return text.to_owned();
    }
    format!("'{}'", text.replace('\'', "'\\''"))
}

pub(crate) fn inherited_session_variables() -> Vec<String> {
    SESSION_VARIABLES
        .iter()
        .filter(|name| env::var_os(name).is_some())
        .map(|name| (*name).to_owned())
        .collect()
}
