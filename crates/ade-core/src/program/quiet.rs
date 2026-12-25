use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use super::UTF8_LOCALE;
use crate::alone::takes_nothing_along;

const TOLD: [(&str, &str); 13] = [
    ("CLICOLOR", "0"),
    ("DOCKER_CLI_HINTS", "false"),
    ("GH_NO_UPDATE_NOTIFIER", "1"),
    ("GH_PAGER", "cat"),
    ("GH_PROMPT_DISABLED", "1"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GLAB_CHECK_UPDATE", "false"),
    ("GLAB_NO_PROMPT", "1"),
    ("GLAB_SEND_TELEMETRY", "false"),
    ("LC_ALL", UTF8_LOCALE),
    ("NO_COLOR", "1"),
    ("PAGER", "cat"),
    ("TERM", "dumb"),
];
const FORGOTTEN: [&str; 4] = ["CLICOLOR_FORCE", "FORCE_COLOR", "GH_DEBUG", "GH_FORCE_TTY"];
const ASKS: &str = "USTA_ASKS";
const BEGINS: &str = "\nusta-program-begins\n";
const THROUGH_SH: &str = "exec /bin/sh -c 'asks=\"$USTA_ASKS\"; unset USTA_ASKS; \
     echo; echo usta-program-begins; eval \"$asks\"'";

pub(super) fn asks_nobody(command: &mut Command) {
    command.envs(TOLD);
    for name in FORGOTTEN {
        command.env_remove(name);
    }
}

pub(super) fn leads_a_session(command: &mut Command) {
    takes_nothing_along(command);
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

pub(super) fn through_a_login_shell(shell: &Path, words: &[String]) -> Command {
    let forgotten = FORGOTTEN.iter().map(|name| format!("-u {name}"));
    let told = TOLD.iter().map(|(name, value)| format!("{name}={value}"));
    let said = words.iter().map(|word| quoted(word));
    let asks: Vec<String> = forgotten.chain(told).chain(said).collect();
    let mut command = Command::new(shell);
    command
        .args(["-l", "-i", "-c", THROUGH_SH])
        .env(ASKS, format!("exec /usr/bin/env {}", asks.join(" ")))
        .env("TERM", "dumb");
    command
}

pub(super) fn after_the_greeting(printed: Vec<u8>) -> Vec<u8> {
    let mark = BEGINS.as_bytes();
    let at = printed.windows(mark.len()).position(|part| part == mark);
    match at {
        Some(at) => printed[at + mark.len()..].to_vec(),
        None => printed,
    }
}

fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}
