use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::thread;

use ade_core::{Program, SessionId};
use ade_host::lamp::DATA;

pub const SHOW: &str = "--show";
const OPEN: &str = "/usr/bin/open";
const SHELL: &str = "/bin/sh";
const APART: &str = "\"$0\" \"$@\" > /dev/null 2>&1 &";
const INSIDE: &str = "Contents/MacOS";
const BUNDLE: &str = "app";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Door {
    pub program: PathBuf,
    pub data: Option<PathBuf>,
}

fn bundle_of(program: &Path) -> Option<&Path> {
    let inside = program.parent().filter(|folder| folder.ends_with(INSIDE))?;
    let bundle = inside.ancestors().nth(2)?;
    let is_a_bundle = bundle.extension().is_some_and(|end| end == BUNDLE);
    is_a_bundle.then_some(bundle)
}

impl Door {
    pub fn words(&self, session: Option<SessionId>) -> (PathBuf, Vec<OsString>) {
        let mut wishes: Vec<OsString> = Vec::new();
        if let Some(data) = &self.data {
            wishes.extend([DATA.into(), data.into()]);
        }
        if let Some(session) = session {
            wishes.extend([SHOW.into(), session.to_string().into()]);
        }
        match bundle_of(&self.program) {
            Some(bundle) => {
                let mut words: Vec<OsString> = vec!["-n".into(), "-a".into(), bundle.into()];
                if !wishes.is_empty() {
                    words.push("--args".into());
                }
                words.extend(wishes);
                (PathBuf::from(OPEN), words)
            }
            None => {
                let mut words: Vec<OsString> = vec!["-c".into(), APART.into()];
                words.push(self.program.clone().into());
                words.extend(wishes);
                (PathBuf::from(SHELL), words)
            }
        }
    }

    pub fn opens(&self, session: Option<SessionId>) -> io::Result<()> {
        let (program, words) = self.words(session);
        let mut command = Program::at(program).command(&[]);
        command
            .args(words)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = ade_core::takes_nothing_along(&mut command).spawn()?;
        thread::Builder::new()
            .name("usta-menu-bar-opens".to_owned())
            .spawn(move || child.wait())?;
        Ok(())
    }
}
