use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_core::veil::without_keys;
use ade_core::{kill_group, leads_a_session};
use tokio::io::AsyncReadExt as _;
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

const LAST_WORDS: usize = 4 * 1024;
const LAST_WORDS_COME_WITHIN: Duration = Duration::from_millis(300);
const LEAVES_WITHIN: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exit {
    pub code: Option<i32>,
    pub signal: Option<i32>,
    pub said: String,
}

pub(crate) struct Process {
    child: Child,
    leader: Option<u32>,
    said: Arc<Mutex<Vec<u8>>>,
    listens: JoinHandle<()>,
}

async fn listens(mut complaints: ChildStderr, said: Arc<Mutex<Vec<u8>>>) {
    let mut part = [0; 1024];
    while let Ok(count @ 1..) = complaints.read(&mut part).await {
        let mut said = said.lock().unwrap_or_else(PoisonError::into_inner);
        said.extend_from_slice(&part[..count]);
        let old = said.len().saturating_sub(LAST_WORDS);
        said.drain(..old);
    }
}

impl Process {
    pub(crate) fn begins(
        mut command: std::process::Command,
    ) -> io::Result<(Self, ChildStdout, ChildStdin)> {
        leads_a_session(&mut command);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = Command::from(command).kill_on_drop(true).spawn()?;
        let pipes = (child.stdout.take(), child.stdin.take(), child.stderr.take());
        let (Some(reads), Some(writes), Some(complaints)) = pipes else {
            return Err(io::ErrorKind::BrokenPipe.into());
        };
        let said = Arc::default();
        let listens = tokio::spawn(listens(complaints, Arc::clone(&said)));
        let process = Self {
            leader: child.id(),
            child,
            said,
            listens,
        };
        Ok((process, reads, writes))
    }

    pub(crate) fn leader(&self) -> Option<u32> {
        self.leader
    }

    pub(crate) async fn is_gone(&mut self) {
        let _ = self.child.wait().await;
        sleep(LAST_WORDS_COME_WITHIN).await;
    }

    pub(crate) fn kills(&mut self) {
        if let Some(leader) = self.leader.take() {
            kill_group(leader);
        }
    }

    pub(crate) async fn leaves(mut self) -> Exit {
        let status = match timeout(LEAVES_WITHIN, self.child.wait()).await {
            Ok(status) => status,
            Err(_) => {
                self.kills();
                self.child.wait().await
            }
        };
        self.kills();
        let _ = timeout(LAST_WORDS_COME_WITHIN, &mut self.listens).await;
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let status = status.ok();
        Exit {
            code: status.and_then(|status| status.code()),
            signal: status.and_then(|status| status.signal()),
            said: without_keys(String::from_utf8_lossy(&said).trim()),
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.listens.abort();
        self.kills();
    }
}
