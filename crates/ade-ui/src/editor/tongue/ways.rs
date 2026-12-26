use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::Program;

use super::Finds;

const PATIENCE: Duration = Duration::from_secs(10);
const FALLBACK: &str = "/bin/zsh";
const ASKS: &str = "command -v \"$1\"";

fn shell() -> PathBuf {
    let shell = std::env::var_os("SHELL").map(PathBuf::from);
    let shell = shell.filter(|shell| shell.is_absolute());
    shell.unwrap_or_else(|| FALLBACK.into())
}

pub(super) fn through_the_shell() -> Finds {
    Arc::new(|name| {
        let shell = shell();
        let asks = Program::at("/bin/sh").as_in_the_terminal(&shell);
        let told = asks.text(&["-c", ASKS, "sh", name], PATIENCE);
        let told = told
            .inspect_err(|error| tracing::debug!(%error, name, "a language server is not found"))
            .ok()?;
        let path = told.lines().rev().map(str::trim);
        let path = path.map(PathBuf::from).find(|path| path.is_absolute())?;
        Some(Program::at(path).as_in_the_terminal(shell))
    })
}
