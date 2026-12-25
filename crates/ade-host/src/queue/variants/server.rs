use std::io::{ErrorKind, Read as _, Write as _};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ade_project::gates::plain;
use tokio::io::AsyncReadExt as _;
use tokio::process::{Child, ChildStdin, Command};
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::Instant;

const LINE: &str = "USTA_DEV";
const DIES_WITH_ITS_HOST: &str = "exec /bin/sh -c 'exec 2>&1 3<&0 </dev/null; \
    { read -r _ <&3; kill -KILL 0; } & eval \"$USTA_DEV\"'";
const MOST_KEPT: usize = 64 * 1024;
const LONGEST_LAST_LINE: usize = 160;
const LOOKS_EVERY: Duration = Duration::from_millis(250);
const CONNECTS_WITHIN: Duration = Duration::from_millis(500);
const ANSWERS_WITHIN: Duration = Duration::from_secs(5);

pub(super) struct Server {
    child: Child,
    leader: Option<i32>,
    _lives_while_held: Option<ChildStdin>,
    printed: Arc<Mutex<Vec<u8>>>,
    listens: JoinHandle<()>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.listens.abort();
        if let Some(leader) = self.leader.filter(|leader| *leader > 1) {
            unsafe { libc::killpg(leader, libc::SIGKILL) };
        }
    }
}

fn answers(address: SocketAddr) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(&address, CONNECTS_WITHIN) else {
        return false;
    };
    let is_set = stream.set_read_timeout(Some(ANSWERS_WITHIN));
    let asked = stream.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    if is_set.is_err() || asked.is_err() {
        return false;
    }
    match stream.read(&mut [0_u8; 1]) {
        Ok(read) => read > 0,
        Err(error) => error.kind() == ErrorKind::ConnectionReset,
    }
}

fn somebody_answers_at(port: u16) -> bool {
    let here = [
        SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
    ];
    here.into_iter().any(answers)
}

fn port_in(address: &str) -> Option<u16> {
    let door = address.split_once("://")?.1;
    let door = door.split(['/', '?', '#']).next()?;
    door.rsplit_once(':')?.1.parse().ok()
}

impl Server {
    pub(super) fn starts(
        shell: &str,
        folder: &Path,
        line: &str,
        env: impl IntoIterator<Item = (&'static str, String)>,
    ) -> std::io::Result<Self> {
        let mut command = Command::new(shell);
        command
            .args(["-l", "-i", "-c", DIES_WITH_ITS_HOST])
            .current_dir(folder)
            .env(LINE, line)
            .env("NO_COLOR", "1")
            .env("TERM", "dumb")
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        ade_core::ready_to_fork();
        unsafe {
            command.pre_exec(|| match libc::setsid() {
                -1 => Err(std::io::Error::last_os_error()),
                _ => Ok(()),
            });
        }
        let mut child = command.spawn()?;
        let printed = Arc::<Mutex<Vec<u8>>>::default();
        let (kept, stdout) = (Arc::clone(&printed), child.stdout.take());
        let listens = tokio::spawn(async move {
            let Some(mut stdout) = stdout else {
                return;
            };
            let mut chunk = [0_u8; 8192];
            while let Ok(read @ 1..) = stdout.read(&mut chunk).await {
                let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
                kept.extend_from_slice(&chunk[..read]);
                let extra = kept.len().saturating_sub(MOST_KEPT);
                kept.drain(..extra);
            }
        });
        Ok(Self {
            leader: child.id().and_then(|id| i32::try_from(id).ok()),
            _lives_while_held: child.stdin.take(),
            child,
            printed,
            listens,
        })
    }

    fn printed(&self) -> String {
        let printed = self.printed.lock().unwrap_or_else(PoisonError::into_inner);
        plain(&String::from_utf8_lossy(&printed))
    }

    fn last_line(&self) -> String {
        let printed = self.printed();
        let mut lines = printed.lines().rev().map(str::trim);
        let last = lines.find(|line| !line.is_empty()).unwrap_or_default();
        last.chars().take(LONGEST_LAST_LINE).collect()
    }

    pub(super) async fn stands_at(
        &mut self,
        planned: &str,
        patience: Duration,
    ) -> Result<String, String> {
        let deadline = Instant::now() + patience;
        loop {
            if let Ok(Some(_)) = self.child.try_wait() {
                tokio::time::sleep(LOOKS_EVERY).await;
                return Err(self.last_line());
            }
            let told = ade_project::where_it_stands(Some(planned), &self.printed());
            for address in [Some(planned.to_owned()), told].into_iter().flatten() {
                let Some(port) = port_in(&address) else {
                    continue;
                };
                let answers = spawn_blocking(move || somebody_answers_at(port));
                if answers.await.unwrap_or_default() {
                    return Ok(address);
                }
            }
            if Instant::now() >= deadline {
                return Err(self.last_line());
            }
            tokio::time::sleep(LOOKS_EVERY).await;
        }
    }
}
