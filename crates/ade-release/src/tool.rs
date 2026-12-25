use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::fault::Fault;

pub(crate) fn runs(
    tool: &'static str,
    program: &str,
    with: &[&str],
    paths: &[&Path],
) -> Result<Output, Fault> {
    let mut command = Command::new(program);
    command
        .args(with)
        .args(paths)
        .env("LC_ALL", "C")
        .stdin(Stdio::null());
    ade_core::output_of(ade_core::takes_nothing_along(&mut command))
        .map_err(|_| Fault::Tool { tool })
}

pub(crate) fn succeeds(
    tool: &'static str,
    program: &str,
    with: &[&str],
    paths: &[&Path],
) -> Result<(), Fault> {
    match runs(tool, program, with, paths)?.status.success() {
        true => Ok(()),
        false => Err(Fault::Tool { tool }),
    }
}
