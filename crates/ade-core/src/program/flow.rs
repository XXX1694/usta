use std::io::{self, ErrorKind, PipeReader, Read};
use std::process::{Child, Stdio};
use std::thread;

use super::quiet;
use super::{Leash, Program, ProgramError};

const THREAD: &str = "usta-listens";
const PART: usize = 64 * 1024;

#[derive(Debug)]
pub enum Piece<'a> {
    Said(&'a [u8]),
    Ended(Option<i32>),
}

#[derive(Debug)]
#[must_use = "the program ends when nobody holds its flow"]
pub struct Flow {
    leash: Leash,
}

impl Drop for Flow {
    fn drop(&mut self) {
        self.leash.cut();
    }
}

impl Program {
    pub fn flows(
        &self,
        args: &[&str],
        hears: impl FnMut(Piece<'_>) + Send + 'static,
    ) -> Result<Flow, ProgramError> {
        self.has_its_folder()?;
        let (heard, says) = io::pipe()?;
        let mut command = self.command(args);
        command
            .stdin(Stdio::null())
            .stdout(says.try_clone()?)
            .stderr(says);
        quiet::leads_a_session(&mut command);
        let child = command.spawn()?;
        drop(command);
        let flow = Flow {
            leash: Leash::default(),
        };
        flow.leash.hold(child.id());
        let leash = flow.leash.clone();
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || listen(heard, child, &leash, hears))?;
        Ok(flow)
    }
}

fn listen(
    mut heard: PipeReader,
    mut child: Child,
    leash: &Leash,
    mut hears: impl FnMut(Piece<'_>),
) {
    let mut part = vec![0; PART];
    loop {
        match heard.read(&mut part) {
            Ok(0) => break,
            Ok(count) => hears(Piece::Said(&part[..count])),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    let ended = child.wait();
    leash.let_go();
    hears(Piece::Ended(ended.ok().and_then(|status| status.code())));
}
